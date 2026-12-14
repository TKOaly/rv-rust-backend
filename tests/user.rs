#[macro_use]
mod common;
use common::*;
use serde_json::{Value, json};

const BASE: &str = "/api/v1/user";

fn path(sub: &str) -> String {
    format!("{BASE}/{sub}")
}

auth_tests! {
    change_rfid:     POST path("changeRfid"), json!({"rfid": "50ab45"});
    info:            GET  BASE;
    modify:          PATCH BASE, json!({"username": "abcd"});
    deposit:         POST path("deposit"), json!({"amount": 150, "type": "cash"});
    change_password: POST path("changePassword"), json!({"password": "abcdefg"});
}

async fn post_as(app: &TestApp, auth: Auth, sub: &str, body: Value) -> Response {
    app.post(path(sub)).auth(auth).json(body).send().await
}

async fn patch_user(app: &TestApp, body: Value) -> Response {
    app.patch(BASE)
        .auth(Auth::UserTerminal)
        .json(body)
        .send()
        .await
}

#[tokio::test]
async fn change_rfid_succeeds_and_has_no_body() {
    let app = TestApp::new().await;
    post_as(
        &app,
        Auth::UserTerminal,
        "changeRfid",
        json!({"rfid": "1337abcd"}),
    )
    .await
    .assert_no_content();
}

#[tokio::test]
async fn change_rfid_collision_is_rejected_for_other_user_but_not_for_owner() {
    let app = TestApp::new().await;
    let body = json!({"rfid": "1337abcd"});
    post_as(&app, Auth::UserTerminal, "changeRfid", body.clone())
        .await
        .assert_status(204);
    post_as(&app, Auth::AdminTerminal, "changeRfid", body.clone())
        .await
        .assert_status(409);
    post_as(&app, Auth::UserTerminal, "changeRfid", body)
        .await
        .assert_status(204);
}

#[tokio::test]
async fn change_rfid_actually_changes_it() {
    let app = TestApp::new().await;
    post_as(
        &app,
        Auth::UserTerminal,
        "changeRfid",
        json!({"rfid": "50ab45"}),
    )
    .await
    .assert_status(204);

    let res = app
        .post("/api/v2/authenticate/rfid")
        .json(json!({"rfid": "50ab45", "rvTerminalSecret": rv_terminal_secret()}))
        .send()
        .await;
    res.assert_status(200);
}

#[tokio::test]
async fn change_rfid_invalid_parameters() {
    let app = TestApp::new().await;
    post_as(
        &app,
        Auth::UserTerminal,
        "changeRfid",
        json!({"password": "pass"}),
    )
    .await
    .assert_error(400, "bad_request");
}

#[tokio::test]
async fn user_exists_reports_both_answers() {
    let app = TestApp::new().await;
    for (username, expected) in [("admin_user", true), ("admin_user2", false)] {
        let res = app
            .post(path("user_exists"))
            .json(json!({ "username": username }))
            .send()
            .await;
        res.assert_status(200);
        assert_eq!(res.body["exists"], expected, "{username}");
    }
}

#[tokio::test]
async fn user_exists_invalid_request() {
    let app = TestApp::new().await;
    app.post(path("user_exists"))
        .json(json!({"garbage": "garbage"}))
        .send()
        .await
        .assert_error(400, "bad_request");
}

#[tokio::test]
async fn fetch_user_info() {
    let app = TestApp::new().await;
    app.get(BASE)
        .auth(Auth::UserTerminal)
        .send()
        .await
        .assert_status(200);
}

#[tokio::test]
async fn modify_user_returns_and_persists() {
    let app = TestApp::new().await;
    let res = patch_user(
        &app,
        json!({"username": "abcd", "fullName": "abcd efgh", "email": "abc@def.ghi"}),
    )
    .await;
    res.assert_status(200);

    let stored = app.get_user_info(1).await;
    for user in [&res.body["user"], &stored] {
        assert_eq!(user["username"], "abcd");
        assert_eq!(user["fullName"], "abcd efgh");
        assert_eq!(user["email"], "abc@def.ghi");
    }
}

#[tokio::test]
async fn modify_only_some_fields() {
    let app = TestApp::new().await;
    let res = patch_user(&app, json!({"email": "abc@def.ghi"})).await;
    res.assert_status(200);
    assert_eq!(res.body["user"]["username"], "normal_user");
    assert_eq!(res.body["user"]["fullName"], "John Doe");
    assert_eq!(res.body["user"]["email"], "abc@def.ghi");
}

#[tokio::test]
async fn modify_rejects_taken_identifiers() {
    let app = TestApp::new().await;
    let cases = [
        ("username", json!({"username": "admin_user"})),
        ("email", json!({"email": "admin@example.com"})),
    ];
    for (label, body) in cases {
        let res = patch_user(&app, body).await;
        assert_eq!(res.status, 409, "{label}: {}", res.body);
        assert_eq!(res.body["error_code"], "identifier_taken", "{label}");
    }
}

#[tokio::test]
async fn modify_rejects_bad_bodies() {
    let app = TestApp::new().await;
    let cases = [
        ("password through patch", json!({"password": "supersecret"})),
        ("no fields", json!({})),
    ];
    for (label, body) in cases {
        let res = patch_user(&app, body).await;
        assert_eq!(res.status, 400, "{label}: {}", res.body);
        assert_eq!(res.body["error_code"], "bad_request", "{label}");
    }
}

#[tokio::test]
async fn change_privacy_level_to_valid_value() {
    let app = TestApp::new().await;
    post_as(
        &app,
        Auth::UserTerminal,
        "changePrivacylevel",
        json!({"privacyLevel": 2}),
    )
    .await
    .assert_status(204);
    assert_eq!(
        app.get_user_info(1).await["privacyLevel"],
        2
    );
}

#[tokio::test]
async fn deny_privacy_level_invalid_value() {
    let app = TestApp::new().await;
    post_as(
        &app,
        Auth::UserTerminal,
        "changePrivacylevel",
        json!({"privacyLevel": 3}),
    )
    .await
    .assert_status(400);
}

async fn assert_deposit_increases_balance(kind: &str) {
    let app = TestApp::new().await;
    let res = post_as(
        &app,
        Auth::UserTerminal,
        "deposit",
        json!({"amount": 150, "type": kind}),
    )
    .await;
    res.assert_status(200);
    assert_eq!(res.body["accountBalance"], 650);
    assert_eq!(
        app.get_user_info(1).await["moneyBalance"],
        650
    );
}

#[tokio::test]
async fn cash_deposit_increases_balance() {
    assert_deposit_increases_balance("cash").await;
}

#[tokio::test]
async fn banktransfer_deposit_increases_balance() {
    assert_deposit_increases_balance("banktransfer").await;
}

#[tokio::test]
async fn deposit_rejects_bad_bodies() {
    let app = TestApp::new().await;
    let cases = [
        ("no type", json!({"amount": 150})),
        ("unknown type", json!({"amount": 150, "type": "bitcoin"})),
        ("negative amount", json!({"amount": -200, "type": "cash"})),
    ];
    for (label, body) in cases {
        let res = post_as(&app, Auth::UserTerminal, "deposit", body).await;
        assert_eq!(res.status, 400, "{label}: {}", res.body);
    }
}

#[tokio::test]
async fn deposit_creates_history_event() {
    let app = TestApp::new().await;
    let history = || async {
        app.get(path("depositHistory"))
            .auth(Auth::UserTerminal)
            .send()
            .await
    };
    let before = history().await;
    before.assert_status(200);
    let before_len = before.array("deposits").len();

    let res = post_as(
        &app,
        Auth::UserTerminal,
        "deposit",
        json!({"amount": 2371, "type": "cash"}),
    )
    .await;
    res.assert_status(200);

    let after = history().await;
    let deposits = after.array("deposits");
    assert_eq!(deposits.len(), before_len + 1);
    let newest = &deposits[0];
    assert_eq!(newest["amount"], 2371);
    // exact string depends on the port, so only check it mentions cash
    assert!(
        newest["type"]
            .as_str()
            .unwrap()
            .to_lowercase()
            .contains("cash"),
        "type: {}",
        newest["type"]
    );
    assert_eq!(newest["balanceAfter"], res.body["accountBalance"]);
}

#[tokio::test]
async fn deposit_fails_if_not_logged_in_from_terminal() {
    let app = TestApp::new().await;
    post_as(
        &app,
        Auth::User,
        "deposit",
        json!({"amount": 150, "type": "cash"}),
    )
    .await
    .assert_status(403);
}

#[tokio::test]
async fn change_password_replaces_the_old_one() {
    let app = TestApp::new().await;
    post_as(
        &app,
        Auth::UserTerminal,
        "changePassword",
        json!({"password": "abcdefg"}),
    )
    .await
    .assert_no_content();

    let login = |password: &'static str| {
        app.post("/api/v2/authenticate")
            .json(json!({"username": "normal_user", "password": password}))
            .send()
    };
    login("abcdefg").await.assert_status(200);
    login("hunter2")
        .await
        .assert_error(401, "invalid_credentials");
}

#[tokio::test]
async fn change_password_invalid_parameters() {
    let app = TestApp::new().await;
    post_as(
        &app,
        Auth::UserTerminal,
        "changePassword",
        json!({"username": "mur"}),
    )
    .await
    .assert_error(400, "bad_request");
}
