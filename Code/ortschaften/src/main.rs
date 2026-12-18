//! Microservice 1: Ortschaften (US 1, US 2).
//!
//! Listens on `0.0.0.0:$PORT` (default 3001). `GET /health` and CORS come from `shared`.

use axum::Router;
use shared::{db::DbPool, router};

/// Port used when the `PORT` environment variable is not set.
const DEFAULT_PORT: &str = "3001";

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    // TODO: service-specific routes under /ortschaften
    let app = router::routes(DbPool {}, Router::new());

    let port = std::env::var("PORT").unwrap_or_else(|_| DEFAULT_PORT.to_owned());
    let listener = tokio::net::TcpListener::bind(format!("0.0.0.0:{port}")).await?;
    axum::serve(listener, app).await?;
    Ok(())
}
