use axum::{
    Router, http::{HeaderValue, Method, header, request::Parts},
};
use tower_http::cors::{AllowOrigin, CorsLayer};

/// Returns true if the Origin header is localhost / 127.0.0.1 / [::1] on any port
/// !TODO: Unit Tests
fn is_localhost_origin(origin: &HeaderValue) -> bool {
    let Ok(origin) = origin.to_str() else {
        return false;
    };

    let rest = match origin
        .strip_prefix("http://")
        .or_else(|| origin.strip_prefix("https://"))
    {
        Some(r) => r,
        None => return false,
    };

    // Split host and optional port. IPv6 hosts are bracketed
    let host = if rest.starts_with('[') {
        match rest.find(']') {
            Some(end) => &rest[..=end],
            None => return false,
        }
    } else {
        rest.split(':').next().unwrap_or("")
    };

    // If port is present, make sure it's numeric
    let after_host = &rest[host.len()..];
    if let Some(port) = after_host.strip_prefix(':') {
        if port.is_empty() || !port.chars().all(|c| c.is_ascii_digit()) {
            return false;
        }
    } else if !after_host.is_empty() {
        return false;
    }

    matches!(host, "localhost" | "127.0.0.1" | "[::1]")
}

/// Mock DB pool
/// !TODO: Implementation with sqlx
struct SqlitePool {}

/// Shared function for workspace members implementing an axum http server.
///
/// Accepts routes and a DB pool.
pub fn routes(pool: SqlitePool, routes: Router) -> Router {
    let cors_layer = CorsLayer::new()
        .allow_origin(
            // Predicate runs per request
            AllowOrigin::predicate(
                |origin: &HeaderValue, _req: &Parts| {
                is_localhost_origin(origin)
            }),
        )
        .allow_methods([
            Method::GET,
            Method::POST,
            Method::PUT,
            Method::PATCH,
            Method::DELETE,
            Method::OPTIONS,
        ])
        .allow_headers([header::CONTENT_TYPE, header::AUTHORIZATION])
        // Allow cookies / Auth header from browser
        .allow_credentials(true);

    Router::new().merge(routes).layer(cors_layer)
}
