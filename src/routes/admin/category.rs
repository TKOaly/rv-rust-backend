use axum::{
    Extension, Json, Router,
    extract::{Path, State},
    http::StatusCode,
    response::IntoResponse,
    routing::{delete, get, patch, post},
};
use serde::{Deserialize, Serialize};

use crate::{
    db::{
        self,
        category::{Category, DeletedCategory},
    },
    error::{AppError, Result},
    extractors::AppJson,
    middleware::auth::AuthUser,
    state::AppState,
};

#[derive(Serialize, Deserialize)]
struct CategoryResponse {
    category: Category,
}

#[derive(Serialize)]
struct CategoriesResponse {
    categories: Vec<Category>,
}

#[derive(Deserialize)]
struct CategoryUpdateRequest {
    description: String,
}

pub fn routes() -> Router<AppState> {
    Router::new()
        .route("/", get(get_categories))
        .route("/", post(create_category))
        .route("/{category_id}", get(get_category))
        .route("/{category_id}", patch(modify_category))
        .route("/{category_id}", delete(delete_category))
}

async fn get_categories(
    State(state): State<AppState>,
    Extension(auth): Extension<AuthUser>,
) -> impl IntoResponse {
    match db::category::get_all_categories(&state.database).await {
        Ok(categories) => {
            tracing::info!("User with id {} fetched categories as admin", auth.user_id);
            Ok(Json(CategoriesResponse { categories }))
        }
        Err(e) => Err(e),
    }
}

async fn create_category(
    State(state): State<AppState>,
    Extension(auth): Extension<AuthUser>,
    body: AppJson<Category>,
) -> impl IntoResponse {
    match db::category::insert_category(body.0, &state.database).await {
        Ok(category) => {
            tracing::info!(
                "User with id {} created new category {} with id {} as admin",
                auth.user_id,
                category.description,
                category.id
            );
            (StatusCode::CREATED, Json(CategoryResponse { category })).into_response()
        }
        Err(e) => e.into_response(),
    }
}

async fn get_category(
    State(state): State<AppState>,
    Extension(auth): Extension<AuthUser>,
    Path(category_id): Path<i32>,
) -> Result<Json<CategoryResponse>> {
    let category = db::category::find_category_by_id(category_id, &state.database)
        .await?
        .ok_or_else(|| AppError::NotFound("Category does not exist".to_string()))?;

    tracing::info!("User with id {} fetched category as admin", auth.user_id);
    Ok(Json(CategoryResponse { category }))
}

async fn modify_category(
    State(state): State<AppState>,
    Extension(auth): Extension<AuthUser>,
    Path(category_id): Path<i32>,
    body: AppJson<CategoryUpdateRequest>,
) -> Result<Json<CategoryResponse>> {
    let _ = db::category::find_category_by_id(category_id, &state.database)
        .await?
        .ok_or_else(|| {
            tracing::warn!(
                "User with id {} tried to modify data of unknown category {} as admin",
                auth.user_id,
                category_id
            );
            AppError::NotFound("Category does not exist".to_string())
        })?;

    let category =
        db::category::update_category(category_id, &body.description, &state.database).await?;

    tracing::info!(
        "User with id {} modified category data of category {} to {{description: {}}} as admin",
        auth.user_id,
        category.id,
        category.description
    );

    Ok(Json(CategoryResponse { category }))
}

async fn delete_category(
    State(state): State<AppState>,
    Extension(auth): Extension<AuthUser>,
    Path(category_id): Path<i32>,
) -> Result<Json<DeletedCategory>> {
    db::category::find_category_by_id(category_id, &state.database)
        .await?
        .ok_or_else(|| {
            tracing::warn!(
                "User with id {} tried to delete non-existing category {} as admin",
                auth.user_id,
                category_id
            );
            AppError::NotFound("Category does not exist".to_string())
        })?;

    let Some(default_category_preference) =
        db::preference::find_preference_by_key("defaultProductCategory", &state.database).await?
    else {
        return Err(AppError::Internal(anyhow::format_err!(
            "Setting defaultProductCategory is not set"
        )));
    };

    let default_category_id = default_category_preference.value.parse::<i32>()?;

    if category_id == default_category_id {
        tracing::info!(
            "User with id {} tried to delete the default category {} as admin",
            auth.user_id,
            category_id
        );

        return Err(AppError::ForbiddenReference(
            "Cannot delete the default category".to_string(),
        ));
    }

    let deleted_category =
        db::category::delete_category(category_id, default_category_id, &state.database).await?;

    Ok(Json(deleted_category))
}
