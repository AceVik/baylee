//! Order snapshots contain only bounded state words and numbers.
use sea_orm_migration::prelude::*;

#[derive(DeriveMigrationName)]
pub struct Migration;
#[async_trait::async_trait]
impl MigrationTrait for Migration {
    async fn up(&self, manager: &SchemaManager) -> Result<(), DbErr> {
        manager.get_connection().execute_unprepared("ALTER TABLE audit ADD COLUMN IF NOT EXISTS was varchar(140), ADD COLUMN IF NOT EXISTS became varchar(140)").await?;
        Ok(())
    }
    async fn down(&self, manager: &SchemaManager) -> Result<(), DbErr> {
        manager
            .get_connection()
            .execute_unprepared("ALTER TABLE audit DROP COLUMN was, DROP COLUMN became")
            .await?;
        Ok(())
    }
}
