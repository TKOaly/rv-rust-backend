#[macro_use]
mod common;
use common::*;

const PURCHASES: &str = "/api/v1/admin/purchaseHistory";
const DEPOSITS: &str = "/api/v1/admin/depositHistory";

access_tests! {
    access_purchases_list:  GET PURCHASES;
    access_purchase_by_id:  GET format!("{PURCHASES}/1");
    access_deposits_list:   GET DEPOSITS;
    access_deposit_by_id:   GET format!("{DEPOSITS}/1");
}

async fn admin_get(app: &TestApp, url: impl Into<String>) -> Response {
    app.get(url).auth(Auth::AdminTerminal).send().await
}

#[tokio::test]
async fn purchases_list() {
    let app = TestApp::new().await;
    admin_get(&app, PURCHASES).await.assert_status(200);
}

#[tokio::test]
async fn purchases_limit() {
    let app = TestApp::new().await;
    let res = admin_get(&app, format!("{PURCHASES}?limit=2")).await;
    res.assert_status(200);
    assert_eq!(res.array("purchases").len(), 2);
}

#[tokio::test]
async fn purchases_offset() {
    let app = TestApp::new().await;
    let res = admin_get(&app, format!("{PURCHASES}?offset=7&limit=2")).await;
    res.assert_status(200);
    let ids: Vec<i64> = res
        .array("purchases")
        .iter()
        .map(|p| p["purchaseId"].as_i64().unwrap())
        .collect();
    assert_eq!(ids, [6, 5]);
}

#[tokio::test]
async fn purchase_by_id() {
    let app = TestApp::new().await;
    admin_get(&app, format!("{PURCHASES}/1"))
        .await
        .assert_status(200);
}

#[tokio::test]
async fn purchase_by_id_404() {
    let app = TestApp::new().await;
    admin_get(&app, format!("{PURCHASES}/999999"))
        .await
        .assert_error(404, "not_found");
}

#[tokio::test]
async fn deposits_list() {
    let app = TestApp::new().await;
    admin_get(&app, DEPOSITS).await.assert_status(200);
}

#[tokio::test]
async fn deposits_limit() {
    let app = TestApp::new().await;
    let res = admin_get(&app, format!("{DEPOSITS}?limit=2")).await;
    res.assert_status(200);
    assert_eq!(res.array("deposits").len(), 2);
}

#[tokio::test]
async fn deposits_offset() {
    let app = TestApp::new().await;
    let res = admin_get(&app, format!("{DEPOSITS}?offset=3&limit=2")).await;
    res.assert_status(200);
    let ids: Vec<i64> = res
        .array("deposits")
        .iter()
        .map(|d| d["depositId"].as_i64().unwrap())
        .collect();
    assert_eq!(ids, [2, 1]);
}

#[tokio::test]
async fn deposit_by_id() {
    let app = TestApp::new().await;
    admin_get(&app, format!("{DEPOSITS}/1"))
        .await
        .assert_status(200);
}

#[tokio::test]
async fn deposit_by_id_404() {
    let app = TestApp::new().await;
    admin_get(&app, format!("{DEPOSITS}/99999999"))
        .await
        .assert_error(404, "not_found");
}
