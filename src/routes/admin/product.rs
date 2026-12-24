use axum::{
    Extension, Json, Router,
    extract::{Path, State},
    http::StatusCode,
    response::IntoResponse,
    routing::{delete, get, patch, post},
};
use serde::{Deserialize, Serialize};

use crate::{
    db::{self, history::PurchaseHistoryProductData, product::Product},
    error::AppError,
    extractors::AppJson,
    middleware::auth::AuthUser,
    routes::product::{get_product_by_barcode, get_products},
    state::AppState,
};

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct AddProductRequest {
    pub barcode: String,
    pub name: String,
    pub category_id: i32,
    pub buy_price: i32,
    pub sell_price: i32,
    pub stock: i32,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct UpdateProductRequest {
    pub barcode: Option<String>,
    pub name: Option<String>,
    pub category_id: Option<i32>,
    pub buy_price: Option<i32>,
    pub sell_price: Option<i32>,
    pub stock: Option<i32>,
}

impl From<BuyInRequest> for UpdateProductRequest {
    fn from(request: BuyInRequest) -> Self {
        Self {
            barcode: None,
            name: None,
            category_id: None,
            buy_price: Some(request.buy_price),
            sell_price: Some(request.sell_price),
            stock: None,
        }
    }
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct BuyInRequest {
    sell_price: i32,
    buy_price: i32,
    count: i32,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct BuyInResponse {
    sell_price: i32,
    buy_price: i32,
    stock: i32,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct DeleteProductResponse {
    deleted_product: Product,
}

#[derive(Serialize)]
struct PurchasesResponse {
    purchases: Vec<PurchaseHistoryProductData>,
}

#[derive(Serialize)]
struct PurchaseResponse {
    purchase: PurchaseHistoryProductData,
}

pub fn routes() -> Router<AppState> {
    Router::new()
        .route("/", get(get_products))
        .route("/", post(create_product))
        .route("/{barcode}", get(get_product_by_barcode))
        .route("/{barcode}", patch(update_product))
        .route("/{barcode}", delete(delete_product))
        .route("/{barcode}/buyIn", post(product_buy_in))
        .route("/{barcode}/purchaseHistory", get(products_purchase_history))
        .route(
            "/{barcode}/purchaseHistory/{purchase_id}",
            get(product_purchase_history_event),
        )
}

async fn create_product(
    State(state): State<AppState>,
    Extension(auth): Extension<AuthUser>,
    body: AppJson<AddProductRequest>,
) -> impl IntoResponse {
    if let Ok(_product) = db::product::find_by_barcode(&body.barcode, &state.database).await {
        tracing::warn!(
            "User with id {} failed to create new product, barcode {} was already taken as admin",
            auth.user_id,
            body.barcode,
        );
        return AppError::IdentifierTaken("Barcode already in use.".to_string()).into_response();
    }

    match db::category::find_category_by_id(body.category_id, &state.database).await {
        Ok(Some(_)) => (),
        Ok(None) => {
            tracing::error!(
                "User with id {} tried to create product of nonexistent category {} as admin",
                auth.user_id,
                body.category_id,
            );
            return AppError::InvalidReference("Referenced category does not exist.".to_string())
                .into_response();
        }
        Err(_e) => {
            tracing::error!(
                "User with id {} tried to create product of unknown category {} as admin",
                auth.user_id,
                body.category_id,
            );
            return AppError::IdentifierTaken("Referenced category not found.".to_string())
                .into_response();
        }
    }

    match db::product::insert_product(body.0, auth.user_id, &state.database).await {
        Ok(product) => {
            tracing::info!(
                "User with id {} created new product {:?} as admin",
                auth.user_id,
                &product
            );
            (StatusCode::CREATED, Json(product)).into_response()
        }
        Err(e) => e.into_response(),
    }
}

async fn update_product(
    State(state): State<AppState>,
    Extension(auth): Extension<AuthUser>,
    Path(barcode): Path<String>,
    body: AppJson<UpdateProductRequest>,
) -> impl IntoResponse {
    if let UpdateProductRequest {
        barcode: None,
        name: None,
        category_id: None,
        buy_price: None,
        sell_price: None,
        stock: None,
    } = body.0
    {
        return AppError::BadRequest.into_response();
    }

    if let Some(category_id) = body.category_id {
        match db::category::find_category_by_id(category_id, &state.database).await {
            Ok(Some(_)) => (),
            Ok(None) => {
                tracing::error!(
                    "User with id {} tried to create product of nonexistent category {} as admin",
                    auth.user_id,
                    category_id
                );
                return AppError::InvalidReference(
                    "Referenced category does not exist.".to_string(),
                )
                .into_response();
            }
            Err(_e) => {
                tracing::error!(
                    "User with id {} tried to create product of unknown category {} as admin",
                    auth.user_id,
                    category_id
                );
                return AppError::IdentifierTaken("Referenced category not found.".to_string())
                    .into_response();
            }
        }
    }

    match db::product::update_product(&barcode, body.0, auth.user_id, &state.database).await {
        Ok(product) => {
            tracing::info!(
                "User with id {} modified product data of product {} to {:?} as admin",
                auth.user_id,
                product.name,
                product
            );
            (StatusCode::OK, Json(product)).into_response()
        }
        Err(e) => e.into_response(),
    }
}

async fn delete_product(
    State(state): State<AppState>,
    Extension(auth): Extension<AuthUser>,
    Path(barcode): Path<String>,
) -> impl IntoResponse {
    match db::product::delete_product(&barcode, &state.database).await {
        Ok(product) => {
            tracing::info!(
                "User with id {} deleted product {:?} as admin",
                auth.user_id,
                product
            );
            (
                StatusCode::OK,
                Json(DeleteProductResponse {
                    deleted_product: product,
                }),
            )
                .into_response()
        }
        Err(_e) => {
            AppError::NotFound(format!("No product with barcode {} found", barcode)).into_response()
        }
    }
}

async fn product_buy_in(
    State(state): State<AppState>,
    Extension(auth): Extension<AuthUser>,
    Path(barcode): Path<String>,
    body: AppJson<BuyInRequest>,
) -> impl IntoResponse {
    if body.count < 0 || body.buy_price < 0 || body.sell_price < 0 {
        return AppError::BadRequest.into_response();
    }

    let stock = match db::product::buy_in(&barcode, body.count, auth.user_id, &state.database).await
    {
        Ok(stock) => stock,
        Err(e) => {
            return e.into_response();
        }
    };

    tracing::info!(
        "User whit id {} bought in {} items of product with barcode of {} as admin",
        auth.user_id,
        stock,
        barcode
    );

    match db::product::update_product(&barcode, body.0.into(), auth.user_id, &state.database).await
    {
        Ok(product) => {
            tracing::info!(
                "User with id {} modified product data of product {} to {:?} as admin",
                auth.user_id,
                product.name,
                product
            );
            Json(BuyInResponse {
                sell_price: product.sell_price,
                buy_price: product.buy_price,
                stock,
            })
            .into_response()
        }
        Err(e) => e.into_response(),
    }
}

async fn products_purchase_history(
    State(state): State<AppState>,
    Extension(auth): Extension<AuthUser>,
    Path(barcode): Path<String>,
) -> impl IntoResponse {
    let purchases =
        match db::history::find_purchase_history_by_barcode(&barcode, &state.database).await {
            Ok(purchases) => {
                tracing::info!(
                    "User with id {} fetched purchases for product with barcode {}",
                    auth.user_id,
                    barcode
                );
                purchases
            }
            Err(e) => {
                return e.into_response();
            }
        };

    if purchases.len() == 0 {
        return AppError::NotFound("No one has bought product".to_string()).into_response();
    }

    Json(PurchasesResponse { purchases }).into_response()
}

async fn product_purchase_history_event(
    State(state): State<AppState>,
    Extension(auth): Extension<AuthUser>,
    Path(barcode): Path<String>,
    Path(purchase_id): Path<i32>,
) -> impl IntoResponse {
    match db::history::find_purchase_by_barcode_and_id(&barcode, purchase_id, &state.database).await
    {
        Ok(purchase) => {
            tracing::info!(
                "User with id {} fetched purchase {} for product with barcode {}",
                auth.user_id,
                purchase_id,
                barcode,
            );
            Json(PurchaseResponse { purchase }).into_response()
        }
        Err(e) => e.into_response(),
    }
}
