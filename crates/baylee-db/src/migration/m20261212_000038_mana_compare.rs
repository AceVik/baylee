//! The Mana-AI's comparison batches of recorded games (`mana_compare_v1`,
//! `baylee_protocol::mana_compare`): per game and seat, how often the
//! client's net and the heuristic planner parted, and a few situations they
//! parted in.
//!
//! One row a batch, as the gateway read it. The player's pseudonymous key
//! is the one the mana stream keeps, in a column of its own so that an
//! account's deletion can empty it; no column names an account. Rows go
//! with their game's record.

use sea_orm_migration::prelude::*;

/// The thirty-eighth migration.
#[derive(DeriveMigrationName)]
pub struct Migration;

#[async_trait::async_trait]
impl MigrationTrait for Migration {
    async fn up(&self, manager: &SchemaManager) -> Result<(), DbErr> {
        let db = manager.get_connection();
        db.execute_unprepared(
            "CREATE TABLE mana_compare (
                id bigserial PRIMARY KEY,
                game_id text NOT NULL
                    REFERENCES game_record(game_id) ON DELETE CASCADE,
                seat smallint NOT NULL CHECK (seat >= 0 AND seat < 16),
                received_at timestamptz NOT NULL DEFAULT now(),
                player_key text CHECK (player_key ~ '^[0-9a-f]{64}$'),
                terms text,
                client jsonb NOT NULL,
                model text NOT NULL,
                mode text NOT NULL CHECK (mode IN ('net', 'heuristic')),
                format smallint,
                seats smallint NOT NULL CHECK (seats > 0 AND seats <= 16),
                counts jsonb NOT NULL,
                n_samples integer NOT NULL CHECK (n_samples >= 0),
                samples jsonb NOT NULL
            )",
        )
        .await?;
        db.execute_unprepared("CREATE INDEX mana_compare_seat ON mana_compare (game_id, seat)")
            .await?;
        db.execute_unprepared(
            "CREATE INDEX mana_compare_player ON mana_compare (player_key) \
             WHERE player_key IS NOT NULL",
        )
        .await?;
        Ok(())
    }

    async fn down(&self, manager: &SchemaManager) -> Result<(), DbErr> {
        // What it held is lost: it is training data, not the game.
        manager
            .get_connection()
            .execute_unprepared("DROP TABLE mana_compare")
            .await?;
        Ok(())
    }
}
