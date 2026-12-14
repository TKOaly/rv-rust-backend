mod common;
use common::*;
use rv_rust_backend::middleware::auth::{Claims, validate_token};
use serde_json::{Value, json};

const PASSWORD_LOGIN: &str = "/api/v2/authenticate";
const RFID_LOGIN: &str = "/api/v2/authenticate/rfid";

async fn login(app: &TestApp, body: Value) -> Response {
    app.post(PASSWORD_LOGIN).json(body).send().await
}

async fn rfid_login(app: &TestApp, rfid: &str) -> Response {
    rfid_login_with_secret(app, rfid, &rv_terminal_secret()).await
}

async fn rfid_login_with_secret(app: &TestApp, rfid: &str, secret: &str) -> Response {
    app.post(RFID_LOGIN)
        .json(json!({"rfid": rfid, "rvTerminalSecret": secret}))
        .send()
        .await
}

#[track_caller]
fn claims(res: &Response) -> Claims {
    let token = res.body["accessToken"]
        .as_str()
        .expect("no accessToken in body");

    validate_token(token, &jwt_secret()).expect("invalid accessToken")
}

fn wrong_secret() -> String {
    "wrong".to_string()
}

#[tokio::test]
async fn admin_login_works() {
    let app = TestApp::new().await;
    let res = login(
        &app,
        json!({"username": "admin_user", "password": "admin123"}),
    )
    .await;
    res.assert_status(200);
    assert_eq!(claims(&res).sub, "2");
}

#[tokio::test]
async fn user_login_returns_token() {
    let app = TestApp::new().await;
    let res = login(
        &app,
        json!({"username": "normal_user", "password": "hunter2"}),
    )
    .await;
    res.assert_status(200);
    assert_eq!(claims(&res).sub, "2");
}

#[tokio::test]
async fn bad_credentials_are_all_401_invalid_credentials() {
    let app = TestApp::new().await;
    let cases = [
        (
            "nonexistent user",
            json!({"username": "abc", "password": "defgh"}),
        ),
        (
            "wrong password",
            json!({"username": "normal_user", "password": "hunter69"}),
        ),
        (
            "wrong password again",
            json!({"username": "normal_user", "password": "incorrect"}),
        ),
        (
            "another nonexistent user",
            json!({"username": "nobody", "password": "something"}),
        ),
    ];
    for (label, body) in cases {
        let res = login(&app, body).await;
        assert_eq!(res.status, 401, "{label}: {}", res.body);
        assert_eq!(res.body["error_code"], "invalid_credentials", "{label}");
    }
}

#[tokio::test]
async fn login_invalid_parameters() {
    let app = TestApp::new().await;
    let cases = [
        ("password only, wrong type", json!({"password": false})),
        ("garbage", json!({"garbage": "garbage"})),
    ];
    for (label, body) in cases {
        let res = login(&app, body).await;
        assert_eq!(res.status, 400, "{label}: {}", res.body);
        assert_eq!(res.body["error_code"], "bad_request", "{label}");
    }
}

#[tokio::test]
async fn login_inactive_user_403() {
    let app = TestApp::new().await;
    login(
        &app,
        json!({"username": "user_inactive", "password": "inactive"}),
    )
    .await
    .assert_error(403, "not_authorized");
}

#[tokio::test]
async fn login_signs_as_terminal_with_valid_secret() {
    let app = TestApp::new().await;
    let res = login(
        &app,
        json!({"username": "normal_user", "password": "hunter2", "rvTerminalSecret": rv_terminal_secret()}),
    )
    .await;
    res.assert_status(200);
    assert_eq!(claims(&res).logged_in_from_rv_terminal, true);
}

#[tokio::test]
async fn login_is_not_terminal_with_invalid_secret() {
    let app = TestApp::new().await;
    let res = login(
        &app,
        json!({"username": "normal_user", "password": "hunter2", "rvTerminalSecret": wrong_secret()}),
    )
    .await;
    res.assert_status(200);
    assert_eq!(claims(&res).logged_in_from_rv_terminal, false);
}

#[tokio::test]
async fn rfid_valid_with_new_hash_returns_token() {
    let app = TestApp::new().await;
    let res = rfid_login(&app, "1234").await;
    res.assert_status(200);
    assert_eq!(claims(&res).sub, "2"); // rfid 1234 belongs to admin_user
}

#[tokio::test]
async fn rfid_valid_with_old_hash_returns_token() {
    let app = TestApp::new().await;
    let res = rfid_login(&app, "4321").await;
    res.assert_status(200);
    assert_eq!(claims(&res).sub, "4") // belongs to user_3, see FIXTURES.md
}

#[tokio::test]
async fn rfid_unknown_returns_401() {
    let app = TestApp::new().await;
    rfid_login(&app, "123456")
        .await
        .assert_error(401, "invalid_credentials");
}

#[tokio::test]
async fn rfid_invalid_request_returns_400() {
    let app = TestApp::new().await;
    app.post(RFID_LOGIN)
        .json(json!({"garbage": "garbage", "rvTerminalSecret": rv_terminal_secret()}))
        .send()
        .await
        .assert_error(400, "bad_request");
}

#[tokio::test]
async fn rfid_inactive_user_cannot_login() {
    let app = TestApp::new().await;
    rfid_login(&app, "999999")
        .await
        .assert_error(403, "not_authorized");
}

#[tokio::test]
async fn rfid_signs_as_terminal_login_with_valid_secret() {
    let app = TestApp::new().await;
    let res = rfid_login(&app, "1234").await;
    res.assert_status(200);
    assert_eq!(claims(&res).logged_in_from_rv_terminal, true);
}

#[tokio::test]
async fn rfid_rejects_invalid_terminal_secret() {
    let app = TestApp::new().await;
    rfid_login_with_secret(&app, "1234", &wrong_secret())
        .await
        .assert_status(401);
}
