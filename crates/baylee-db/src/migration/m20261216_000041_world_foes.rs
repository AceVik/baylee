//! Preserve the opposing seat count independently of the travelling party.
//! Previous encounters always had equal teams, including practice duels.

use sea_orm_migration::prelude::*;

/// Independent team sizes survive gateway recovery.
#[derive(DeriveMigrationName)]
pub struct Migration;

#[async_trait::async_trait]
impl MigrationTrait for Migration {
    async fn up(&self, manager: &SchemaManager) -> Result<(), DbErr> {
        manager
            .get_connection()
            .execute_unprepared(
                "DO $migration$ BEGIN
                     EXECUTE format('ALTER TABLE %I.world_encounter
                                     ADD COLUMN foes smallint CHECK (foes BETWEEN 1 AND 4)',
                                    current_schema());
                     EXECUTE format('UPDATE %I.world_encounter SET foes=party', current_schema());
                     EXECUTE format('ALTER TABLE %I.world_encounter ALTER COLUMN foes SET NOT NULL',
                                    current_schema());
                 END $migration$",
            )
            .await?;
        Ok(())
    }

    // An older gateway would misclassify an unequal team's victory.
    // Refuse to discard the only durable record of its seat range.
    async fn down(&self, manager: &SchemaManager) -> Result<(), DbErr> {
        manager
            .get_connection()
            .execute_unprepared(
                "DO $migration$ DECLARE unequal boolean; BEGIN
                     EXECUTE format('LOCK TABLE %I.world_encounter IN ACCESS EXCLUSIVE MODE',
                                    current_schema());
                     EXECUTE format('SELECT EXISTS (SELECT 1 FROM %I.world_encounter
                                                    WHERE foes <> party)', current_schema())
                         INTO unequal;
                     IF unequal THEN
                         RAISE EXCEPTION 'cannot discard asymmetric Adventure team sizes';
                     END IF;
                     EXECUTE format('ALTER TABLE %I.world_encounter DROP COLUMN foes',
                                    current_schema());
                 END $migration$",
            )
            .await?;
        Ok(())
    }
}
