//! A positive decision at the opening of a table. No backfill.
use sea_orm_migration::prelude::*;

/// Public replay metadata and the first moment a game may qualify.
#[derive(DeriveMigrationName)]
pub struct Migration;

#[async_trait::async_trait]
impl MigrationTrait for Migration {
    async fn up(&self, manager: &SchemaManager) -> Result<(), DbErr> {
        manager
            .get_connection()
            .execute_unprepared(
                "CREATE TABLE IF NOT EXISTS player_replay_cutoff (
                 only_row boolean PRIMARY KEY DEFAULT true CHECK (only_row),
                 at timestamptz NOT NULL DEFAULT clock_timestamp()
             );
             INSERT INTO player_replay_cutoff DEFAULT VALUES ON CONFLICT DO NOTHING;
             CREATE INDEX IF NOT EXISTS player_replay_name ON account (display_name, id) WHERE NOT guest;
             CREATE TABLE IF NOT EXISTS player_replay (
                 game_id text PRIMARY KEY REFERENCES game_record(game_id) ON DELETE CASCADE,
                 game_type text NOT NULL,
                 modes text[] NOT NULL
             );
             REVOKE ALL ON player_replay, player_replay_cutoff FROM PUBLIC;",
            )
            .await?;
        Ok(())
    }

    async fn down(&self, manager: &SchemaManager) -> Result<(), DbErr> {
        manager
            .get_connection()
            .execute_unprepared(
                "DROP INDEX player_replay_name; DROP TABLE player_replay, player_replay_cutoff;",
            )
            .await?;
        Ok(())
    }
}
