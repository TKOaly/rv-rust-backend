#[macro_use]
mod common;
use common::*;
use serde_json::json;

const BASE: &str = "/api/v1/admin/preferences";
const KEY: &str = "/api/v1/admin/preferences/globalDefaultMargin";

access_tests! {
    list: GET   BASE;
    get:  GET   KEY;
    set:  PATCH KEY, json!({"value": 0.25});
}

#[tokio::test]
async fn list_returns_preferences() {
    let app = TestApp::new().await;
    app.get(BASE)
        .auth(Auth::AdminTerminal)
        .send()
        .await
        .assert_status(200);
}

#[tokio::test]
async fn get_by_key_returns_value() {
    let app = TestApp::new().await;
    let res = app.get(KEY).auth(Auth::AdminTerminal).send().await;
    res.assert_status(200);
    let pref = &res.body["preference"];
    assert!(pref.get("key").is_some() && pref.get("value").is_some());
    assert_eq!(pref["value"].as_f64().unwrap(), 0.23);
}

#[tokio::test]
async fn get_by_key_unknown_404() {
    let app = TestApp::new().await;
    app.get(format!("{BASE}/nonexistent"))
        .auth(Auth::AdminTerminal)
        .send()
        .await
        .assert_error(404, "not_found");
}

#[tokio::test]
async fn get_by_key_returns_default_for_undefined_preference() {
    let app = TestApp::new().await;
    let res = app
        .get(format!("{BASE}/defaultProductCategory"))
        .auth(Auth::AdminTerminal)
        .send()
        .await;
    res.assert_status(200);
    assert!(res.body["preference"].get("key").is_some());
    assert_eq!(res.body["preference"]["value"], 0);
}

#[tokio::test]
async fn set_unknown_key_404() {
    let app = TestApp::new().await;
    app.patch(format!("{BASE}/nonexistent"))
        .auth(Auth::AdminTerminal)
        .json(json!({"value": 0.25}))
        .send()
        .await
        .assert_error(404, "not_found");
}

#[tokio::test]
async fn set_value_is_returned_and_persisted() {
    let app = TestApp::new().await;
    let res = app
        .patch(KEY)
        .auth(Auth::AdminTerminal)
        .json(json!({"value": 0.25}))
        .send()
        .await;
    res.assert_status(200);
    assert_eq!(res.body["preference"]["value"].as_f64().unwrap(), 0.25);

    let after = app.get(KEY).auth(Auth::AdminTerminal).send().await;
    after.assert_status(200);
    assert_eq!(after.body["preference"]["value"].as_f64().unwrap(), 0.25);
}

#[tokio::test]
async fn set_invalid_value_400() {
    let app = TestApp::new().await;
    app.patch(KEY)
        .auth(Auth::AdminTerminal)
        .json(json!({"value": "asd"}))
        .send()
        .await
        .assert_error(400, "bad_request");
}
