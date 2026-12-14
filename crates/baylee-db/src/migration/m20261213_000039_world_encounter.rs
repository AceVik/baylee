//! A realm may ask about an interrupted encounter long after its lobby entry
//! has gone away. The reservation predates the first record piece, so there
//! is deliberately no foreign key to the eventual game record.

use sea_orm_migration::prelude::*;

/// One private Adventure encounter can start at most one engine.
#[derive(DeriveMigrationName)]
pub struct Migration;

#[async_trait::async_trait]
impl MigrationTrait for Migration {
    async fn up(&self, manager: &SchemaManager) -> Result<(), DbErr> {
        manager
            .get_connection()
            .execute_unprepared(
                "CREATE TABLE world_encounter (
                    encounter uuid PRIMARY KEY CHECK (uuid_extract_version(encounter) IS NOT DISTINCT FROM 7),
                    game uuid UNIQUE NOT NULL DEFAULT uuidv7(),
                    party smallint NOT NULL CHECK (party BETWEEN 1 AND 4)
                )",
            )
            .await?;
        Ok(())
    }

    async fn down(&self, manager: &SchemaManager) -> Result<(), DbErr> {
        manager
            .get_connection()
            .execute_unprepared("DROP TABLE world_encounter")
            .await?;
        Ok(())
    }
}
