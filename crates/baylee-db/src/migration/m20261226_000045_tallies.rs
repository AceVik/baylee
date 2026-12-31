//! What the administration's sums are added up from
//! (`docs/protocol/orders.md` §"More of the administration from the
//! client").
//!
//! - `game_tally`, `game_tally_seat`: what one finished game's record adds up
//!   to, read out of it once in the background: who began, and for each chair
//!   what sat there, how big its deck was and how its connection held. No deck
//!   and no account is in them.
//! - `card_day`: for each UTC day and each card the decks people played it in
//!   and what became of them. It says nothing of whose they were, nor which
//!   cards were in one deck together.
//! - `game_reported`: the games somebody reported a fault about.
//! - `answer_hour`: how many answers of the games took how long, by the hour.
//! - `people_day`: how many accounts were here again after more than 14 days.
//! - `counted_since`: since when each of these is counted. Who came back is not
//!   until it is filled in when each account was here last (migration 44).
//!
//! The index over the games not added up is built as migration 44's is: behind
//! the running gateway (`baylee_db::manage::fill`), or here in a new database.

use sea_orm_migration::prelude::*;

/// The forty-fifth migration.
#[derive(DeriveMigrationName)]
pub struct Migration;

/// The statements `up` runs, in order.
const UP: &[&str] = &[
    "ALTER TABLE game_record ADD COLUMN tallied boolean NOT NULL DEFAULT false",
    "DO $index$ BEGIN \
         IF NOT EXISTS (SELECT FROM game_record) THEN \
             CREATE INDEX game_record_untallied ON game_record (started_at) WHERE NOT tallied; \
         ELSE \
             INSERT INTO administration_fill (what) VALUES ('indexes') ON CONFLICT DO NOTHING; \
         END IF; \
     END $index$",
    "CREATE TABLE game_tally (
        game_id text PRIMARY KEY REFERENCES game_record(game_id) ON DELETE CASCADE,
        began smallint NULL
    )",
    "CREATE TABLE game_tally_seat (
        game_id text NOT NULL REFERENCES game_tally(game_id) ON DELETE CASCADE,
        seat smallint NOT NULL,
        who text NOT NULL CHECK (who IN ('person', 'house', 'model')),
        name text NULL CHECK (char_length(name) BETWEEN 1 AND 80),
        cards integer NOT NULL CHECK (cards >= 0),
        answers integer NOT NULL CHECK (answers >= 0),
        stood_in integer NOT NULL CHECK (stood_in >= 0),
        clocks integer NOT NULL CHECK (clocks >= 0),
        lost integer NOT NULL CHECK (lost >= 0),
        back integer NOT NULL CHECK (back >= 0),
        sat_down integer NOT NULL CHECK (sat_down >= 0),
        away boolean NOT NULL,
        PRIMARY KEY (game_id, seat)
    )",
    "CREATE TABLE card_day (
        day date NOT NULL,
        card integer NOT NULL CHECK (card >= 0),
        decks integer NOT NULL CHECK (decks >= 0),
        decided integer NOT NULL CHECK (decided >= 0),
        won integer NOT NULL CHECK (won >= 0),
        cast_times integer NOT NULL CHECK (cast_times >= 0),
        used integer NOT NULL CHECK (used >= 0),
        cut_off integer NOT NULL CHECK (cut_off >= 0),
        reported integer NOT NULL CHECK (reported >= 0),
        PRIMARY KEY (day, card)
    )",
    "CREATE INDEX card_day_by_card ON card_day (card)",
    "CREATE TABLE game_reported (
        game_id text PRIMARY KEY REFERENCES game_record(game_id) ON DELETE CASCADE,
        reported_at timestamptz NOT NULL DEFAULT now(),
        tallied boolean NOT NULL DEFAULT false
    )",
    "CREATE TABLE answer_hour (
        hour timestamptz NOT NULL,
        step smallint NOT NULL CHECK (step >= 0),
        answers bigint NOT NULL CHECK (answers > 0),
        PRIMARY KEY (hour, step)
    )",
    "CREATE TABLE people_day (
        day date PRIMARY KEY,
        back integer NOT NULL CHECK (back > 0)
    )",
    "CREATE TABLE counted_since (
        what text PRIMARY KEY CHECK (what IN ('acts', 'answers', 'back', 'reports')),
        since timestamptz NOT NULL DEFAULT now()
    )",
    "INSERT INTO counted_since (what) VALUES ('answers'), ('reports')",
    "INSERT INTO counted_since (what) \
         SELECT 'back' WHERE NOT EXISTS (SELECT FROM administration_fill WHERE what = 'accounts')",
];

/// What `down` runs, in order. A table is dropped from the schema being
/// migrated and from nowhere else.
const DOWN: &[&str] = &[
    "DO $drop$ BEGIN EXECUTE format( \
         'DROP TABLE %1$I.counted_since, %1$I.people_day, %1$I.answer_hour, \
              %1$I.game_reported, %1$I.card_day, %1$I.game_tally_seat, %1$I.game_tally', \
         current_schema()); \
     END $drop$",
    "ALTER TABLE game_record DROP COLUMN IF EXISTS tallied",
];

#[async_trait::async_trait]
impl MigrationTrait for Migration {
    async fn up(&self, manager: &SchemaManager) -> Result<(), DbErr> {
        let db = manager.get_connection();
        for statement in UP {
            db.execute_unprepared(statement).await?;
        }
        Ok(())
    }

    /// The counts are gone; those from the records can be read again.
    async fn down(&self, manager: &SchemaManager) -> Result<(), DbErr> {
        let db = manager.get_connection();
        for statement in DOWN {
            db.execute_unprepared(statement).await?;
        }
        Ok(())
    }
}
