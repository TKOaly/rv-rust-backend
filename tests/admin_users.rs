#[macro_use]
mod common;
use common::*;
use serde_json::json;

const BASE: &str = "/api/v1/admin/users";
/// Fixture id of `normal_user` (== `USER_ID`).
const NORMAL_USER: i64 = 1;
const MISSING_USER: i64 = 99;

fn url(id: i64) -> String {
    format!("{BASE}/{id}")
}
fn sub(id: i64, path: &str) -> String {
    format!("{BASE}/{id}/{path}")
}

access_tests! {
    list:             GET  BASE;
    get:              GET  url(NORMAL_USER);
    change_password:  POST sub(NORMAL_USER, "changePassword"), json!({"password": "lol"});
    change_role:      POST sub(NORMAL_USER, "changeRole"), json!({"role": "ADMIN"});
    deposit_history:  GET  sub(NORMAL_USER, "depositHistory");
    purchase_history: GET  sub(NORMAL_USER, "purchaseHistory");
}

#[tokio::test]
async fn list_users() {
    let app = TestApp::new().await;
    app.get(BASE)
        .auth(Auth::AdminTerminal)
        .send()
        .await
        .assert_status(200);
}

#[tokio::test]
async fn get_user_by_id() {
    let app = TestApp::new().await;
    app.get(url(NORMAL_USER))
        .auth(Auth::AdminTerminal)
        .send()
        .await
        .assert_status(200);
}

#[tokio::test]
async fn get_user_by_id_404() {
    let app = TestApp::new().await;
    app.get(url(77))
        .auth(Auth::AdminTerminal)
        .send()
        .await
        .assert_error(404, "not_found");
}

#[tokio::test]
async fn change_password() {
    let app = TestApp::new().await;
    app.post(sub(NORMAL_USER, "changePassword"))
        .auth(Auth::AdminTerminal)
        .json(json!({"password": "lol"}))
        .send()
        .await
        .assert_status(200);

    let login = app
        .post("/api/v2/authenticate")
        .json(json!({"username": "normal_user", "password": "lol"}))
        .send()
        .await;
    login.assert_status(200);
}

#[tokio::test]
async fn change_password_nonexistent_user() {
    let app = TestApp::new().await;
    app.post(sub(MISSING_USER, "changePassword"))
        .auth(Auth::AdminTerminal)
        .json(json!({"password": "lol"}))
        .send()
        .await
        .assert_error(404, "not_found");
}

#[tokio::test]
async fn change_password_invalid_parameters() {
    let app = TestApp::new().await;
    app.post(sub(NORMAL_USER, "changePassword"))
        .auth(Auth::AdminTerminal)
        .json(json!({}))
        .send()
        .await
        .assert_error(400, "bad_request");
}

#[tokio::test]
async fn change_role_returns_and_persists_new_role() {
    let app = TestApp::new().await;
    let res = app
        .post(sub(NORMAL_USER, "changeRole"))
        .auth(Auth::AdminTerminal)
        .json(json!({"role": "ADMIN"}))
        .send()
        .await;
    res.assert_status(200);
    assert_eq!(res.body["role"], "ADMIN");

    let updated = app
        .get(url(NORMAL_USER))
        .auth(Auth::AdminTerminal)
        .send()
        .await;
    assert_eq!(updated.body["user"]["role"], "ADMIN");
}

#[tokio::test]
async fn change_role_nonexistent_user() {
    let app = TestApp::new().await;
    app.post(sub(MISSING_USER, "changeRole"))
        .auth(Auth::AdminTerminal)
        .json(json!({"role": "ADMIN"}))
        .send()
        .await
        .assert_error(404, "not_found");
}

#[tokio::test]
async fn change_role_rejects_bad_bodies() {
    let app = TestApp::new().await;
    let cases = [
        ("invalid role", json!({"role": "abc"})),
        ("empty", json!({})),
    ];
    for (label, body) in cases {
        let res = app
            .post(sub(NORMAL_USER, "changeRole"))
            .auth(Auth::AdminTerminal)
            .json(body)
            .send()
            .await;
        assert_eq!(res.status, 400, "{label}: {}", res.body);
        assert_eq!(res.body["error_code"], "bad_request", "{label}");
    }
}

#[tokio::test]
async fn user_histories_are_listed() {
    let app = TestApp::new().await;
    for path in ["depositHistory", "purchaseHistory"] {
        app.get(sub(NORMAL_USER, path))
            .auth(Auth::AdminTerminal)
            .send()
            .await
            .assert_status(200);
    }
}

#[tokio::test]
async fn user_histories_nonexistent_user() {
    let app = TestApp::new().await;
    for path in ["depositHistory", "purchaseHistory"] {
        app.get(sub(88, path))
            .auth(Auth::AdminTerminal)
            .send()
            .await
            .assert_error(404, "not_found");
    }
}
