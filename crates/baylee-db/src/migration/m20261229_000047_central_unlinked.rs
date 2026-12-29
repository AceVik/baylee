//! When the gateway's link to Baylee Central was last removed on the console:
//! the operator's token file (`BAYLEE_CENTRAL_TOKEN_FILE`) still lies there,
//! and would link the gateway again at its next start.
use sea_orm_migration::prelude::*;

/// The forty-seventh migration.
#[derive(DeriveMigrationName)]
pub struct Migration;

#[async_trait::async_trait]
impl MigrationTrait for Migration {
    async fn up(&self, manager: &SchemaManager) -> Result<(), DbErr> {
        manager
            .get_connection()
            .execute_unprepared(
                "CREATE TABLE central_unlinked (
                     id smallint PRIMARY KEY DEFAULT 1 CHECK (id = 1),
                     at timestamptz NOT NULL DEFAULT clock_timestamp()
                 );
                 REVOKE ALL ON central_unlinked FROM PUBLIC;",
            )
            .await?;
        Ok(())
    }

    async fn down(&self, manager: &SchemaManager) -> Result<(), DbErr> {
        manager
            .get_connection()
            .execute_unprepared("DROP TABLE central_unlinked;")
            .await?;
        Ok(())
    }
}
