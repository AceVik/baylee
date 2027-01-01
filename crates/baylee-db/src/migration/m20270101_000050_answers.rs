//! Total response times are known only where measured.
use sea_orm_migration::prelude::*;

#[derive(DeriveMigrationName)]
pub struct Migration;
#[async_trait::async_trait]
impl MigrationTrait for Migration {
    async fn up(&self, manager: &SchemaManager) -> Result<(), DbErr> {
        manager.get_connection().execute_unprepared("ALTER TABLE game_record_seat ADD COLUMN IF NOT EXISTS timed bigint, ADD COLUMN IF NOT EXISTS answer_ns bigint").await?;
        Ok(())
    }
    async fn down(&self, manager: &SchemaManager) -> Result<(), DbErr> {
        manager
            .get_connection()
            .execute_unprepared(
                "ALTER TABLE game_record_seat DROP COLUMN timed, DROP COLUMN answer_ns",
            )
            .await?;
        Ok(())
    }
}
