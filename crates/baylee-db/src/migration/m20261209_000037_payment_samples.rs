//! Payment samples (`docs/protocol.md` §"Payment samples"): one row a
//! payment a player confirmed at the table, as the client described it, for
//! making the client's auto-tap better.
//!
//! The row names no account, game, seat or time: `format` is the shape of
//! `body` (`baylee_protocol::payments::FORMAT`), and `body` is the sample as
//! the gateway checked it. `id` only orders the rows. `docs/privacy.md`
//! names it.

use sea_orm_migration::prelude::*;

/// The thirty-seventh migration.
#[derive(DeriveMigrationName)]
pub struct Migration;

#[async_trait::async_trait]
impl MigrationTrait for Migration {
    async fn up(&self, manager: &SchemaManager) -> Result<(), DbErr> {
        manager
            .get_connection()
            .execute_unprepared(
                "CREATE TABLE payment_sample (
                    id bigserial PRIMARY KEY,
                    format smallint NOT NULL CHECK (format > 0),
                    body jsonb NOT NULL
                )",
            )
            .await?;
        Ok(())
    }

    async fn down(&self, manager: &SchemaManager) -> Result<(), DbErr> {
        // What it held is lost: samples are collected afresh, never derived.
        manager
            .get_connection()
            .execute_unprepared("DROP TABLE payment_sample")
            .await?;
        Ok(())
    }
}
