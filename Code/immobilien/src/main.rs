use axum::{Router, routing::get};

use crate::handlers::health;

pub mod handlers;
pub mod router;

/// Mock DB pool
/// !TODO: Implementation with sqlx
struct SqlitePool {}

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let app = router::routes(SqlitePool {}, Router::new().route("/health", get(health)));

    let listener = tokio::net::TcpListener::bind("0.0.0.0:3000").await?;
    axum::serve(listener, app).await?;
    Ok(())
}
