pub mod v1;
pub mod v2;

use serde::Deserialize;

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct LoginRfidRequest {
    rfid: String,
    rv_terminal_secret: Option<String>,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct LoginRequest {
    username: String,
    password: String,
    rv_terminal_secret: Option<String>,
    #[allow(dead_code)]
    password_reset: Option<bool>,
}
