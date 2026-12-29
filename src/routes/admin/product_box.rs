use axum::{
    Extension, Json, Router,
    extract::{Path, Query, State},
    http::StatusCode,
    response::IntoResponse,
    routing::{delete, get, patch, post},
};
use serde::{Deserialize, Serialize};

use crate::{
    db::{self, product_box::ProductBox},
    error::AppError,
    extractors::AppJson,
    middleware::auth::AuthUser,
    routes::admin::product::UpdateProductRequest,
    state::AppState,
};

#[derive(Deserialize)]
struct BoxRequest {
    itembarcode: Option<String>,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct AddBoxRequest {
    box_barcode: String,
    items_per_box: i32,
    product_barcode: String,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct UpdateBoxRequest {
    items_per_box: Option<i32>,
    product_barcode: Option<String>,
}

#[derive(Deserialize)]
struct SearchBoxesRequest {
    query: String,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct BoxBuyInRequest {
    box_count: i32,
    product_sell_price: i32,
    product_buy_price: i32,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct BoxBuyInResponse {
    product_stock: i32,
    product_buy_price: i32,
    product_sell_price: i32,
}

#[derive(Serialize)]
struct BoxesResponse {
    boxes: Vec<ProductBox>,
}

#[derive(Serialize)]
struct BoxResponse {
    #[serde(rename = "box")]
    product_box: ProductBox,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct DeleteBoxResponse {
    deleted_box: ProductBox,
}

pub fn routes() -> Router<AppState> {
    Router::new()
        .route("/", get(get_boxes))
        .route("/", post(create_box))
        .route("/search", post(search_boxes))
        .route("/{box_barcode}", get(get_box_by_barcode))
        .route("/{box_barcode}", patch(update_box))
        .route("/{box_barcode}", delete(delete_box))
        .route("/{box_barcode}/buyIn", post(box_buy_in))
}

async fn get_boxes(
    State(state): State<AppState>,
    Extension(auth): Extension<AuthUser>,
    Query(params): Query<GetBoxesQuery>,
) -> impl IntoResponse {
    match db::product_box::get_boxes(params.itembarcode.as_deref(), &state.database).await {
        Ok(boxes) => {
            tracing::info!("User with id {} fetched boxes as admin", auth.user_id);
            Json(BoxesResponse { boxes }).into_response()
        }
        Err(e) => e.into_response(),
    }
}

async fn create_box(
    State(state): State<AppState>,
    Extension(auth): Extension<AuthUser>,
    body: AppJson<AddBoxRequest>,
) -> impl IntoResponse {
    if body.box_barcode.is_empty()
        || body.box_barcode.len() > 14
        || !body.box_barcode.chars().all(|c| c.is_ascii_digit())
        || body.items_per_box < 1
    {
        return AppError::BadRequest.into_response();
    }

    match db::product_box::find_by_box_barcode(&body.box_barcode, &state.database).await {
        Ok(None) => (),
        Ok(Some(_)) => {
            tracing::warn!(
                "User with id {} failed to create new box, box barcode {} was already taken",
                auth.user_id,
                body.box_barcode
            );
            return AppError::IdentifierTaken("Box barcode already in use.".to_string())
                .into_response();
        }
        Err(e) => return e.into_response(),
    }

    if db::product::find_by_barcode(&body.product_barcode, &state.database)
        .await
        .is_err()
    {
        tracing::warn!(
            "User with id {} tried to create box of unknown product {}",
            auth.user_id,
            body.product_barcode
        );
        return AppError::InvalidReference("Referenced product not found.".to_string())
            .into_response();
    }

    match db::product_box::insert_box(
        &body.box_barcode,
        &body.product_barcode,
        body.items_per_box,
        auth.user_id,
        &state.database,
    )
    .await
    {
        Ok(created) => {
            tracing::info!(
                "User with id {} created new box {:?} as admin",
                auth.user_id,
                created
            );
            (
                StatusCode::CREATED,
                Json(BoxResponse {
                    product_box: created,
                }),
            )
                .into_response()
        }
        Err(e) => e.into_response(),
    }
}

async fn search_boxes(
    State(state): State<AppState>,
    Extension(auth): Extension<AuthUser>,
    body: AppJson<SearchBoxesRequest>,
) -> impl IntoResponse {
    match db::product_box::search_boxes(&body.query, &state.database).await {
        Ok(boxes) => {
            tracing::info!(
                "User with id {} searched for boxes with query: {}",
                auth.user_id,
                body.query
            );
            Json(BoxesResponse { boxes }).into_response()
        }
        Err(e) => e.into_response(),
    }
}

async fn get_box_by_barcode(
    State(state): State<AppState>,
    Extension(auth): Extension<AuthUser>,
    Path(box_barcode): Path<String>,
) -> impl IntoResponse {
    match db::product_box::find_by_box_barcode(&box_barcode, &state.database).await {
        Ok(Some(found)) => {
            tracing::info!(
                "User with id {} fetched box {} as admin",
                auth.user_id,
                box_barcode
            );
            Json(BoxResponse { product_box: found }).into_response()
        }
        Ok(None) => {
            tracing::warn!(
                "User with id {} tried to fetch unknown box {} as admin",
                auth.user_id,
                box_barcode
            );
            AppError::NotFound("Box does not exist".to_string()).into_response()
        }
        Err(e) => e.into_response(),
    }
}

async fn update_box(
    State(state): State<AppState>,
    Extension(auth): Extension<AuthUser>,
    Path(box_barcode): Path<String>,
    body: AppJson<UpdateBoxRequest>,
) -> impl IntoResponse {
    if (body.items_per_box.is_none() && body.product_barcode.is_none())
        || body.items_per_box.is_some_and(|items| items < 1)
    {
        return AppError::BadRequest.into_response();
    }

    match db::product_box::find_by_box_barcode(&box_barcode, &state.database).await {
        Ok(Some(_)) => (),
        Ok(None) => {
            tracing::warn!(
                "User with id {} tried to modify data of unknown box {}",
                auth.user_id,
                box_barcode
            );
            return AppError::NotFound("Box does not exist.".to_string()).into_response();
        }
        Err(e) => return e.into_response(),
    }

    if let Some(product_barcode) = &body.product_barcode {
        if db::product::find_by_barcode(product_barcode, &state.database)
            .await
            .is_err()
        {
            tracing::warn!(
                "User with id {} tried to modify product of box {} to unknown product {}",
                auth.user_id,
                box_barcode,
                product_barcode
            );
            return AppError::InvalidReference("Referenced product not found.".to_string())
                .into_response();
        }
    }

    match db::product_box::update_box(
        &box_barcode,
        body.0.product_barcode,
        body.0.items_per_box,
        auth.user_id,
        &state.database,
    )
    .await
    {
        Ok(updated) => {
            tracing::info!(
                "User with id {} modified box data of box {} to {:?}",
                auth.user_id,
                box_barcode,
                updated
            );
            Json(BoxResponse {
                product_box: updated,
            })
            .into_response()
        }
        Err(e) => e.into_response(),
    }
}

async fn delete_box(
    State(state): State<AppState>,
    Extension(auth): Extension<AuthUser>,
    Path(box_barcode): Path<String>,
) -> impl IntoResponse {
    match db::product_box::delete_box(&box_barcode, &state.database).await {
        Ok(Some(deleted_box)) => {
            tracing::info!(
                "User with id {} deleted a box ({}) of product ({}, {})",
                auth.user_id,
                box_barcode,
                deleted_box.product.name,
                deleted_box.product.barcode
            );
            Json(DeleteBoxResponse { deleted_box }).into_response()
        }
        Ok(None) => {
            tracing::info!(
                "User with id {} tried to delete a non-existent box with barcode {}",
                auth.user_id,
                box_barcode
            );
            AppError::NotFound(format!("No box with barcode '{}' found", box_barcode))
                .into_response()
        }
        Err(e) => e.into_response(),
    }
}

async fn box_buy_in(
    State(state): State<AppState>,
    Extension(auth): Extension<AuthUser>,
    Path(box_barcode): Path<String>,
    body: AppJson<BoxBuyInRequest>,
) -> impl IntoResponse {
    if body.box_count < 0 || body.product_buy_price < 0 || body.product_sell_price < 0 {
        return AppError::BadRequest.into_response();
    }

    let found = match db::product_box::find_by_box_barcode(&box_barcode, &state.database).await {
        Ok(Some(found)) => found,
        Ok(None) => {
            return AppError::NotFound(format!("No box with barcode '{}' found", box_barcode))
                .into_response();
        }
        Err(e) => return e.into_response(),
    };

    let stock =
        match db::product_box::buy_in(&box_barcode, body.box_count, auth.user_id, &state.database)
            .await
        {
            Ok(stock) => stock,
            Err(e) => return e.into_response(),
        };

    tracing::info!(
        "User with id {} bought in {} boxes ({}) - total of {} items of product {} ({})",
        auth.user_id,
        body.box_count,
        box_barcode,
        found.items_per_box * body.box_count,
        found.product.name,
        found.product.barcode
    );

    let sell_price = Some(body.product_sell_price).filter(|p| *p != found.product.sell_price);
    let buy_price = Some(body.product_buy_price).filter(|p| *p != found.product.buy_price);

    if sell_price.is_some() || buy_price.is_some() {
        let update = UpdateProductRequest {
            barcode: None,
            name: None,
            category_id: None,
            buy_price,
            sell_price,
            stock: None,
        };

        if let Err(e) = db::product::update_product(
            &found.product.barcode,
            update,
            auth.user_id,
            &state.database,
        )
        .await
        {
            return e.into_response();
        }

        let mut changes = Vec::new();

        if let Some(sell_price) = sell_price {
            changes.push(format!(
                "sellPrice from {} to {}",
                found.product.sell_price, sell_price
            ));
        }

        if let Some(buy_price) = buy_price {
            changes.push(format!(
                "buyPrice from {} to {}",
                found.product.buy_price, buy_price
            ));
        }

        tracing::info!(
            "User with id {} changed {} on product {} ({})",
            auth.user_id,
            changes.join(" and "),
            found.product.name,
            found.product.barcode
        );
    }

    Json(BoxBuyInResponse {
        product_stock: stock,
        product_buy_price: body.product_buy_price,
        product_sell_price: body.product_sell_price,
    })
    .into_response()
}
