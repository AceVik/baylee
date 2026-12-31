//! What the larger administration keeps (`docs/protocol/orders.md` §"More
//! of the administration from the client").
//!
//! - `audit`: every order an administrator gave this gateway, from the game
//!   client or at its console: who, what, to what and with which value. Written before the order
//!   is carried out, and how it ended behind it: a line without an end is an
//!   order somebody interrupted, a restart of the gateway itself among them.
//!   Kept for a year (`baylee_db::manage::audit`); the account it is about
//!   leaves it when that account is deleted (`baylee_db::accounts`).
//! - `setting`: what an administrator set, by key: limits, switches and from
//!   which number on a notice is given. A key without a row is as the
//!   operator's environment or the program has it. Who set it is nobody once
//!   they deleted their data here.
//! - `machine_quarter`: a figure of the machine or the gateway for each quarter
//!   of an hour, kept 90 days, so that a chart has yesterday beside today. A
//!   figure is a name and a number, so another needs no migration.
//! - `fault_day`: what went wrong, by day and build: a request's route, status
//!   and code or a log line's fixed text, how often, and in which hours. No
//!   request and nobody's name.
//! - `log_line`: the gateway's own warnings and errors, kept 7 days.
//!
//! All are new tables: the release before reads its own as it did.

use sea_orm_migration::prelude::*;

/// The forty-eighth migration.
#[derive(DeriveMigrationName)]
pub struct Migration;

/// The statements `up` runs, in order.
const UP: &[&str] = &[
    "CREATE TABLE audit (
        id uuid PRIMARY KEY DEFAULT uuidv7(),
        at timestamptz NOT NULL DEFAULT now(),
        admin text NOT NULL CHECK (char_length(admin) BETWEEN 1 AND 100),
        door text NOT NULL CHECK (door IN ('client', 'console')),
        action text NOT NULL CHECK (char_length(action) BETWEEN 1 AND 40),
        object text NULL CHECK (char_length(object) BETWEEN 1 AND 140),
        value text NULL CHECK (char_length(value) BETWEEN 1 AND 140),
        done boolean NULL
    )",
    "CREATE INDEX audit_by_time ON audit (at)",
    "CREATE TABLE setting (
        key text PRIMARY KEY CHECK (char_length(key) BETWEEN 1 AND 80),
        value text NOT NULL CHECK (char_length(value) BETWEEN 1 AND 80),
        changed_at timestamptz NOT NULL DEFAULT now(),
        changed_by text NULL CHECK (char_length(changed_by) BETWEEN 1 AND 100)
    )",
    "CREATE TABLE machine_quarter (
        what text NOT NULL CHECK (char_length(what) BETWEEN 1 AND 80),
        at timestamptz NOT NULL,
        value double precision NOT NULL,
        PRIMARY KEY (what, at)
    )",
    "CREATE INDEX machine_quarter_by_time ON machine_quarter (at)",
    "CREATE TABLE fault_day (
        day date NOT NULL,
        what text NOT NULL CHECK (char_length(what) BETWEEN 1 AND 300),
        build text NOT NULL CHECK (char_length(build) BETWEEN 1 AND 80),
        times integer NOT NULL CHECK (times > 0),
        hours integer[] NOT NULL CHECK (cardinality(hours) = 24),
        first_at timestamptz NOT NULL,
        last_at timestamptz NOT NULL CHECK (last_at >= first_at),
        PRIMARY KEY (day, what, build)
    )",
    "CREATE TABLE log_line (
        id bigint GENERATED ALWAYS AS IDENTITY PRIMARY KEY,
        at timestamptz NOT NULL,
        level smallint NOT NULL CHECK (level BETWEEN 1 AND 5),
        part text NOT NULL CHECK (char_length(part) BETWEEN 1 AND 80),
        said text NOT NULL CHECK (char_length(said) BETWEEN 1 AND 2000)
    )",
    "CREATE INDEX log_line_by_time ON log_line (at)",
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

    /// Who ordered what, what was set and what was measured is gone. The
    /// tables are dropped from the schema being migrated and from nowhere else.
    async fn down(&self, manager: &SchemaManager) -> Result<(), DbErr> {
        manager
            .get_connection()
            .execute_unprepared(
                "DO $drop$ BEGIN EXECUTE format( \
                     'DROP TABLE %1$I.log_line, %1$I.fault_day, %1$I.machine_quarter, \
                          %1$I.setting, %1$I.audit', current_schema()); \
                 END $drop$",
            )
            .await?;
        Ok(())
    }
}
