use rv_rust_backend::app;
use tracing_subscriber::{EnvFilter, fmt};

#[tokio::main]
async fn main() {
    let filter = EnvFilter::try_from_default_env().unwrap_or_else(|_| EnvFilter::new("info"));
    tracing_subscriber::fmt()
        .with_env_filter(filter)
        .json()
        .with_span_events(fmt::format::FmtSpan::FULL)
        .init();

    let (app, listener) = app::create_app().await;
    app::serve(app, listener).await;
}
