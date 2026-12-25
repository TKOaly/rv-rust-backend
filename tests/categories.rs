#[macro_use]
mod common;
use common::*;

const BASE: &str = "/api/v1/categories";

auth_tests! {
    list: GET BASE;
    get:  GET format!("{BASE}/21");
}

#[tokio::test]
async fn list_returns_all_categories() {
    let app = TestApp::new().await;
    app.get(BASE)
        .auth(Auth::UserTerminal)
        .send()
        .await
        .assert_status(200);
}

#[tokio::test]
async fn get_by_id_returns_category() {
    let app = TestApp::new().await;
    app.get(format!("{BASE}/21"))
        .auth(Auth::UserTerminal)
        .send()
        .await
        .assert_status(200);
}

#[tokio::test]
async fn get_by_id_404_on_nonexistent() {
    let app = TestApp::new().await;
    app.get(format!("{BASE}/548"))
        .auth(Auth::UserTerminal)
        .send()
        .await
        .assert_error(404, "not_found");
}
