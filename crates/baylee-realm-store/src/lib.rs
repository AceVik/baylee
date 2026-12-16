//! Durable state for the Adventure coordinator. Only a trusted coordinator
//! supplies authenticated owner pseudonyms, game results and character updates.
//! Neither zone workers nor players have a database connection.
//!
//! A party is frozen by one transaction before launching the table. The next
//! write to any of its characters must be the one transaction which resolves
//! that exact encounter. An immutable receipt prevents a second payout even
//! after the characters have moved on to later revisions.
#![forbid(unsafe_code)]

mod character;
mod encounter;
mod enemy;
mod exchange;
mod friends;
mod guild;
mod market;
mod record;
mod schema;

#[cfg(test)]
mod tests;

pub use enemy::EnemyClaim;

use sea_orm::{
    ConnectionTrait, DatabaseConnection, DatabaseTransaction, DbBackend, IsolationLevel,
    QueryResult, Statement, TransactionTrait, Value,
};
use uuid::Uuid;

/// Open reservations fit in one recovery read. Admission enforces the same
/// bound under a database lock so recovery never silently skips a party.
pub const MAX_PENDING: usize = 1024;

/// These errors can be logged without leaking database credentials,
/// character contents or player identifiers.
#[derive(Clone, Copy, Debug, PartialEq, Eq, thiserror::Error)]
pub enum Error {
    /// Invalid owner, identity, party size or character state.
    #[error("invalid realm store request")]
    Invalid,
    /// Another revision, reservation or settlement owns this write.
    #[error("realm revision or encounter conflict")]
    Conflict,
    /// All available slots for this request are in use.
    #[error("realm capacity limit reached")]
    Capacity,
    /// Stored data fails validation. Do not silently substitute a new character.
    #[error("invalid stored realm state")]
    Corrupt,
    /// Unknown or altered migration history, or incompatible database version.
    #[error("incompatible realm database schema")]
    Schema,
    /// A database operation failed, including ambiguous commit failures.
    #[error("realm database unavailable")]
    Unavailable,
}

impl From<sea_orm::DbErr> for Error {
    fn from(_: sea_orm::DbErr) -> Self {
        Self::Unavailable
    }
}

/// Coordinator's shared bounded pool. No credential or player state in Debug.
#[derive(Clone)]
pub struct Store {
    db: DatabaseConnection,
    schema: String,
}

impl Store {
    fn sql(&self, sql: &str) -> String {
        // Only a constant or a fresh UUID-based test schema can reach here.
        sql.replace("@realm", &format!("\"{}\"", self.schema))
    }

    fn statement(&self, sql: &str, values: Vec<Value>) -> Statement {
        Statement::from_sql_and_values(DbBackend::Postgres, self.sql(sql), values)
    }

    async fn transaction(&self) -> Result<DatabaseTransaction, Error> {
        // Statements after an advisory lock must see the previous owner's commit.
        Ok(self
            .db
            .begin_with_config(Some(IsolationLevel::ReadCommitted), None)
            .await?)
    }

    async fn lock(&self, tx: &DatabaseTransaction, purpose: &str) -> Result<(), Error> {
        tx.execute_raw(self.statement(
            "SELECT pg_catalog.pg_advisory_xact_lock(pg_catalog.hashtextextended($1, 0))",
            vec![format!("baylee/realm/{purpose}/{}", self.schema).into()],
        ))
        .await?;
        Ok(())
    }
}

fn column<T: sea_orm::TryGetable>(row: &QueryResult, name: &str) -> Result<T, Error> {
    row.try_get("", name).map_err(|_| Error::Corrupt)
}

/// Validate the canonical gateway pseudonym before a lookup. It is an index,
/// never evidence of authority to act on a player's behalf.
#[must_use]
pub fn valid_owner(owner: &str) -> bool {
    owner.len() == 64
        && owner
            .bytes()
            .all(|b| b.is_ascii_digit() || (b'a'..=b'f').contains(&b))
}

fn valid_uuid(id: Uuid) -> bool {
    id.get_version_num() == 7 && id.get_variant() == uuid::Variant::RFC4122
}
