//! Shared HTTP handlers.

/// Health check: returns a static text while the service is running.
pub async fn health() -> &'static str {
    "API is up and running."
}
