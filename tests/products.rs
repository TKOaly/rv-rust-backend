#[macro_use]
mod common;
use common::*;
use serde_json::{Value, json};

const BASE: &str = "/api/v1/products";
const BUYABLE: &str = "8855702006834";
const HISTORY_PRODUCT: &str = "6417901011105";
const NEGATIVE_STOCK_PRODUCT: &str = "6415600025300";
const NEGATIVE_PRICE_PRODUCT: &str = "72465243";
const MISSING_PRODUCT: &str = "1234567890123";

fn url(barcode: &str) -> String {
    format!("{BASE}/{barcode}")
}

auth_tests! {
    search:   POST format!("{BASE}/search"), json!({"query": "koff III"});
    list:     GET  BASE;
    get:      GET  url("5053990127443");
    purchase: POST format!("{}/purchase", url(BUYABLE)), json!({"count": 1});
}

async fn product_stock_and_price(app: &TestApp, barcode: &str) -> (i64, i64) {
    let product = &app.get_product(barcode).await["product"];
    (
        product["stock"].as_i64().unwrap(),
        product["sellPrice"].as_i64().unwrap(),
    )
}

async fn purchase(app: &TestApp, barcode: &str, count: Value, auth: Auth) -> Response {
    app.post(format!("{}/purchase", url(barcode)))
        .auth(auth)
        .json(json!({ "count": count }))
        .send()
        .await
}

async fn return_product(app: &TestApp, barcode: &str, auth: Auth) -> Response {
    app.post(format!("{}/return", url(barcode)))
        .auth(auth)
        .send()
        .await
}

async fn search(app: &TestApp, query: &str) -> Response {
    app.post(format!("{BASE}/search"))
        .auth(Auth::UserTerminal)
        .json(json!({ "query": query }))
        .send()
        .await
}

async fn purchase_history_len(app: &TestApp) -> usize {
    app.get("/api/v1/user/purchaseHistory")
        .auth(Auth::UserTerminal)
        .send()
        .await
        .array("purchases")
        .len()
}

#[tokio::test]
async fn search_matches() {
    let app = TestApp::new().await;
    let cases = [
        ("barcode", "6415600026994", 1),
        ("name", "koff III", 1),
        ("no match", "motivaatio", 0),
    ];
    for (label, query, expected) in cases {
        let res = search(&app, query).await;
        res.assert_status(200);
        assert_eq!(res.array("products").len(), expected, "{label}");
    }
}

#[tokio::test]
async fn search_invalid_parameters() {
    let app = TestApp::new().await;
    app.post(format!("{BASE}/search"))
        .auth(Auth::UserTerminal)
        .json(json!({"prii": "prää"}))
        .send()
        .await
        .assert_error(400, "bad_request");
}

#[tokio::test]
async fn search_accessible_in_rv_terminal_no_login() {
    let app = TestApp::new().await;
    let res = app
        .post(format!("{BASE}/publicSearch"))
        .header("Rv-Terminal-Secret", rv_terminal_secret())
        .json(json!({"query": "6415600026994"}))
        .send()
        .await;

    res.assert_status(200);
    assert_eq!(res.array("products").len(), 1);
}

#[tokio::test]
async fn list_all_products() {
    let app = TestApp::new().await;
    app.get(BASE)
        .auth(Auth::UserTerminal)
        .send()
        .await
        .assert_status(200);
}

#[tokio::test]
async fn get_product_by_barcode() {
    let app = TestApp::new().await;
    app.get(url("5053990127443"))
        .auth(Auth::UserTerminal)
        .send()
        .await
        .assert_status(200);
}

#[tokio::test]
async fn get_nonexistent_product_404() {
    let app = TestApp::new().await;
    app.get(url("99999995"))
        .auth(Auth::UserTerminal)
        .send()
        .await
        .assert_error(404, "not_found");
}

#[tokio::test]
async fn purchase_deducts_balance_and_stock() {
    let app = TestApp::new().await;
    let old_balance = app.get_user_balance(1).await;
    let (old_stock, price) = product_stock_and_price(&app, BUYABLE).await;

    let res = purchase(&app, BUYABLE, json!(1), Auth::UserTerminal).await;
    res.assert_status(200);

    let new_balance = app.get_user_balance(1).await;
    let (new_stock, _) = product_stock_and_price(&app, BUYABLE).await;
    assert_eq!(new_balance, old_balance - price);
    assert_eq!(new_balance, res.i64("accountBalance"));
    assert_eq!(new_stock, old_stock - 1);
    assert_eq!(new_stock, res.i64("productStock"));
}

#[tokio::test]
async fn purchase_creates_history_event() {
    let app = TestApp::new().await;
    let before_len = purchase_history_len(&app).await;

    let res = purchase(&app, HISTORY_PRODUCT, json!(1), Auth::UserTerminal).await;
    res.assert_status(200);
    assert_eq!(res.array("purchases").len(), 1);

    let after = app
        .get("/api/v1/user/purchaseHistory")
        .auth(Auth::UserTerminal)
        .send()
        .await;
    let purchases = after.array("purchases");
    assert_eq!(purchases.len(), before_len + 1);

    let newest = &purchases[0];
    assert_eq!(newest["product"]["barcode"], HISTORY_PRODUCT);
}

#[tokio::test]
async fn multibuy_creates_multiple_history_events() {
    let app = TestApp::new().await;
    let before_len = purchase_history_len(&app).await;

    let res = purchase(&app, HISTORY_PRODUCT, json!(3), Auth::UserTerminal).await;
    res.assert_status(200);
    assert_eq!(res.array("purchases").len(), 3);
    assert_eq!(purchase_history_len(&app).await, before_len + 3);
}

#[tokio::test]
async fn purchase_allowed_with_negative_stock() {
    let app = TestApp::new().await;
    let (old_stock, _) = product_stock_and_price(&app, NEGATIVE_STOCK_PRODUCT).await;
    assert!(
        old_stock < 0,
        "fixture: {NEGATIVE_STOCK_PRODUCT} must start with negative stock"
    );

    purchase(&app, NEGATIVE_STOCK_PRODUCT, json!(1), Auth::UserTerminal)
        .await
        .assert_status(200);

    let (new_stock, _) = product_stock_and_price(&app, NEGATIVE_STOCK_PRODUCT).await;
    assert_eq!(new_stock, old_stock - 1);
}

#[tokio::test]
async fn purchase_allowed_with_negative_price() {
    let app = TestApp::new().await;
    let (old_stock, price) = product_stock_and_price(&app, NEGATIVE_PRICE_PRODUCT).await;
    assert!(
        price < 0,
        "fixture: {NEGATIVE_PRICE_PRODUCT} price must be negative"
    );

    purchase(&app, NEGATIVE_PRICE_PRODUCT, json!(1), Auth::UserTerminal)
        .await
        .assert_status(200);

    let (new_stock, _) = product_stock_and_price(&app, NEGATIVE_PRICE_PRODUCT).await;
    assert_eq!(new_stock, old_stock - 1);
}

#[tokio::test]
async fn purchase_nonexistent_product_404() {
    let app = TestApp::new().await;
    purchase(&app, MISSING_PRODUCT, json!(1), Auth::UserTerminal)
        .await
        .assert_error(404, "not_found");
}

#[tokio::test]
async fn purchase_insufficient_funds() {
    let app = TestApp::new().await;
    app.set_user_balance(1, 0).await;
    purchase(&app, BUYABLE, json!(1), Auth::UserTerminal)
        .await
        .assert_error(403, "insufficient_funds");
}

#[tokio::test]
async fn purchase_fails_if_not_logged_in_from_terminal() {
    let app = TestApp::new().await;
    purchase(&app, BUYABLE, json!(1), Auth::User)
        .await
        .assert_status(403);
}

#[tokio::test]
async fn purchase_with_fractional_count_is_bad_request() {
    let app = TestApp::new().await;
    purchase(&app, HISTORY_PRODUCT, json!(1.8), Auth::UserTerminal)
        .await
        .assert_error(400, "bad_request");
}

#[tokio::test]
async fn return_restores_balance_and_stock() {
    let app = TestApp::new().await;
    let old_balance = app.get_user_balance(1).await;
    let (old_stock, _) = product_stock_and_price(&app, BUYABLE).await;

    purchase(&app, BUYABLE, json!(1), Auth::UserTerminal)
        .await
        .assert_status(200);
    return_product(&app, BUYABLE, Auth::UserTerminal)
        .await
        .assert_status(200);

    assert_eq!(app.get_user_balance(1).await, old_balance);
    assert_eq!(product_stock_and_price(&app, BUYABLE).await.0, old_stock);
}

#[tokio::test]
async fn returning_twice_restores_twice() {
    let app = TestApp::new().await;
    let old_balance = app.get_user_balance(1).await;
    let (old_stock, _) = product_stock_and_price(&app, BUYABLE).await;

    purchase(&app, BUYABLE, json!(2), Auth::UserTerminal)
        .await
        .assert_status(200);
    return_product(&app, BUYABLE, Auth::UserTerminal)
        .await
        .assert_status(200);
    return_product(&app, BUYABLE, Auth::UserTerminal)
        .await
        .assert_status(200);

    assert_eq!(app.get_user_balance(1).await, old_balance);
    assert_eq!(product_stock_and_price(&app, BUYABLE).await.0, old_stock);
}

#[tokio::test]
async fn return_nonexistent_product_403() {
    let app = TestApp::new().await;
    return_product(&app, MISSING_PRODUCT, Auth::UserTerminal)
        .await
        .assert_status(403);
}

#[tokio::test]
async fn return_without_recent_purchases_403() {
    let app = TestApp::new().await;
    return_product(&app, BUYABLE, Auth::UserTerminal)
        .await
        .assert_status(403);
}

#[tokio::test]
async fn return_after_already_returned_changes_nothing() {
    let app = TestApp::new().await;
    purchase(&app, BUYABLE, json!(1), Auth::UserTerminal)
        .await
        .assert_status(200);
    return_product(&app, BUYABLE, Auth::UserTerminal)
        .await
        .assert_status(200);

    let old_balance = app.get_user_balance(1).await;
    let (old_stock, _) = product_stock_and_price(&app, BUYABLE).await;

    return_product(&app, BUYABLE, Auth::UserTerminal)
        .await
        .assert_status(403);

    assert_eq!(app.get_user_balance(1).await, old_balance);
    assert_eq!(product_stock_and_price(&app, BUYABLE).await.0, old_stock);
}

#[tokio::test]
async fn return_fails_if_not_logged_in_from_terminal() {
    let app = TestApp::new().await;
    purchase(&app, BUYABLE, json!(1), Auth::UserTerminal)
        .await
        .assert_status(200);
    return_product(&app, BUYABLE, Auth::User)
        .await
        .assert_status(403);
}
