//! What the administration from the game client reads and writes
//! (`docs/protocol/orders.md` §"More of the administration from the
//! client").
//!
//! - `game_record`: what kind of game it was (`kind`) and its `format`, said
//!   when it starts. Games from before this say neither. The ranked matches,
//!   challenges and Adventure encounters among them are known from the ledgers
//!   that made them, as far as those still hold them; nothing is guessed about
//!   the rest.
//! - `tower_game`: a finished fight of a Tower run, whose record the Tower's
//!   authority keeps and not this database: when it was played, by whom and how
//!   it ended.
//! - `account.last_here`: the UTC day an account was last here, and no moment.
//!   Begins with its latest game or, without one, the day it was made.
//! - `account_ban`: every ban with its end, beside the one in force that the
//!   account's own row holds. It goes with the account.
//! - `announcement`: what the administration told everybody here.
//! - `administration_fill`: what is still to be filled in or indexed.
//!
//! This holds both big tables, `game_record` and `account`, for the moment a
//! column takes and no longer: a gateway starts behind it. So it reads and
//! writes none of their rows. What it leaves open the running gateway fills in
//! by small steps (`baylee_db::manage::fill`), and until then it is unknown:
//! `NULL`. The two checks of `game_record` stay `NOT VALID`: they hold for
//! every row written from now on, and the rows before say nothing. A new
//! database has nothing to fill in and gets its index here.

use sea_orm_migration::prelude::*;

/// The forty-fourth migration.
#[derive(DeriveMigrationName)]
pub struct Migration;

/// The statements `up` runs, in order.
const UP: &[&str] = &[
    "ALTER TABLE game_record ADD COLUMN kind text NULL, ADD COLUMN format text NULL",
    "ALTER TABLE game_record \
         ADD CONSTRAINT game_record_kind CHECK (kind IN \
             ('room', 'ranked', 'draft', 'adventure', 'challenge', 'lab')) NOT VALID, \
         ADD CONSTRAINT game_record_format \
             CHECK (char_length(format) BETWEEN 1 AND 40) NOT VALID",
    "CREATE TABLE administration_fill (
        what text PRIMARY KEY CHECK (what IN ('indexes', 'bans', 'games', 'accounts')),
        after text NOT NULL DEFAULT ''
    )",
    "INSERT INTO administration_fill (what) \
         SELECT unnest(ARRAY['indexes', 'games']) WHERE EXISTS (SELECT FROM game_record) \
         UNION ALL SELECT unnest(ARRAY['bans', 'accounts']) WHERE EXISTS (SELECT FROM account)",
    "DO $index$ BEGIN \
         IF NOT EXISTS (SELECT FROM administration_fill WHERE what = 'indexes') THEN \
             CREATE INDEX game_record_newest ON game_record (started_at DESC, game_id DESC); \
         END IF; \
     END $index$",
    "CREATE TABLE tower_game (
        game_id text PRIMARY KEY,
        account_id uuid NULL REFERENCES account(id) ON DELETE SET NULL,
        started_at timestamptz NOT NULL,
        ended_at timestamptz NOT NULL DEFAULT now(),
        build text NULL,
        winners smallint[] NOT NULL,
        turn integer NULL,
        end_reason text NOT NULL
    )",
    "CREATE INDEX tower_game_newest ON tower_game (started_at DESC, game_id DESC)",
    "CREATE INDEX tower_game_by_account ON tower_game (account_id)",
    "ALTER TABLE account ADD COLUMN last_here date NULL",
    "CREATE TABLE account_ban (
        id uuid PRIMARY KEY DEFAULT uuidv7(),
        account_id uuid NOT NULL REFERENCES account(id) ON DELETE CASCADE,
        reason text NOT NULL,
        banned_at timestamptz NOT NULL,
        until timestamptz NULL,
        banned_by text NOT NULL,
        lifted_at timestamptz NULL,
        lifted_by text NULL,
        UNIQUE (account_id, banned_at)
    )",
    "CREATE TABLE announcement (
        id uuid PRIMARY KEY DEFAULT uuidv7(),
        weight text NOT NULL CHECK (weight IN ('note', 'warning', 'maintenance')),
        said text NOT NULL CHECK (char_length(said) BETWEEN 1 AND 300),
        starts_at timestamptz NULL,
        until timestamptz NOT NULL,
        created_at timestamptz NOT NULL,
        created_by text NOT NULL,
        ended_at timestamptz NULL,
        ended_by text NULL,
        CHECK ((starts_at IS NOT NULL) = (weight = 'maintenance')),
        CHECK (until > created_at AND (starts_at IS NULL OR starts_at <= until))
    )",
];

/// What `down` runs, in order. A table is dropped from the schema being
/// migrated and from nowhere else.
const DOWN: &[&str] = &[
    "DO $drop$ BEGIN EXECUTE format( \
         'DROP TABLE %1$I.announcement, %1$I.account_ban, %1$I.tower_game, \
              %1$I.administration_fill', current_schema()); \
     END $drop$",
    "ALTER TABLE account DROP COLUMN IF EXISTS last_here",
    "DROP INDEX IF EXISTS game_record_newest",
    "ALTER TABLE game_record DROP COLUMN IF EXISTS format",
    "ALTER TABLE game_record DROP COLUMN IF EXISTS kind",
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

    /// What was told, who was banned before and how Tower fights ended is
    /// gone.
    async fn down(&self, manager: &SchemaManager) -> Result<(), DbErr> {
        let db = manager.get_connection();
        for statement in DOWN {
            db.execute_unprepared(statement).await?;
        }
        Ok(())
    }
}
