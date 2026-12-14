mod common;
use common::*;
use serde_json::{Value, json};

const URL: &str = "/api/v1/register";

/// Registers with a valid terminal secret header.
async fn register(app: &TestApp, body: Value) -> Response {
    app.post(URL)
        .header("RV-Terminal-Secret", rv_terminal_secret())
        .json(body)
        .send()
        .await
}

fn registration(username: &str, password: &str, email: &str) -> Value {
    json!({"username": username, "password": password, "fullName": "m.erkki", "email": email})
}

fn sample_registration() -> Value {
    json!({"username": "abc", "password": "def", "fullName": "Person Name", "email": "person@email.com"})
}

#[tokio::test]
async fn invalid_bodies_are_rejected() {
    let app = TestApp::new().await;
    let cases = [
        ("missing keys", json!({})),
        (
            "empty username",
            registration("", "test", "erkki@testi.com"),
        ),
        (
            "empty password",
            registration("test", "", "erkki@testi.com"),
        ),
    ];
    for (label, body) in cases {
        let res = register(&app, body).await;
        assert_eq!(res.status, 400, "{label}: {}", res.body);
        assert_eq!(res.body["error_code"], "bad_request", "{label}");
    }
}

#[tokio::test]
async fn missing_terminal_secret_returns_400() {
    let app = TestApp::new().await;
    app.post(URL)
        .json(registration("test", "test", "erkki@test.com"))
        .send()
        .await
        .assert_error(400, "bad_request");
}

#[tokio::test]
async fn invalid_terminal_secret_returns_403() {
    let app = TestApp::new().await;
    app.post(URL)
        .header("RV-Terminal-Secret", "invalid secret")
        .json(registration("test", "test", "erkki@test.com"))
        .send()
        .await
        .assert_error(403, "not_authorized");
}

#[tokio::test]
async fn username_must_be_unique() {
    let app = TestApp::new().await;
    register(&app, registration("normal_user", "test", "erkki@testi.com"))
        .await
        .assert_error(409, "identifier_taken");
}

#[tokio::test]
async fn email_must_be_unique() {
    let app = TestApp::new().await;
    register(&app, registration("test", "test", "user@example.com"))
        .await
        .assert_error(409, "identifier_taken");
}

#[tokio::test]
async fn registers_with_all_required_fields() {
    let app = TestApp::new().await;
    register(&app, registration("test", "test", "erkki@test.com"))
        .await
        .assert_status(201);
}

#[tokio::test]
async fn registering_returns_the_new_user() {
    let app = TestApp::new().await;
    let res = register(&app, sample_registration()).await;
    res.assert_status(201);
    assert_eq!(res.body["user"]["email"], "person@email.com");
}

#[tokio::test]
async fn registering_creates_a_user_that_can_log_in() {
    let app = TestApp::new().await;
    register(&app, sample_registration())
        .await
        .assert_status(201);
    app.post("/api/v2/authenticate")
        .json(json!({"username": "abc", "password": "def"}))
        .send()
        .await
        .assert_status(200);
}

#[tokio::test]
async fn new_user_has_role_user_and_no_money() {
    let app = TestApp::new().await;
    register(&app, sample_registration())
        .await
        .assert_status(201);

    let res = app
        .get("/api/v1/admin/utils/getUserByUsername/abc")
        .auth(Auth::AdminTerminal)
        .send()
        .await;
    res.assert_status(200);
    assert_eq!(res.body["user"]["role"], "USER");
    assert_eq!(res.body["user"]["moneyBalance"], 0);
}
