//! The table a mirrored ranked match began at, as this host gave it to its
//! engine: a newer release that starts the match's engine again must give it
//! the same bytes, and could make others of the same decks.
use sea_orm_migration::prelude::*;

/// The forty-sixth migration.
#[derive(DeriveMigrationName)]
pub struct Migration;

#[async_trait::async_trait]
impl MigrationTrait for Migration {
    async fn up(&self, manager: &SchemaManager) -> Result<(), DbErr> {
        manager
            .get_connection()
            .execute_unprepared("ALTER TABLE ranked_run ADD COLUMN opening bytea")
            .await?;
        Ok(())
    }

    async fn down(&self, manager: &SchemaManager) -> Result<(), DbErr> {
        manager
            .get_connection()
            .execute_unprepared("ALTER TABLE ranked_run DROP COLUMN opening")
            .await?;
        Ok(())
    }
}
