use rv_rust_backend::app;

#[tokio::main]
async fn main() {
    let (app, listener) = app::create_app().await;
    app::serve(app, listener).await;
}
