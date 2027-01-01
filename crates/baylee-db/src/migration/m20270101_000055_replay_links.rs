//! A replay link lives no longer than its author or public game.
use sea_orm_migration::prelude::*;

#[derive(DeriveMigrationName)]
pub struct Migration;

#[async_trait::async_trait]
impl MigrationTrait for Migration {
    async fn up(&self, manager: &SchemaManager) -> Result<(), DbErr> {
        manager
            .get_connection()
            .execute_unprepared(
                "CREATE TABLE IF NOT EXISTS replay_link (
                id uuid PRIMARY KEY,
                owner_id uuid NOT NULL REFERENCES account(id) ON DELETE CASCADE,
                game_id text NOT NULL REFERENCES player_replay(game_id) ON DELETE CASCADE,
                digest bytea NOT NULL UNIQUE CHECK (octet_length(digest)=32)
            );
            CREATE INDEX IF NOT EXISTS replay_link_owner ON replay_link(owner_id,id);
            CREATE INDEX IF NOT EXISTS replay_link_game ON replay_link(game_id);
            REVOKE ALL ON replay_link FROM PUBLIC;",
            )
            .await?;
        Ok(())
    }

    async fn down(&self, manager: &SchemaManager) -> Result<(), DbErr> {
        manager
            .get_connection()
            .execute_unprepared("DROP TABLE replay_link")
            .await?;
        Ok(())
    }
}
