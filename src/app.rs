use crate::config::AppConfig;
use crate::db::user::Role;
use crate::middleware::auth::{
    jwt_middleware, require_active_account, require_role, require_rv_terminal_logged_in,
    require_rv_terminal_secret,
};
use crate::routes::{admin, auth, category, email, history, product, register, statistics, user};
use crate::state::AppState;

use axum::{Router, middleware};
use tokio::net::TcpListener;

pub async fn build_router(state: AppState) -> Router {
    let rv_terminal_admin = Router::new()
        .nest("/api/v1/admin/products", admin::product::routes())
        .nest("/api/v1/admin/categories", admin::category::routes())
        .nest("/api/v1/admin/boxes", admin::product_box::routes())
        .nest("/api/v1/admin/preferences", admin::preference::routes())
        .nest("/api/v1/admin/users", admin::users::routes(&state.config))
        .nest("/api/v1/admin/utils", admin::utils::routes())
        .nest(
            "/api/v1/admin/depositHistory",
            admin::history::deposit::routes(),
        )
        .nest(
            "/api/v1/admin/purchaseHistory",
            admin::history::purchase::routes(),
        )
        .route_layer(middleware::from_fn_with_state(
            state.clone(),
            |state, req, next| require_role(state, Role::Admin, req, next),
        ))
        .layer(middleware::from_fn_with_state(
            state.clone(),
            require_rv_terminal_logged_in,
        ))
        .layer(middleware::from_fn_with_state(
            state.clone(),
            jwt_middleware,
        ));

    let rv_terminal_protected = Router::new()
        .nest("/api/v1/user", user::protected_routes())
        .nest("/api/v1/user/depositHistory", history::deposit::routes())
        .nest("/api/v1/user/purchaseHistory", history::purchase::routes())
        .nest("/api/v1/products", product::protected_routes())
        .nest("/api/v1/categories", category::routes())
        .nest("/api/v1/email", email::routes())
        .route_layer(middleware::from_fn_with_state(
            state.clone(),
            require_active_account,
        ))
        .layer(middleware::from_fn_with_state(
            state.clone(),
            require_rv_terminal_logged_in,
        ))
        .route_layer(middleware::from_fn_with_state(
            state.clone(),
            jwt_middleware,
        ));

    let rv_terminal_public = Router::new()
        .nest("/api/v1/statistics", statistics::routes())
        .nest("/api/v1/register", register::routes())
        .nest("/api/v1/products", product::public_routes())
        .layer(middleware::from_fn_with_state(
            state.clone(),
            require_rv_terminal_secret,
        ));

    let public = Router::new()
        .nest("/api/v2/authenticate", auth::v2::routes())
        .nest("/api/v1/authenticate", auth::v1::routes())
        .nest("/api/v1/user", user::public_routes());

    Router::new()
        .merge(rv_terminal_admin)
        .merge(rv_terminal_protected)
        .merge(rv_terminal_public)
        .merge(public)
        .with_state(state)
}

pub async fn create_app() -> (Router, TcpListener) {
    dotenv::dotenv().ok();

    let config = AppConfig::from_env();
    let state = AppState::new(&config).await;

    let router = build_router(state).await;

    let adders = format!("{}:{}", config.host, config.port);

    let listener = TcpListener::bind(adders)
        .await
        .map_err(|e| {
            eprintln!("unable to parse local address: {e}");
        })
        .unwrap();

    (router, listener)
}

pub async fn serve(app: Router, listener: TcpListener) {
    axum::serve(listener, app).await.unwrap();
}
