//! Adventure settlement reads winners, human life and eliminations together.
//! Previous verdicts and ordinary games leave the new evidence absent.

use sea_orm_migration::prelude::*;

/// Bounded, seat-ordered evidence on the authenticated game record.
#[derive(DeriveMigrationName)]
pub struct Migration;

#[async_trait::async_trait]
impl MigrationTrait for Migration {
    async fn up(&self, manager: &SchemaManager) -> Result<(), DbErr> {
        manager
            .get_connection()
            .execute_unprepared(
                "ALTER TABLE game_record
                 ADD COLUMN world_life integer[],
                 ADD COLUMN world_eliminated boolean[],
                 ADD CONSTRAINT world_result_evidence CHECK (
                     (world_life IS NULL AND world_eliminated IS NULL) OR
                     (world_life IS NOT NULL AND world_eliminated IS NOT NULL AND
                      cardinality(world_life) BETWEEN 1 AND 4 AND
                      cardinality(world_life)=cardinality(world_eliminated) AND
                      array_ndims(world_life)=1 AND array_ndims(world_eliminated)=1 AND
                      array_position(world_life, NULL) IS NULL AND
                      array_position(world_eliminated, NULL) IS NULL))",
            )
            .await?;
        Ok(())
    }

    async fn down(&self, manager: &SchemaManager) -> Result<(), DbErr> {
        manager
            .get_connection()
            .execute_unprepared(
                "ALTER TABLE game_record DROP COLUMN world_life, DROP COLUMN world_eliminated",
            )
            .await?;
        Ok(())
    }
}
