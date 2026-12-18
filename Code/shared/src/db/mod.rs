//! Database types.

/// DB pool shared as axum state. Mock for now.
///
/// Each service gets its own Postgres database (see `docs/architecture.md`).
/// TODO: replace with sqlx, e.g. `pub type DbPool = sqlx::PgPool;`
#[derive(Clone)]
pub struct DbPool {}
