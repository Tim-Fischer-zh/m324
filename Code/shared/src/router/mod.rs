//! Shared router: CORS, health check and DB state for all services.

use axum::{
    Router,
    http::{HeaderValue, Method, header, request::Parts},
    routing::get,
};
use tower_http::cors::{AllowOrigin, CorsLayer};

use crate::{db::DbPool, handlers::health};

/// Returns true if the Origin header is `localhost`, `127.0.0.1` or `[::1]` on any port.
fn is_localhost_origin(origin: &HeaderValue) -> bool {
    let Ok(origin) = origin.to_str() else {
        return false;
    };

    let Some(rest) = origin
        .strip_prefix("http://")
        .or_else(|| origin.strip_prefix("https://"))
    else {
        return false;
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

/// Shared function for workspace members implementing an axum http server.
///
/// Adds `GET /health`, the service-specific `routes`, the CORS layer
/// (localhost origins only) and the DB pool as state. Handlers get the pool
/// with `State(pool): State<DbPool>`.
pub fn routes(pool: DbPool, routes: Router<DbPool>) -> Router {
    let cors_layer = CorsLayer::new()
        .allow_origin(
            // Predicate runs per request
            AllowOrigin::predicate(|origin: &HeaderValue, _req: &Parts| {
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

    Router::new()
        .route("/health", get(health))
        .merge(routes)
        .layer(cors_layer)
        .with_state(pool)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn hv(s: &str) -> HeaderValue {
        HeaderValue::from_str(s).unwrap()
    }

    #[test]
    fn accepts_localhost_variants() {
        for o in [
            "http://localhost",
            "http://localhost:5173",
            "https://127.0.0.1:8080",
            "http://[::1]",
            "http://[::1]:3000",
        ] {
            assert!(is_localhost_origin(&hv(o)), "{o}");
        }
    }

    #[test]
    fn rejects_other_origins() {
        for o in [
            "http://example.com",
            "http://localhost.evil.com",
            "http://localhost:",
            "http://localhost:abc",
            "http://localhost/path",
            "ftp://localhost",
            "localhost",
            "http://[::1",
            "http://[::2]:3000",
        ] {
            assert!(!is_localhost_origin(&hv(o)), "{o}");
        }
    }
}
