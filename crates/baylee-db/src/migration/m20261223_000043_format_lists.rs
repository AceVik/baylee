//! Ban lists read from their own page (`docs/play/banlists-and-formats.md`
//! §"European Highlander"): the list in force, when it is read again, and
//! every change a source made. What the card feed changes is in the catalog's
//! `legality_changes`, which an ingest writes.

use sea_orm_migration::prelude::*;

/// The forty-third migration.
#[derive(DeriveMigrationName)]
pub struct Migration;

#[async_trait::async_trait]
impl MigrationTrait for Migration {
    async fn up(&self, manager: &SchemaManager) -> Result<(), DbErr> {
        let db = manager.get_connection();
        db.execute_unprepared(
            "CREATE TABLE format_list (
                format text PRIMARY KEY,
                list jsonb NOT NULL,
                since date NOT NULL,
                read_on date,
                next_read timestamptz NOT NULL,
                asked text,
                asked_on date,
                waiting jsonb,
                waiting_from date,
                refusal text,
                told text,
                CHECK ((waiting IS NULL) = (waiting_from IS NULL))
            )",
        )
        .await?;
        db.execute_unprepared(
            "CREATE TABLE format_change (
                id uuid PRIMARY KEY DEFAULT uuidv7(),
                format text NOT NULL,
                oracle_id uuid NOT NULL,
                was text NOT NULL,
                now text NOT NULL,
                since date,
                until date,
                seen date NOT NULL,
                read_by text,
                CHECK (was <> now OR now = 'trial')
            )",
        )
        .await?;
        db.execute_unprepared(
            "CREATE INDEX format_change_newest ON format_change (format, seen DESC, id DESC)",
        )
        .await?;
        Ok(())
    }

    /// The list falls back to the one the build was compiled with; the
    /// history is gone.
    async fn down(&self, manager: &SchemaManager) -> Result<(), DbErr> {
        manager
            .get_connection()
            .execute_unprepared("DROP TABLE IF EXISTS format_change, format_list")
            .await?;
        Ok(())
    }
}
