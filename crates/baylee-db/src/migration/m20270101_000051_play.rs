//! Count identical deck lists by day, without a player or game id.
use sea_orm_migration::prelude::*;

#[derive(DeriveMigrationName)]
pub struct Migration;
#[async_trait::async_trait]
impl MigrationTrait for Migration {
    async fn up(&self, manager: &SchemaManager) -> Result<(), DbErr> {
        manager.get_connection().execute_unprepared("ALTER TABLE game_tally ADD COLUMN IF NOT EXISTS game_type text;
        CREATE TABLE IF NOT EXISTS deck_day(day date NOT NULL, signature text NOT NULL, plays bigint NOT NULL, PRIMARY KEY(day,signature));
        REVOKE ALL ON deck_day FROM PUBLIC").await?;
        Ok(())
    }
    async fn down(&self, manager: &SchemaManager) -> Result<(), DbErr> {
        manager
            .get_connection()
            .execute_unprepared("DROP TABLE deck_day; ALTER TABLE game_tally DROP COLUMN game_type")
            .await?;
        Ok(())
    }
}
