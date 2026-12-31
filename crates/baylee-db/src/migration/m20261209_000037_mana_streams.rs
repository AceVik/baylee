//! The mana streams of recorded games (#574, `docs/protocol/records.md`
//! §"Mana payments for training"): per game and seat, how its player
//! paid for things, as the game client wrote it.
//!
//! `mana_stream` is one row a seat: the head the gateway wrote (the client,
//! the games played before, the seat's kind, the terms it was kept under)
//! and, in a column of its own, the player's pseudonymous key, so that an
//! account's deletion can empty it (`mana::forget_player`). `mana_line`
//! holds the stream's lines by their index, each as the gateway wrote it
//! back from what it read. No column names an account; both go with their
//! game's record.

use sea_orm_migration::prelude::*;

/// The thirty-seventh migration.
#[derive(DeriveMigrationName)]
pub struct Migration;

#[async_trait::async_trait]
impl MigrationTrait for Migration {
    async fn up(&self, manager: &SchemaManager) -> Result<(), DbErr> {
        let db = manager.get_connection();
        db.execute_unprepared(
            "CREATE TABLE mana_stream (
                game_id text NOT NULL
                    REFERENCES game_record(game_id) ON DELETE CASCADE,
                seat smallint NOT NULL CHECK (seat >= 0 AND seat < 16),
                player_key text CHECK (player_key ~ '^[0-9a-f]{64}$'),
                head jsonb NOT NULL,
                lines integer NOT NULL DEFAULT 0 CHECK (lines >= 0),
                started_at timestamptz NOT NULL DEFAULT now(),
                PRIMARY KEY (game_id, seat)
            )",
        )
        .await?;
        db.execute_unprepared(
            "CREATE INDEX mana_stream_player ON mana_stream (player_key) \
             WHERE player_key IS NOT NULL",
        )
        .await?;
        db.execute_unprepared(
            "CREATE TABLE mana_line (
                game_id text NOT NULL,
                seat smallint NOT NULL,
                idx integer NOT NULL CHECK (idx >= 0),
                line jsonb NOT NULL,
                PRIMARY KEY (game_id, seat, idx),
                FOREIGN KEY (game_id, seat)
                    REFERENCES mana_stream(game_id, seat) ON DELETE CASCADE
            )",
        )
        .await?;
        Ok(())
    }

    async fn down(&self, manager: &SchemaManager) -> Result<(), DbErr> {
        // What they held is lost: the streams are training data, not the
        // game, which stays in its record.
        let db = manager.get_connection();
        db.execute_unprepared("DROP TABLE mana_line").await?;
        db.execute_unprepared("DROP TABLE mana_stream").await?;
        Ok(())
    }
}
