#![forbid(unsafe_code)]

//! PostgreSQL persistence and authentication foundations translated from the
//! upstream Prisma/better-auth backend contracts.

pub mod auth;
pub mod cloud;
pub mod models;
pub mod schema;

use sqlx::PgPool;

pub use wwv_core::{format_js_timestamp, serde_millis};

pub use auth::*;
pub use cloud::*;
pub use models::*;
pub use schema::SCHEMA_SQL;

#[derive(Clone)]
pub struct Database {
    pool: PgPool,
}

impl Database {
    pub async fn connect(database_url: &str) -> Result<Self, sqlx::Error> {
        Ok(Self {
            pool: PgPool::connect(database_url).await?,
        })
    }

    pub fn pool(&self) -> &PgPool {
        &self.pool
    }

    /// Apply the idempotent schema translation. Splitting on semicolons is
    /// sufficient because the embedded DDL contains no procedural bodies.
    pub async fn migrate(&self) -> Result<(), sqlx::Error> {
        for statement in SCHEMA_SQL
            .split(';')
            .map(str::trim)
            .filter(|s| !s.is_empty())
        {
            sqlx::query(statement).execute(&self.pool).await?;
        }
        Ok(())
    }
}
