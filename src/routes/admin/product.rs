use axum::{
    Extension, Json, Router,
    extract::{Path, State},
    http::StatusCode,
    response::IntoResponse,
    routing::get,
};
use serde::Deserialize;

use crate::{
    db::{self},
    error::AppError,
    middleware::auth::AuthUser,
    routes::product::{get_product_by_barcode, get_products},
    state::AppState,
};


#[derive(Deserialize)]
pub struct AddProductRequest {
    pub barcode: String,
    pub name: String,
    pub category_id: i32,
    #[serde(rename = "buyPrice")]
    pub buy_price: i32,
    #[serde(rename = "sellPrice")]
    pub sell_price: i32,
    pub stock: i32,
}

#[derive(Deserialize)]
pub struct UpdateProductRequest {
    pub barcode: Option<String>,
    pub name: Option<String>,
    pub category_id: Option<i32>,
    #[serde(rename = "buyPrice")]
    pub buy_price: Option<i32>,
    #[serde(rename = "sellPrice")]
    pub sell_price: Option<i32>,
    pub stock: Option<i32>,
}

pub fn routes() -> Router<AppState> {
    Router::new()
        .route("/", get(get_products))
        .route("/{barcode}", get(get_product_by_barcode))
}
