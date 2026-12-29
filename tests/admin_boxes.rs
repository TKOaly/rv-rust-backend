mod common;

use common::*;
use serde_json::{Value, json};

const BOXES: &str = "/api/v1/admin/boxes";
const BOX: &str = "/api/v1/admin/boxes/01880335";
const OTHER_BOX: &str = "/api/v1/admin/boxes/01766752";
const BUY_IN: &str = "/api/v1/admin/boxes/01880335/buyIn";

fn new_box() -> Value {
    json!({
        "boxBarcode": "12345678",
        "itemsPerBox": 3,
        "productBarcode": "6415600540889"
    })
}

access_tests! {
    list_access: GET BOXES;
    get_access: GET BOX;
    create_access: POST BOXES, new_box();
    search_access: POST "/api/v1/admin/boxes/search", json!({"query": "A. Le Coq"});
    modify_access: PATCH BOX, json!({"itemsPerBox": 6});
    delete_access: DELETE BOX;
    buy_in_access: POST BUY_IN, json!({"boxCount": 1, "productBuyPrice": 50, "productSellPrice": 51});
}

#[tokio::test]
async fn list_boxes() {
    let app = TestApp::new().await;
    app.get(BOXES)
        .auth(Auth::AdminTerminal)
        .send()
        .await
        .assert_status(200);
}

#[tokio::test]
async fn list_boxes_by_item_barcode() {
    let app = TestApp::new().await;
    let res = app
        .get("/api/v1/admin/boxes?itembarcode=4740098010166")
        .auth(Auth::AdminTerminal)
        .send()
        .await;

    res.assert_status(200);

    let boxes = res.array("boxes");
    assert_eq!(boxes.len(), 5);
    for item in boxes {
        assert_eq!(item["product"]["barcode"], "4740098010166");
    }
}

#[tokio::test]
async fn search_boxes() {
    let app = TestApp::new().await;

    for (query, expected) in [
        ("4740098010166", 5),
        ("8810337568652", 1),
        ("A. Le Coq", 5),
        ("motivaatio", 0),
    ] {
        let res = app
            .post("/api/v1/admin/boxes/search")
            .auth(Auth::AdminTerminal)
            .json(json!({"query": query}))
            .send()
            .await;

        res.assert_status(200);
        assert_eq!(res.array("boxes").len(), expected, "query: {query}");
    }
}

#[tokio::test]
async fn get_by_barcode() {
    let app = TestApp::new().await;
    app.get(OTHER_BOX)
        .auth(Auth::AdminTerminal)
        .send()
        .await
        .assert_status(200);
}

#[tokio::test]
async fn get_by_barcode_nonexistent() {
    let app = TestApp::new().await;
    app.get("/api/v1/admin/boxes/00000000")
        .auth(Auth::AdminTerminal)
        .send()
        .await
        .assert_error(404, "not_found");
}

#[tokio::test]
async fn create_box() {
    let app = TestApp::new().await;
    app.post(BOXES)
        .auth(Auth::AdminTerminal)
        .json(new_box())
        .send()
        .await
        .assert_status(201);

    let stored = app.get_box("12345678").await;
    assert_eq!(stored["box"]["boxBarcode"], "12345678");
    assert_eq!(stored["box"]["itemsPerBox"], 3);
    assert_eq!(stored["box"]["product"]["barcode"], "6415600540889");
}

#[tokio::test]
async fn create_box_returns_it() {
    let app = TestApp::new().await;
    let res = app
        .post(BOXES)
        .auth(Auth::AdminTerminal)
        .json(new_box())
        .send()
        .await;

    res.assert_status(201);
    assert_eq!(res.body["box"]["boxBarcode"], "12345678");
    assert_eq!(res.body["box"]["itemsPerBox"], 3);
    assert_eq!(res.body["box"]["product"]["barcode"], "6415600540889");
}

#[tokio::test]
async fn create_box_barcode_taken() {
    let app = TestApp::new().await;
    app.post(BOXES)
        .auth(Auth::AdminTerminal)
        .json(json!({
            "boxBarcode": "01880335",
            "itemsPerBox": 3,
            "productBarcode": "6415600540889"
        }))
        .send()
        .await
        .assert_error(409, "identifier_taken");
}

#[tokio::test]
async fn create_box_nonexistent_product() {
    let app = TestApp::new().await;
    app.post(BOXES)
        .auth(Auth::AdminTerminal)
        .json(json!({
            "boxBarcode": "12345678",
            "itemsPerBox": 2,
            "productBarcode": "00000000"
        }))
        .send()
        .await
        .assert_error(400, "invalid_reference");
}

#[tokio::test]
async fn create_box_invalid_parameters() {
    let app = TestApp::new().await;
    app.post(BOXES)
        .auth(Auth::AdminTerminal)
        .json(json!({
            "boxBarcode": "",
            "itemsPerBox": 2,
            "productBarcode": "6415600540889"
        }))
        .send()
        .await
        .assert_error(400, "bad_request");
}

#[tokio::test]
async fn modify_box() {
    let app = TestApp::new().await;
    app.patch(BOX)
        .auth(Auth::AdminTerminal)
        .json(json!({"itemsPerBox": 6, "productBarcode": "6415600540889"}))
        .send()
        .await
        .assert_status(200);

    let stored = app.get_box("01880335").await;
    assert_eq!(stored["box"]["itemsPerBox"], 6);
    assert_eq!(stored["box"]["product"]["barcode"], "6415600540889");
}

#[tokio::test]
async fn modify_box_partially() {
    let app = TestApp::new().await;
    let original = app.get_box("01880335").await;

    app.patch(BOX)
        .auth(Auth::AdminTerminal)
        .json(json!({"productBarcode": "6415600540889"}))
        .send()
        .await
        .assert_status(200);

    let stored = app.get_box("01880335").await;
    assert_eq!(stored["box"]["product"]["barcode"], "6415600540889");
    assert_eq!(stored["box"]["itemsPerBox"], original["box"]["itemsPerBox"]);
}

#[tokio::test]
async fn modify_box_returns_it() {
    let app = TestApp::new().await;
    let res = app
        .patch(BOX)
        .auth(Auth::AdminTerminal)
        .json(json!({"itemsPerBox": 49, "productBarcode": "6415600540889"}))
        .send()
        .await;

    res.assert_status(200);
    assert_eq!(res.body["box"]["itemsPerBox"], 49);
    assert_eq!(res.body["box"]["product"]["barcode"], "6415600540889");
}

#[tokio::test]
async fn modify_nonexistent_box() {
    let app = TestApp::new().await;
    app.patch("/api/v1/admin/boxes/88888888")
        .auth(Auth::AdminTerminal)
        .json(json!({"itemsPerBox": 3, "productBarcode": "6415600540889"}))
        .send()
        .await
        .assert_error(404, "not_found");
}

#[tokio::test]
async fn modify_box_nonexistent_product() {
    let app = TestApp::new().await;
    app.patch(BOX)
        .auth(Auth::AdminTerminal)
        .json(json!({"itemsPerBox": 6, "productBarcode": "55555555"}))
        .send()
        .await
        .assert_error(400, "invalid_reference");
}

#[tokio::test]
async fn modify_box_invalid_parameters() {
    let app = TestApp::new().await;
    app.patch(BOX)
        .auth(Auth::AdminTerminal)
        .json(json!({"itemsPerBox": -1, "productBarcode": "6415600540889"}))
        .send()
        .await
        .assert_error(400, "bad_request");
}

#[tokio::test]
async fn modify_box_unknown_fields() {
    let app = TestApp::new().await;
    app.patch(BOX)
        .auth(Auth::AdminTerminal)
        .json(json!({"abcd": -1}))
        .send()
        .await
        .assert_error(400, "bad_request");
}

#[tokio::test]
async fn delete_box() {
    let app = TestApp::new().await;
    app.delete(BOX)
        .auth(Auth::AdminTerminal)
        .send()
        .await
        .assert_status(200);

    app.get(BOX)
        .auth(Auth::AdminTerminal)
        .send()
        .await
        .assert_error(404, "not_found");
}

#[tokio::test]
async fn delete_nonexistent_box() {
    let app = TestApp::new().await;
    app.delete("/api/v1/admin/boxes/88888888")
        .auth(Auth::AdminTerminal)
        .send()
        .await
        .assert_error(404, "not_found");
}

#[tokio::test]
async fn delete_box_returns_it() {
    let app = TestApp::new().await;
    let original = app.get_box("01880335").await;

    let res = app.delete(BOX).auth(Auth::AdminTerminal).send().await;

    res.assert_status(200);
    assert_eq!(
        res.body["deletedBox"]["product"]["barcode"],
        original["box"]["product"]["barcode"]
    );
    assert_eq!(
        res.body["deletedBox"]["itemsPerBox"],
        original["box"]["itemsPerBox"]
    );
}

#[tokio::test]
async fn buy_in_nonexistent_box() {
    let app = TestApp::new().await;
    app.post("/api/v1/admin/boxes/88888888/buyIn")
        .auth(Auth::AdminTerminal)
        .json(json!({"boxCount": 1, "productBuyPrice": 1, "productSellPrice": 1}))
        .send()
        .await
        .assert_error(404, "not_found");
}

#[tokio::test]
async fn buy_in_updates_stock() {
    let app = TestApp::new().await;
    let original = app.get_box("01880335").await;
    let other = app.get_box("01766752").await;
    let product = &original["box"]["product"];
    let stock = product["stock"]
        .as_i64()
        .expect("stock should be an integer");
    let items_per_box = original["box"]["itemsPerBox"]
        .as_i64()
        .expect("itemsPerBox should be an integer");
    let expected = stock + items_per_box;

    let res = app
        .post(BUY_IN)
        .auth(Auth::AdminTerminal)
        .json(json!({
            "boxCount": 1,
            "productBuyPrice": product["buyPrice"],
            "productSellPrice": product["sellPrice"]
        }))
        .send()
        .await;

    res.assert_status(200);
    assert_eq!(res.i64("productStock"), expected);

    let stored = app.get_box("01880335").await;
    assert_eq!(stored["box"]["product"]["stock"], expected);

    let other_stored = app.get_box("01766752").await;
    assert_eq!(
        other_stored["box"]["product"]["stock"],
        other["box"]["product"]["stock"]
    );
}

#[tokio::test]
async fn buy_in_updates_prices() {
    let app = TestApp::new().await;
    let original = app.get_box("01880335").await;
    let buy_price = original["box"]["product"]["buyPrice"]
        .as_i64()
        .expect("buyPrice should be an integer")
        + 1;
    let sell_price = original["box"]["product"]["sellPrice"]
        .as_i64()
        .expect("sellPrice should be an integer")
        + 1;

    app.post(BUY_IN)
        .auth(Auth::AdminTerminal)
        .json(json!({
            "boxCount": 1,
            "productBuyPrice": buy_price,
            "productSellPrice": sell_price
        }))
        .send()
        .await
        .assert_status(200);

    let stored = app.get_box("01880335").await;
    assert_eq!(stored["box"]["product"]["buyPrice"], buy_price);
    assert_eq!(stored["box"]["product"]["sellPrice"], sell_price);
}

#[tokio::test]
async fn buy_in_invalid_parameters() {
    let app = TestApp::new().await;
    let valid = json!({"boxCount": 1, "productBuyPrice": 1, "productSellPrice": 1});

    for field in ["boxCount", "productBuyPrice", "productSellPrice"] {
        let mut missing = valid.clone();
        missing
            .as_object_mut()
            .expect("request should be an object")
            .remove(field);

        let mut negative = valid.clone();
        negative[field] = json!(-1);

        for body in [missing, negative] {
            app.post(BUY_IN)
                .auth(Auth::AdminTerminal)
                .json(body)
                .send()
                .await
                .assert_error(400, "bad_request");
        }
    }
}
