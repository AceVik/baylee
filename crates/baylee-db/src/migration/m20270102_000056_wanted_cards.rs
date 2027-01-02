//! Which cards an account's decks at Baylee Central wait for. Those decks are
//! sealed there, so the account's own client says it, and only the cards.
use sea_orm_migration::prelude::*;

#[derive(DeriveMigrationName)]
pub struct Migration;

#[async_trait::async_trait]
impl MigrationTrait for Migration {
    async fn up(&self, manager: &SchemaManager) -> Result<(), DbErr> {
        manager
            .get_connection()
            .execute_unprepared(
                "CREATE TABLE IF NOT EXISTS wanted_cards (
                account_id uuid PRIMARY KEY REFERENCES account(id) ON DELETE CASCADE,
                cards integer[] NOT NULL CHECK (cardinality(cards) BETWEEN 1 AND 200),
                renewed_on date NOT NULL
            );
            CREATE INDEX IF NOT EXISTS wanted_cards_renewed ON wanted_cards(renewed_on);
            REVOKE ALL ON wanted_cards FROM PUBLIC;",
            )
            .await?;
        Ok(())
    }

    async fn down(&self, manager: &SchemaManager) -> Result<(), DbErr> {
        manager
            .get_connection()
            .execute_unprepared("DROP TABLE wanted_cards")
            .await?;
        Ok(())
    }
}
