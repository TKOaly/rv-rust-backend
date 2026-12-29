use crate::config::AppConfig;
use crate::email::create_smtp_connection;
use lettre::{AsyncSmtpTransport, Tokio1Executor};
use sea_orm::{ConnectOptions, Database, DatabaseConnection};
use std::sync::Arc;

#[derive(Clone)]
pub struct AppState {
    pub config: Arc<AppConfig>,
    pub database: DatabaseConnection,
    pub mailer: Option<AsyncSmtpTransport<Tokio1Executor>>,
}

impl AppState {
    pub async fn new(config: &AppConfig) -> Self {
        let mut opt = ConnectOptions::new(&config.database_url);
        opt.sqlx_logging(false);
        let database = Database::connect(opt).await.unwrap();
        let mailer = create_smtp_connection(&config).await;
        Self {
            config: Arc::new(config.clone()),
            database,
            mailer,
        }
    }
}
