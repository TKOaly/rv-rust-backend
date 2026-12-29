use axum::{
    Extension, Json, Router,
    extract::State,
    http::StatusCode,
    response::IntoResponse,
    routing::{get, patch, post},
};
use serde::{Deserialize, Serialize};

use crate::{
    db::{
        self,
        user::{Deposit, UpdateUserData, User},
    },
    error::AppError,
    extractors::AppJson,
    middleware::auth::AuthUser,
    state::AppState,
};

#[derive(Deserialize)]
struct UserExistsRequest {
    username: String,
}

#[derive(Serialize)]
struct UserExistsResponse {
    exists: bool,
}

#[derive(Deserialize, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct UserResponse {
    pub user_id: i32,
    pub username: String,
    pub full_name: String,
    pub email: String,
    pub money_balance: i32,
    pub role: String,
    pub privacy_level: i32,
}

impl From<User> for UserResponse {
    fn from(user: User) -> Self {
        Self {
            user_id: user.id,
            username: user.username,
            full_name: user.full_name,
            email: user.email,
            money_balance: user.saldo,
            role: format!("{:?}", user.role),
            privacy_level: user.privacy_level.into(),
        }
    }
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct UserUpdateRequest {
    username: Option<String>,
    full_name: Option<String>,
    email: Option<String>,
}

impl From<UserUpdateRequest> for UpdateUserData {
    fn from(user: UserUpdateRequest) -> Self {
        Self {
            username: user.username,
            full_name: user.full_name,
            email: user.email,
            role: None,
            saldo: None,
            privacy_level: None,
            password: None,
            rfid: None,
        }
    }
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct PrivacyLevelChangeRequest {
    privacy_level: i32,
}

impl From<PrivacyLevelChangeRequest> for UpdateUserData {
    fn from(privacy_request: PrivacyLevelChangeRequest) -> Self {
        Self {
            username: None,
            full_name: None,
            email: None,
            role: None,
            saldo: None,
            privacy_level: Some(privacy_request.privacy_level.into()),
            password: None,
            rfid: None,
        }
    }
}

#[derive(Deserialize)]
struct RfidChangeRequest {
    rfid: String,
}

impl From<RfidChangeRequest> for UpdateUserData {
    fn from(rfid_request: RfidChangeRequest) -> Self {
        Self {
            username: None,
            full_name: None,
            email: None,
            role: None,
            saldo: None,
            privacy_level: None,
            password: None,
            rfid: Some(rfid_request.rfid),
        }
    }
}

#[derive(Deserialize)]
pub struct PasswordChangeRequest {
    password: String,
}

impl From<PasswordChangeRequest> for UpdateUserData {
    fn from(password_request: PasswordChangeRequest) -> Self {
        Self {
            username: None,
            full_name: None,
            email: None,
            role: None,
            saldo: None,
            privacy_level: None,
            password: Some(password_request.password),
            rfid: None,
        }
    }
}

#[derive(Deserialize)]
pub struct DepositRequest {
    amount: i32,
    #[serde(rename = "type")]
    deposit_type: String,
}

#[derive(Serialize)]
pub struct DepositResponse {
    #[serde(rename = "accountBalance")]
    balance: i32,
    deposit: Deposit,
}

pub fn public_routes() -> Router<AppState> {
    Router::new().route("/user_exists", post(user_exists))
}

pub fn protected_routes() -> Router<AppState> {
    Router::new()
        .route("/", get(get_user))
        .route("/", patch(update_user))
        .route("/deposit", post(deposit))
        .route("/changePrivacylevel", post(change_privacylevel))
        .route("/changeRfid", post(change_rfid))
        .route("/changePassword", post(change_password))
}

async fn user_exists(
    State(state): State<AppState>,
    body: AppJson<UserExistsRequest>,
) -> Json<UserExistsResponse> {
    match db::user::find_user_by_username(&body.username, &state.database).await {
        Ok(_) => Json(UserExistsResponse { exists: true }),
        Err(_) => Json(UserExistsResponse { exists: false }),
    }
}

async fn get_user(
    State(state): State<AppState>,
    Extension(auth): Extension<AuthUser>,
) -> impl IntoResponse {
    let user = match db::user::find_user_by_id(auth.user_id, &state.database).await {
        Ok(u) => u,
        Err(e) => return Err(e),
    };

    tracing::info!("User {} fetched user data", user.username);
    Ok(Json(UserResponse::from(user)))
}

async fn update_user(
    State(state): State<AppState>,
    Extension(auth): Extension<AuthUser>,
    body: AppJson<UserUpdateRequest>,
) -> impl IntoResponse {
    if let UserUpdateRequest {
        username: None,
        full_name: None,
        email: None,
    } = body.0
    {
        return AppError::BadRequest.into_response();
    }

    if let Some(username) = &body.username {
        if let Ok(user) = db::user::find_user_by_username(username, &state.database).await {
            tracing::warn!(
                "User {} tried to change username to {} but it was taken",
                user.username,
                username
            );
            return AppError::IdentifierTaken("Username already in use.".to_string())
                .into_response();
        };
    }

    if let Some(email) = &body.email {
        if let Ok(user) = db::user::find_user_by_email(email, &state.database).await {
            tracing::warn!(
                "User {} tried to change email from {} to {} but it was taken",
                user.username,
                user.email,
                email,
            );
            return AppError::IdentifierTaken("Email address already in use.".to_string())
                .into_response();
        }
    }

    let response =
        match db::user::update_user(auth.user_id, body.0.into(), &state.config, &state.database)
            .await
        {
            Ok(u) => {
                tracing::info!(
                    "User {:?} changed user data ({:?}, {:?}, {:?}). None values not updated.",
                    u.username,
                    u.username,
                    u.full_name,
                    u.email
                );

                (StatusCode::OK, Json(UserResponse::from(u))).into_response()
            }
            Err(e) => e.into_response(),
        };

    response
}

async fn deposit(
    State(state): State<AppState>,
    Extension(auth): Extension<AuthUser>,
    body: AppJson<DepositRequest>,
) -> impl IntoResponse {
    if body.amount < 0 {
        tracing::error!("User with id {} tried deposit negative money", auth.user_id);
        return Err(AppError::BadRequest);
    }

    let deposit = match db::user::deposit(
        auth.user_id,
        body.amount,
        &body.deposit_type,
        &state.database,
    )
    .await
    {
        Ok(d) => d,
        Err(e) => return Err(e),
    };

    tracing::info!(
        "User with id {} deposited {} cents",
        auth.user_id,
        deposit.amount
    );

    Ok(Json(DepositResponse {
        balance: deposit.balance_after,
        deposit,
    }))
}

async fn change_privacylevel(
    State(state): State<AppState>,
    Extension(auth): Extension<AuthUser>,
    body: AppJson<PrivacyLevelChangeRequest>,
) -> impl IntoResponse {
    if body.privacy_level < 0 || body.privacy_level > 2 {
        return AppError::BadRequest.into_response();
    }

    let user =
        match db::user::update_user(auth.user_id, body.0.into(), &state.config, &state.database)
            .await
        {
            Ok(u) => u,
            Err(e) => return e.into_response(),
        };

    tracing::info!(
        "User {} changed privacy level to {:?}",
        user.username,
        user.privacy_level
    );

    StatusCode::NO_CONTENT.into_response()
}

async fn change_rfid(
    State(state): State<AppState>,
    Extension(auth): Extension<AuthUser>,
    body: AppJson<RfidChangeRequest>,
) -> impl IntoResponse {
    match db::user::find_by_rfid(&body.rfid, &state.config, &state.database).await {
        Ok(Some(user)) if user.id != auth.user_id => {
            tracing::warn!(
                "User {} tried to change rfid but it was already taken",
                user.username
            );
            return AppError::IdentifierTaken("RFID already in use".to_string()).into_response();
        }
        Ok(_) => (),
        Err(e) => {
            return AppError::Internal(anyhow::anyhow!(e)).into_response();
        }
    }

    match db::user::update_user(auth.user_id, body.0.into(), &state.config, &state.database).await {
        Ok(user) => {
            tracing::info!("User {} changed rfid", user.username);
            StatusCode::NO_CONTENT.into_response()
        }
        Err(e) => e.into_response(),
    }
}

async fn change_password(
    State(state): State<AppState>,
    Extension(auth): Extension<AuthUser>,
    body: AppJson<PasswordChangeRequest>,
) -> impl IntoResponse {
    let user =
        match db::user::update_user(auth.user_id, body.0.into(), &state.config, &state.database)
            .await
        {
            Ok(u) => u,
            Err(e) => return e.into_response(),
        };

    tracing::info!("User {} changed password", user.username);
    StatusCode::NO_CONTENT.into_response()
}
