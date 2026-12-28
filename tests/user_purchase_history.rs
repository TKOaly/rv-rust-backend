#[macro_use]
mod common;
use common::*;

const BASE: &str = "/api/v1/user/purchaseHistory";

auth_tests! {
    list: GET BASE;
    get:  GET format!("{BASE}/2");
}

#[tokio::test]
async fn returns_user_purchase_history() {
    let app = TestApp::new().await;
    app.get(BASE)
        .auth(Auth::UserTerminal)
        .send()
        .await
        .assert_status(200);
}

#[tokio::test]
async fn returns_single_purchase_by_id() {
    let app = TestApp::new().await;
    app.get(format!("{BASE}/2"))
        .auth(Auth::UserTerminal)
        .send()
        .await
        .assert_status(200);
}

#[tokio::test]
async fn single_purchase_404_when_nonexistent() {
    let app = TestApp::new().await;
    app.get(format!("{BASE}/8319"))
        .auth(Auth::UserTerminal)
        .send()
        .await
        .assert_error(404, "not_found");
}
