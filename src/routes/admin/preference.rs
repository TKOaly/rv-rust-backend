use axum::{
    Extension, Json, Router, body,
    extract::{Path, State},
    response::IntoResponse,
    routing::{get, patch},
};
use serde::{Deserialize, Serialize};

use crate::{
    db::{self, preference::Preference},
    error::{AppError, Result},
    extractors::AppJson,
    middleware::auth::AuthUser,
    state::AppState,
};

#[derive(Deserialize)]
struct ModifyPreferenceRequest {
    value: String,
}

#[derive(Serialize)]
struct PreferenceResponse {
    preference: Preference,
}

#[derive(Serialize)]
struct PreferencesResponse {
    preferences: Vec<Preference>,
}

pub fn routes() -> Router<AppState> {
    Router::new()
        .route("/", get(get_preferences))
        .route("/{key}", get(get_preference_by_key))
        .route("/{key}", patch(modify_preference))
}

async fn get_preferences(
    State(state): State<AppState>,
    Extension(auth): Extension<AuthUser>,
) -> impl IntoResponse {
    match db::preference::get_all_preferences(&state.database).await {
        Ok(preferences) => {
            tracing::info!(
                "User with id {} fetched all preferences as admin",
                auth.user_id
            );
            Ok(Json(PreferencesResponse { preferences }))
        }
        Err(e) => Err(e),
    }
}

async fn get_preference_by_key(
    State(state): State<AppState>,
    Extension(auth): Extension<AuthUser>,
    Path(key): Path<String>,
) -> Result<Json<PreferenceResponse>> {
    let preference = db::preference::find_preference_by_key(&key, &state.database)
        .await?
        .ok_or_else(|| AppError::NotFound("Preference does not exist".to_string()))?;

    tracing::info!(
        "User with id {} fetched preference by key {} as admin",
        auth.user_id,
        key
    );
    Ok(Json(PreferenceResponse { preference }))
}

async fn modify_preference(
    State(state): State<AppState>,
    Extension(auth): Extension<AuthUser>,
    Path(key): Path<String>,
    body: AppJson<ModifyPreferenceRequest>,
) -> Result<Json<PreferenceResponse>> {
    let old_preference = db::preference::find_preference_by_key(&key, &state.database)
        .await?
        .ok_or_else(|| AppError::NotFound("Preference does not exist".to_string()))?;

    let new_preference =
        db::preference::update_reference(&key, &body.value, &state.database).await?;

    tracing::info!(
        "User with id {} changed preference '{}' from value '{}' to '{}' as admin",
        auth.user_id,
        old_preference.key,
        old_preference.value,
        new_preference.value
    );

    Ok(Json(PreferenceResponse {
        preference: new_preference,
    }))
}
