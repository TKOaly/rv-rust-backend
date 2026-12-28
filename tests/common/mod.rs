#![allow(dead_code)]

use axum::http::Method;
use migration::Migrator;
use rv_rust_backend::{app, db::seed, middleware::auth::generate_token};
use sea_orm::{ConnectOptions, ConnectionTrait, Database};
use sea_orm_migration::MigratorTrait;
use serde_json::{Value, json};
use tokio::{
    sync::{Mutex, MutexGuard},
    task::JoinHandle,
};
use uuid::Uuid;

static DB_LOCK: Mutex<()> = Mutex::const_new(());

fn database_url() -> String {
    std::env::var("DATABASE_URL").expect("database url must be set")
}

fn database_name() -> String {
    std::env::var("POSTGRES_DB").expect("database name must be set")
}

pub fn jwt_secret() -> String {
    std::env::var("JWT_SECRET").unwrap_or_else(|_| "unsecure".to_string())
}

fn jwt_expiry() -> i64 {
    std::env::var("JWT_EXPIRY")
        .ok()
        .and_then(|value| value.parse().ok())
        .unwrap_or(3600)
}

pub fn rv_terminal_secret() -> String {
    std::env::var("RV_TERMINAL_SECRET").unwrap_or_else(|_| "unsecure".to_string())
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Auth {
    Anonymous,
    User,
    UserTerminal,
    Admin,
    AdminTerminal,
    Test,
}

impl Auth {
    fn token(self) -> Option<String> {
        match self {
            Auth::Anonymous => None,
            Auth::User => Some(user_token()),
            Auth::UserTerminal => Some(user_terminal_token()),
            Auth::Admin => Some(admin_token()),
            Auth::AdminTerminal => Some(admin_terminal_token()),
            Auth::Test => Some(admin_terminal_token()),
        }
    }
}

fn user_token() -> String {
    let jwt_secret = std::env::var("JWT_SECRET").unwrap_or_else(|_| "unsecure".to_string());
    let jwt_expiry = std::env::var("JWT_EXPIRY")
        .ok()
        .and_then(|p| p.parse().ok())
        .unwrap_or(3600);
    generate_token(1, false, &jwt_secret, jwt_expiry).unwrap()
}

fn user_terminal_token() -> String {
    let jwt_secret = jwt_secret();
    let jwt_expiry = jwt_expiry();
    generate_token(1, true, &jwt_secret, jwt_expiry).unwrap()
}

fn admin_token() -> String {
    let jwt_secret = jwt_secret();
    let jwt_expiry = jwt_expiry();
    generate_token(2, false, &jwt_secret, jwt_expiry).unwrap()
}

fn admin_terminal_token() -> String {
    let jwt_secret = jwt_secret();
    let jwt_expiry = jwt_expiry();
    generate_token(2, true, &jwt_secret, jwt_expiry).unwrap()
}

fn database_server_url() -> String {
    let base_url = database_url();
    let (server, _) = base_url.rsplit_once('/').expect("invalid database url");
    server.to_string()
}

async fn execute_admin(sql: &str) {
    let admin_url = format!("{}/{}", database_server_url(), database_name());
    let mut opt = ConnectOptions::new(admin_url);
    opt.sqlx_logging(false);
    Database::connect(opt)
        .await
        .expect("cannot connect to postgres")
        .execute_unprepared(sql)
        .await
        .expect("cannot execute admin query");
}

pub async fn create_test_db() -> (String, String) {
    let name = format!("test_{}", Uuid::new_v4().simple());
    let url = format!("{}/{}", database_server_url(), name);

    execute_admin(&format!(r#"CREATE DATABASE "{name}""#)).await;

    (name, url)
}

pub async fn drop_test_db(name: &str) {
    execute_admin(&format!(r#"DROP DATABASE "{name}" WITH (FORCE)"#)).await;
}

#[derive(Debug)]
pub struct Response {
    pub status: u16,
    pub body: Value,
}

impl Response {
    #[track_caller]
    pub fn assert_status(&self, expected: u16) -> &Self {
        assert_eq!(
            self.status, expected,
            "unexpected status, body: {}",
            self.body
        );
        self
    }

    #[track_caller]
    pub fn assert_error(&self, status: u16, code: &str) -> &Self {
        self.assert_status(status);
        assert_eq!(self.body["error"], code, "body: {}", self.body);
        self
    }

    /// 204 with an empty body.
    #[track_caller]
    pub fn assert_no_content(&self) -> &Self {
        self.assert_status(204);
        assert!(
            self.body.is_null(),
            "expected empty body, got {}",
            self.body
        );
        self
    }

    /// Array at `key`, panicking with the whole body on failure.
    #[track_caller]
    pub fn array(&self, key: &str) -> &Vec<Value> {
        self.body[key]
            .as_array()
            .unwrap_or_else(|| panic!("`{key}` is not an array, body: {}", self.body))
    }

    #[track_caller]
    pub fn i64(&self, key: &str) -> i64 {
        self.body[key]
            .as_i64()
            .unwrap_or_else(|| panic!("`{key}` is not an integer, body: {}", self.body))
    }
}

#[must_use = "call .send().await"]
pub struct Request<'a> {
    app: &'a TestApp,
    method: Method,
    url: String,
    auth: Auth,
    headers: Vec<(String, String)>,
    body: Option<Value>,
}

impl Request<'_> {
    pub fn auth(mut self, auth: Auth) -> Self {
        self.auth = auth;
        self
    }

    pub fn json(mut self, body: Value) -> Self {
        self.body = Some(body);
        self
    }

    pub fn header(mut self, k: impl Into<String>, v: impl Into<String>) -> Self {
        self.headers.push((k.into(), v.into()));
        self
    }

    pub async fn send(self) -> Response {
        let method = reqwest::Method::from_bytes(self.method.as_str().as_bytes()).unwrap();
        let mut req = self
            .app
            .client
            .request(method, format!("{}{}", self.app.base_url, self.url));

        if let Some(t) = self.auth.token() {
            req = req.bearer_auth(t);
        }
        for (k, v) in &self.headers {
            req = req.header(k, v);
        }
        if let Some(box_) = &self.body {
            req = req.json(box_);
        }

        let res = req.send().await.expect("request failed");
        let status = res.status().as_u16();
        let bytes = res.bytes().await.expect("could not read body");
        let body = serde_json::from_slice(&bytes).unwrap_or(Value::Null);
        Response { status, body }
    }
}

pub struct TestApp {
    base_url: String,
    client: reqwest::Client,
    server: JoinHandle<()>,
    db_name: String,
}

impl Drop for TestApp {
    fn drop(&mut self) {
        self.server.abort();

        let db_name = self.db_name.clone();
        let result = std::thread::spawn(move || {
            tokio::runtime::Runtime::new()
                .expect("cannot create runtime")
                .block_on(async {
                    let _guard = DB_LOCK.lock().await;
                    drop_test_db(&db_name).await;
                })
        })
        .join();

        if result.is_err() {
            eprintln!("cannot drop test database");
        }
    }
}

impl TestApp {
    pub async fn new() -> Self {
        dotenv::dotenv().ok();

        let guard = DB_LOCK.lock().await;
        let (db_name, db_url) = create_test_db().await;
        unsafe {
            std::env::set_var("DATABASE_URL", &db_url);
        }
        let (app, listener) = app::create_app().await;
        drop(guard);

        let mut opt = ConnectOptions::new(db_url);
        opt.sqlx_logging(false);
        let db = Database::connect(opt)
            .await
            .expect("cannot connect to test database");

        Migrator::fresh(&db).await.expect("migrations failed");
        seed::run(&db).await.expect("seeding failed");

        let addr = listener.local_addr().expect("listener has a local address");
        let server = tokio::spawn(async move { app::serve(app, listener).await });

        Self {
            base_url: format!("http://{}", addr),
            client: reqwest::Client::new(),
            server,
            db_name,
        }
    }

    pub fn request(&self, method: Method, url: impl Into<String>) -> Request<'_> {
        Request {
            app: self,
            method,
            url: url.into(),
            auth: Auth::Anonymous,
            headers: Vec::new(),
            body: None,
        }
    }

    pub fn get(&self, url: impl Into<String>) -> Request<'_> {
        self.request(Method::GET, url)
    }

    pub fn post(&self, url: impl Into<String>) -> Request<'_> {
        self.request(Method::POST, url)
    }

    pub fn patch(&self, url: impl Into<String>) -> Request<'_> {
        self.request(Method::PATCH, url)
    }

    pub fn delete(&self, url: impl Into<String>) -> Request<'_> {
        self.request(Method::DELETE, url)
    }

    pub async fn get_product(&self, barcode: &str) -> Value {
        self.get(format!("/api/v1/admin/products/{barcode}"))
            .auth(Auth::AdminTerminal)
            .send()
            .await
            .body
    }

    pub async fn get_box(&self, barcode: &str) -> Value {
        self.get(format!("/api/v1/admin/boxes/{barcode}"))
            .auth(Auth::AdminTerminal)
            .send()
            .await
            .body
    }

    pub async fn get_category(&self, id: i64) -> Value {
        self.get(format!("/api/v1/admin/categories/{id}"))
            .auth(Auth::AdminTerminal)
            .send()
            .await
            .body
    }

    pub async fn get_user_info(&self, id: i64) -> Value {
        self.get(format!("/api/v1/admin/users/{id}"))
            .auth(Auth::AdminTerminal)
            .send()
            .await
            .body
    }

    pub async fn get_user_balance(&self, id: i64) -> i64 {
        self.get_user_info(id).await["moneyBalance"]
            .as_i64()
            .unwrap()
    }

    pub async fn set_user_balance(&self, id: i64, balance: i64) {
        self.post(format!("/api/v1/admin/users/{id}/setSaldo"))
            .auth(Auth::Test)
            .json(json!({"saldo": balance}))
            .send()
            .await;
    }
}

#[macro_export]
macro_rules! access_tests {
    ($($name:ident: $method:ident $url:expr $(, $body:expr)?;)+) => {$(
        mod $name {
            use super::*;

            fn request(app: &TestApp, auth: Auth) -> Request<'_> {
                let req = app.request(axum::http::Method::$method, $url).auth(auth);
                $( let req = req.json($body); )?
                req
            }

            #[tokio::test]
            async fn needs_auth() {
                let app = TestApp::new().await;
                request(&app, Auth::Anonymous)
                    .send()
                    .await
                    .assert_error(401, "invalid_token");
            }

            #[tokio::test]
            async fn forbidden_for_user() {
                let app = TestApp::new().await;
                request(&app, Auth::User)
                    .send()
                    .await
                    .assert_error(403, "forbidden");
            }
        }
    )+};
}

#[macro_export]
macro_rules! auth_tests {
    ($($name:ident: $method:ident $url:expr $(, $body:expr)?;)+) => {$(
        mod $name {
            use super::*;

            #[tokio::test]
            async fn needs_auth() {
                let app = TestApp::new().await;
                let req = app.request(axum::http::Method::$method, $url);
                $( let req = req.json($body); )?
                req.send().await.assert_error(401, "invalid_token");
            }
        }
    )+};
}
