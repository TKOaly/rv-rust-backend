mod common;

use common::*;
use serde_json::json;

#[tokio::test]
#[ignore = "feature not implemented yet"]
async fn list_categories() {
    let app = TestApp::new().await;
    app.get("/api/v1/admin/categories")
        .auth(Auth::AdminTerminal)
        .send()
        .await
        .assert_status(200);
}

#[tokio::test]
#[ignore = "feature not implemented yet"]
async fn list_forbidden_for_user() {
    let app = TestApp::new().await;
    app.get("/api/v1/admin/categories")
        .auth(Auth::User)
        .send()
        .await
        .assert_error(403, "not_authorized");
}

#[tokio::test]
#[ignore = "feature not implemented yet"]
async fn list_needs_auth() {
    let app = TestApp::new().await;
    app.get("/api/v1/admin/categories")
        .send()
        .await
        .assert_error(401, "invalid_token");
}

#[tokio::test]
#[ignore = "feature not implemented yet"]
async fn get_by_id() {
    let app = TestApp::new().await;
    app.get_category(11).await;
}

#[tokio::test]
#[ignore = "feature not implemented yet"]
async fn get_by_id_nonexistent() {
    let app = TestApp::new().await;
    app.get("/api/v1/admin/categories/666")
        .auth(Auth::AdminTerminal)
        .send()
        .await
        .assert_error(404, "not_found");
}

#[tokio::test]
#[ignore = "feature not implemented yet"]
async fn get_by_id_forbidden_for_user() {
    let app = TestApp::new().await;
    app.get("/api/v1/admin/categories/11")
        .auth(Auth::User)
        .send()
        .await
        .assert_error(403, "not_authorized");
}

#[tokio::test]
#[ignore = "feature not implemented yet"]
async fn get_by_id_needs_auth() {
    let app = TestApp::new().await;
    app.get("/api/v1/admin/categories/11")
        .send()
        .await
        .assert_error(401, "invalid_token");
}

#[tokio::test]
#[ignore = "feature not implemented yet"]
async fn create_category() {
    let app = TestApp::new().await;
    let res = app
        .post("/api/v1/admin/categories")
        .auth(Auth::AdminTerminal)
        .json(json!({"description": "Food waste"}))
        .send()
        .await;

    res.assert_status(201);

    let new_id = res.body["category"]["categoryId"]
        .as_i64()
        .expect("categoryId should be an integer");
    let stored = app.get_category(new_id).await;

    assert_eq!(stored["category"]["description"], "Food waste");
}

#[tokio::test]
#[ignore = "feature not implemented yet"]
async fn create_category_returns_it() {
    let app = TestApp::new().await;
    let res = app
        .post("/api/v1/admin/categories")
        .auth(Auth::AdminTerminal)
        .json(json!({"description": "Food waste"}))
        .send()
        .await;

    res.assert_status(201);
    assert_eq!(res.body["category"]["description"], "Food waste");
}

#[tokio::test]
#[ignore = "feature not implemented yet"]
async fn create_category_invalid_parameters() {
    let app = TestApp::new().await;
    app.post("/api/v1/admin/categories")
        .auth(Auth::AdminTerminal)
        .json(json!({"abcd": 1}))
        .send()
        .await
        .assert_error(400, "bad_request");
}

#[tokio::test]
#[ignore = "feature not implemented yet"]
async fn create_category_forbidden_for_user() {
    let app = TestApp::new().await;
    app.post("/api/v1/admin/categories")
        .auth(Auth::User)
        .json(json!({"description": "Food waste"}))
        .send()
        .await
        .assert_error(403, "not_authorized");
}

#[tokio::test]
#[ignore = "feature not implemented yet"]
async fn create_category_needs_auth() {
    let app = TestApp::new().await;
    app.post("/api/v1/admin/categories")
        .json(json!({"description": "Food waste"}))
        .send()
        .await
        .assert_error(401, "invalid_token");
}

#[tokio::test]
#[ignore = "feature not implemented yet"]
async fn modify_category() {
    let app = TestApp::new().await;
    app.patch("/api/v1/admin/categories/20")
        .auth(Auth::AdminTerminal)
        .json(json!({"description": "Radioactive waste"}))
        .send()
        .await
        .assert_status(200);

    let stored = app.get_category(20).await;
    assert_eq!(stored["category"]["description"], "Radioactive waste");
}

#[tokio::test]
#[ignore = "feature not implemented yet"]
async fn modify_category_returns_it() {
    let app = TestApp::new().await;
    let res = app
        .patch("/api/v1/admin/categories/20")
        .auth(Auth::AdminTerminal)
        .json(json!({"description": "Radioactive waste"}))
        .send()
        .await;

    res.assert_status(200);
    assert_eq!(res.body["category"]["description"], "Radioactive waste");
}

#[tokio::test]
#[ignore = "feature not implemented yet"]
async fn modify_nonexistent_category() {
    let app = TestApp::new().await;
    app.patch("/api/v1/admin/categories/88888888")
        .auth(Auth::AdminTerminal)
        .json(json!({"description": "Radioactive waste"}))
        .send()
        .await
        .assert_error(404, "not_found");
}

#[tokio::test]
#[ignore = "feature not implemented yet"]
async fn modify_category_invalid_parameters() {
    let app = TestApp::new().await;
    app.patch("/api/v1/admin/categories/20")
        .auth(Auth::AdminTerminal)
        .json(json!({"description": 5}))
        .send()
        .await
        .assert_error(400, "bad_request");
}

#[tokio::test]
#[ignore = "feature not implemented yet"]
async fn modify_category_unknown_fields() {
    let app = TestApp::new().await;
    app.patch("/api/v1/admin/categories/20")
        .auth(Auth::AdminTerminal)
        .json(json!({"xyz": "asd"}))
        .send()
        .await
        .assert_error(400, "bad_request");
}

#[tokio::test]
#[ignore = "feature not implemented yet"]
async fn modify_category_forbidden_for_user() {
    let app = TestApp::new().await;
    app.patch("/api/v1/admin/categories/20")
        .auth(Auth::User)
        .json(json!({"description": "Radioactive waste"}))
        .send()
        .await
        .assert_error(403, "not_authorized");
}

#[tokio::test]
#[ignore = "feature not implemented yet"]
async fn modify_category_needs_auth() {
    let app = TestApp::new().await;
    app.patch("/api/v1/admin/categories/20")
        .json(json!({"description": "Radioactive waste"}))
        .send()
        .await
        .assert_error(401, "invalid_token");
}

#[tokio::test]
#[ignore = "feature not implemented yet"]
async fn delete_category() {
    let app = TestApp::new().await;

    app.delete("/api/v1/admin/categories/20")
        .auth(Auth::AdminTerminal)
        .send()
        .await
        .assert_status(200);

    app.get("/api/v1/admin/categories/20")
        .auth(Auth::AdminTerminal)
        .send()
        .await
        .assert_error(404, "not_found");
}

#[tokio::test]
#[ignore = "feature not implemented yet"]
async fn delete_returns_deleted_category_and_moved_items() {
    let app = TestApp::new().await;
    let original = app.get_category(20).await;

    let res = app
        .delete("/api/v1/admin/categories/20")
        .auth(Auth::AdminTerminal)
        .send()
        .await;

    res.assert_status(200);
    assert_eq!(
        res.body["deletedCategory"]["description"],
        original["category"]["description"]
    );

    let moved = res.body["movedProducts"]
        .as_array()
        .expect("movedProducts should be an array");

    assert!(moved.iter().any(|barcode| barcode == "7310960718116"));
}

#[tokio::test]
#[ignore = "feature not implemented yet"]
async fn delete_moves_items_to_default_category() {
    let app = TestApp::new().await;

    let pre = app
        .get("/api/v1/admin/products")
        .auth(Auth::AdminTerminal)
        .send()
        .await;
    pre.assert_status(200);

    let mut initial: Vec<String> = pre.body["products"]
        .as_array()
        .expect("products should be an array")
        .iter()
        .filter(|product| product["category"]["categoryId"] == 20)
        .map(|product| {
            product["barcode"]
                .as_str()
                .expect("barcode should be a string")
                .to_string()
        })
        .collect();
    initial.sort();

    let res = app
        .delete("/api/v1/admin/categories/20")
        .auth(Auth::AdminTerminal)
        .send()
        .await;
    res.assert_status(200);

    let mut moved: Vec<String> = res.body["movedProducts"]
        .as_array()
        .expect("movedProducts should be an array")
        .iter()
        .map(|barcode| {
            barcode
                .as_str()
                .expect("moved barcode should be a string")
                .to_string()
        })
        .collect();
    moved.sort();

    assert_eq!(moved, initial);

    let post = app
        .get("/api/v1/admin/products")
        .auth(Auth::AdminTerminal)
        .send()
        .await;
    post.assert_status(200);

    for product in post.body["products"]
        .as_array()
        .expect("products should be an array")
    {
        let barcode = product["barcode"]
            .as_str()
            .expect("barcode should be a string");

        if initial.iter().any(|item| item == barcode) {
            assert_ne!(product["category"]["categoryId"], 20);
        }
    }
}

#[tokio::test]
#[ignore = "feature not implemented yet"]
async fn delete_prevents_adding_products_to_the_category() {
    let app = TestApp::new().await;

    app.delete("/api/v1/admin/categories/20")
        .auth(Auth::AdminTerminal)
        .send()
        .await
        .assert_status(200);

    app.post("/api/v1/admin/products")
        .auth(Auth::AdminTerminal)
        .json(json!({
            "barcode": "575757575757",
            "name": "Epäonnistuvaa ruokaa",
            "categoryId": 20,
            "buyPrice": 367,
            "sellPrice": 370,
            "stock": 1
        }))
        .send()
        .await
        .assert_error(400, "invalid_reference");
}

#[tokio::test]
#[ignore = "feature not implemented yet"]
async fn delete_nonexistent_category() {
    let app = TestApp::new().await;
    app.delete("/api/v1/admin/categories/9999")
        .auth(Auth::AdminTerminal)
        .send()
        .await
        .assert_error(404, "not_found");
}

#[tokio::test]
#[ignore = "feature not implemented yet"]
async fn delete_default_category_forbidden() {
    let app = TestApp::new().await;
    app.delete("/api/v1/admin/categories/0")
        .auth(Auth::AdminTerminal)
        .send()
        .await
        .assert_error(403, "forbidden_reference");
}

#[tokio::test]
#[ignore = "feature not implemented yet"]
async fn delete_category_forbidden_for_user() {
    let app = TestApp::new().await;
    app.delete("/api/v1/admin/categories/20")
        .auth(Auth::User)
        .send()
        .await
        .assert_error(403, "not_authorized");
}

#[tokio::test]
#[ignore = "feature not implemented yet"]
async fn delete_category_needs_auth() {
    let app = TestApp::new().await;
    app.delete("/api/v1/admin/categories/20")
        .send()
        .await
        .assert_error(401, "invalid_token");
}
