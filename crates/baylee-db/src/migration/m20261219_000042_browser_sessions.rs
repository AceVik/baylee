//! The browser client's sign-ins
//! (`docs/history/2026-12-30-proposals/browser-sign-in.md`): what lets a
//! page that was reloaded, or whose gateway restarted, get a bearer again.
//! Digests of the cookie's two halves and never the cookie, so a copy of the
//! table signs nobody in.

use sea_orm_migration::prelude::*;

/// The forty-second migration.
#[derive(DeriveMigrationName)]
pub struct Migration;

#[async_trait::async_trait]
impl MigrationTrait for Migration {
    async fn up(&self, manager: &SchemaManager) -> Result<(), DbErr> {
        let db = manager.get_connection();
        db.execute_unprepared(
            "CREATE TABLE browser_session (
                id bytea PRIMARY KEY CHECK (octet_length(id) = 32),
                secret bytea NOT NULL CHECK (octet_length(secret) = 32),
                previous bytea CHECK (octet_length(previous) = 32),
                turns bigint NOT NULL DEFAULT 0,
                turned_at timestamptz NOT NULL DEFAULT clock_timestamp(),
                account_id uuid NOT NULL UNIQUE
                    REFERENCES account (id) ON DELETE CASCADE,
                sid text NOT NULL CHECK (sid <> '' AND octet_length(sid) <= 128),
                ends_at timestamptz NOT NULL
            )",
        )
        .await?;
        db.execute_unprepared("CREATE INDEX browser_session_ends ON browser_session (ends_at)")
            .await?;
        Ok(())
    }

    /// Signs every browser out; each signs in again at baylee.app.
    async fn down(&self, manager: &SchemaManager) -> Result<(), DbErr> {
        manager
            .get_connection()
            .execute_unprepared("DROP TABLE IF EXISTS browser_session")
            .await?;
        Ok(())
    }
}
