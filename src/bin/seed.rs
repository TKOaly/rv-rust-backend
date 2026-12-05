use rv_rust_backend::db::seed;
use sea_orm::Database;
 
#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let url = std::env::var("DATABASE_URL").map_err(|_| "DATABASE_URL is not set")?;
    let db = Database::connect(&url).await?;
    seed::run(&db).await?;
    Ok(())
}