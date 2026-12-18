//! Integration tests for the shared CORS origin check.

#[cfg(test)]
mod tests {
    use axum::http::HeaderValue;
    use shared::router::is_localhost_origin;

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
