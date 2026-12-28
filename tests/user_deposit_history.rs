#[macro_use]
mod common;
use common::*;

const BASE: &str = "/api/v1/user/depositHistory";

auth_tests! {
    list: GET BASE;
    get:  GET format!("{BASE}/3");
}

#[tokio::test]
async fn returns_user_deposit_history() {
    let app = TestApp::new().await;
    app.get(BASE)
        .auth(Auth::UserTerminal)
        .send()
        .await
        .assert_status(200);
}

#[tokio::test]
async fn returns_single_deposit_by_id() {
    let app = TestApp::new().await;
    app.get(format!("{BASE}/3"))
        .auth(Auth::UserTerminal)
        .send()
        .await
        .assert_status(200);
}

#[tokio::test]
async fn single_deposit_404_when_nonexistent() {
    let app = TestApp::new().await;
    app.get(format!("{BASE}/6677614"))
        .auth(Auth::UserTerminal)
        .send()
        .await
        .assert_error(404, "not_found");
}
