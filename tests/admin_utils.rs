mod common;
use common::*;

const BASE: &str = "/api/v1/admin/utils";

async fn lookup(app: &TestApp, kind: &str, value: &str) -> Response {
    app.get(format!("{BASE}/{kind}/{value}"))
        .auth(Auth::AdminTerminal)
        .send()
        .await
}

#[tokio::test]
async fn get_user_by_username_found() {
    let app = TestApp::new().await;
    let res = lookup(&app, "getUserByUsername", "normal_user").await;
    res.assert_status(200);
    assert_eq!(res.body["username"], "normal_user");
}

#[tokio::test]
async fn get_user_by_email_found() {
    let app = TestApp::new().await;
    let res = lookup(&app, "getUserByEmail", "user@example.com").await;
    res.assert_status(200);
    assert_eq!(res.body["email"], "user@example.com");
}

#[tokio::test]
async fn get_user_by_full_name_found() {
    let app = TestApp::new().await;
    let res = lookup(&app, "getUserByFullName", "John%20Doe").await;
    res.assert_status(200);
    assert_eq!(res.body["fullName"], "John Doe");
}

#[tokio::test]
async fn lookups_of_unknown_users_are_404() {
    let app = TestApp::new().await;
    let cases = [
        ("getUserByUsername", "nonexistant_user"),
        ("getUserByEmail", "nonexistant_user@example.com"),
        ("getUserByFullName", "nonexistant_user"),
    ];
    for (kind, value) in cases {
        let res = lookup(&app, kind, value).await;
        assert_eq!(res.status, 404, "{kind}/{value}: {}", res.body);
    }
}
