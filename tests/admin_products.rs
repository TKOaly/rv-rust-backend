#[macro_use]
mod common;
use common::*;
use serde_json::{Value, json};

const BASE: &str = "/api/v1/admin/products";
const BARCODE: &str = "5053990123506";
const NEW_BARCODE: &str = "575757575757";
const CATEGORY: i64 = 24;

fn url(barcode: &str) -> String {
    format!("{BASE}/{barcode}")
}

fn buy_in_url(barcode: &str) -> String {
    format!("{BASE}/{barcode}/buyIn")
}

fn history_url(barcode: &str) -> String {
    format!("{BASE}/{barcode}/purchaseHistory")
}

fn new_product() -> Value {
    json!({"barcode": NEW_BARCODE, "name": "Opossumin lihaa", "categoryId": CATEGORY,
           "buyPrice": 367, "sellPrice": 370, "stock": 1})
}

fn buy_in_body() -> Value {
    json!({"count": 1, "buyPrice": 1, "sellPrice": 1})
}

access_tests! {
    list:    GET   BASE;
    get:     GET   url(BARCODE);
    create:  POST  BASE, new_product();
    modify:  PATCH url(BARCODE), json!({"name": "Koalan lihaa"});
    buy_in:  POST  buy_in_url(BARCODE), buy_in_body();
    history: GET   history_url(BARCODE);
}

#[tokio::test]
async fn list_products() {
    let app = TestApp::new().await;
    app.get(BASE)
        .auth(Auth::AdminTerminal)
        .send()
        .await
        .assert_status(200);
}

#[tokio::test]
async fn get_product() {
    let app = TestApp::new().await;
    app.get(url(BARCODE))
        .auth(Auth::AdminTerminal)
        .send()
        .await
        .assert_status(200);
}

#[tokio::test]
async fn get_nonexistent_product() {
    let app = TestApp::new().await;
    app.get(url("666"))
        .auth(Auth::AdminTerminal)
        .send()
        .await
        .assert_error(404, "not_found");
}

#[tokio::test]
async fn create_product_persists_and_returns_it() {
    let app = TestApp::new().await;
    let res = app
        .post(BASE)
        .auth(Auth::AdminTerminal)
        .json(new_product())
        .send()
        .await;
    res.assert_status(201);

    for product in [&res.body, &app.get_product(NEW_BARCODE).await["product"]] {
        assert_eq!(product["barcode"], NEW_BARCODE);
        assert_eq!(product["name"], "Opossumin lihaa");
        assert_eq!(product["category"]["categoryId"], CATEGORY);
        assert_eq!(product["buyPrice"], 367);
        assert_eq!(product["sellPrice"], 370);
        assert_eq!(product["stock"], 1);
    }
}

#[tokio::test]
async fn create_product_barcode_taken() {
    let app = TestApp::new().await;
    let mut body = new_product();
    body["barcode"] = json!(BARCODE);
    app.post(BASE)
        .auth(Auth::AdminTerminal)
        .json(body)
        .send()
        .await
        .assert_error(409, "identifier_taken");
}

#[tokio::test]
async fn create_product_nonexistent_category() {
    let app = TestApp::new().await;
    let mut body = new_product();
    body["categoryId"] = json!(11111);
    app.post(BASE)
        .auth(Auth::AdminTerminal)
        .json(body)
        .send()
        .await
        .assert_error(400, "invalid_reference");
}

#[tokio::test]
async fn create_product_invalid_parameters() {
    let app = TestApp::new().await;
    // buyPrice and sellPrice missing
    app.post(BASE)
        .auth(Auth::AdminTerminal)
        .json(json!({"barcode": NEW_BARCODE, "name": "Opossumin lihaa", "categoryId": CATEGORY, "stock": 1}))
        .send()
        .await
        .assert_error(400, "bad_request");
}

#[tokio::test]
async fn modify_product_persists() {
    let app = TestApp::new().await;
    app.patch(url(BARCODE))
        .auth(Auth::AdminTerminal)
        .json(json!({"name": "Koalan lihaa", "categoryId": CATEGORY, "buyPrice": 367, "sellPrice": 370, "stock": 1}))
        .send()
        .await
        .assert_status(200);

    let product = &app.get_product(BARCODE).await["product"];
    assert_eq!(product["name"], "Koalan lihaa");
    assert_eq!(product["category"]["categoryId"], CATEGORY);
}

#[tokio::test]
async fn modify_only_some_fields_returns_and_persists() {
    let app = TestApp::new().await;
    let original = &app.get_product(BARCODE).await["product"];
    let res = app
        .patch(url(BARCODE))
        .auth(Auth::AdminTerminal)
        .json(json!({"buyPrice": 5000}))
        .send()
        .await;
    res.assert_status(200);
    assert_eq!(res.body["product"]["buyPrice"], 5000);

    let product = &app.get_product(BARCODE).await["product"];
    assert_eq!(product["buyPrice"], 5000);
    assert_eq!(product["sellPrice"], original["sellPrice"]);
}

#[tokio::test]
async fn modify_nonexistent_product() {
    let app = TestApp::new().await;
    app.patch(url("88888888"))
        .auth(Auth::AdminTerminal)
        .json(json!({"buyPrice": 5000}))
        .send()
        .await
        .assert_error(404, "not_found");
}

#[tokio::test]
async fn modify_product_nonexistent_category() {
    let app = TestApp::new().await;
    app.patch(url(BARCODE))
        .auth(Auth::AdminTerminal)
        .json(json!({"categoryId": 999}))
        .send()
        .await
        .assert_error(400, "invalid_reference");
}

#[tokio::test]
async fn modify_product_rejects_bad_bodies() {
    let app = TestApp::new().await;
    let cases = [
        ("wrong type", json!({"stock": false})),
        ("unknown field", json!({"aaa": 4})),
    ];
    for (label, body) in cases {
        let res = app
            .patch(url(BARCODE))
            .auth(Auth::AdminTerminal)
            .json(body)
            .send()
            .await;
        assert_eq!(res.status, 400, "{label}: {}", res.body);
        assert_eq!(res.body["error_code"], "bad_request", "{label}");
    }
}

#[tokio::test]
async fn buy_in_nonexistent_product() {
    let app = TestApp::new().await;
    app.post(buy_in_url("88888888"))
        .auth(Auth::AdminTerminal)
        .json(buy_in_body())
        .send()
        .await
        .assert_error(404, "not_found");
}

#[tokio::test]
async fn buy_in_invalid_request() {
    let app = TestApp::new().await;
    for field in ["count", "buyPrice", "sellPrice"] {
        let mut missing = buy_in_body();
        missing.as_object_mut().unwrap().remove(field);
        let res = app
            .post(buy_in_url(BARCODE))
            .auth(Auth::AdminTerminal)
            .json(missing)
            .send()
            .await;
        assert_eq!(res.status, 400, "should fail when {field} is missing");

        let mut negative = buy_in_body();
        negative[field] = json!(-1);
        let res = app
            .post(buy_in_url(BARCODE))
            .auth(Auth::AdminTerminal)
            .json(negative)
            .send()
            .await;
        assert_eq!(res.status, 400, "should fail when {field} is negative");
    }
}

#[tokio::test]
async fn buy_in_changes_stock() {
    let app = TestApp::new().await;

    let initial = app.get_product(BARCODE).await["product"]["stock"]
        .as_i64()
        .unwrap();

    let res = app
        .post(buy_in_url(BARCODE))
        .auth(Auth::AdminTerminal)
        .json(buy_in_body())
        .send()
        .await;
    res.assert_status(200);
    assert_eq!(res.i64("stock"), initial + 1);
    assert_eq!(
        app.get_product(BARCODE).await["product"]["stock"]
            .as_i64()
            .unwrap(),
        initial + 1
    );
}

#[tokio::test]
async fn buy_in_changes_buy_and_sell_price() {
    let app = TestApp::new().await;
    let before = &app.get_product(BARCODE).await["product"];
    let buy = before["buyPrice"].as_i64().unwrap();
    let sell = before["sellPrice"].as_i64().unwrap();

    let res = app
        .post(buy_in_url(BARCODE))
        .auth(Auth::AdminTerminal)
        .json(json!({"count": 1, "buyPrice": buy + 1, "sellPrice": sell + 1}))
        .send()
        .await;
    res.assert_status(200);
    assert_eq!(res.i64("sellPrice"), sell + 1);
    assert_eq!(res.i64("buyPrice"), buy + 1);

    let after = &app.get_product(BARCODE).await["product"];
    assert_eq!(after["sellPrice"].as_i64().unwrap(), sell + 1);
    assert_eq!(after["buyPrice"].as_i64().unwrap(), buy + 1);
}

#[tokio::test]
async fn product_purchase_history() {
    let app = TestApp::new().await;
    app.get(history_url(BARCODE))
        .auth(Auth::AdminTerminal)
        .send()
        .await
        .assert_status(200);
}

#[tokio::test]
async fn product_purchase_history_nonexistent_product() {
    let app = TestApp::new().await;
    app.get(history_url("333344445555"))
        .auth(Auth::AdminTerminal)
        .send()
        .await
        .assert_error(404, "not_found");
}
