//! The database and its backup.

use super::super::super::moments::seconds;
use super::super::super::orders::Intent;
use super::super::super::own::Own;
use super::super::super::{Answered, Question};
use super::super::services::refused;
use super::super::{
    Act, Block, Cell, Column, Control, Cx, Fact, Page, Phrase, Row, State, Table, Tile, Tone,
    halves,
};
use super::{aged, charts};
use crate::manage::database::{Backup, Database, Does};
use crate::manage::say;
use crate::manage::server::Hands;

/// So large a share of rows that are gone is looked at.
const MANY_DEAD: f64 = 0.2;
/// And only in a table of so many rows.
const FEW_ROWS: u64 = 10_000;
/// A transaction that is left open this long holds up the cleaning.
const LONG_STATEMENT: u64 = 60;

/// The gateway asks its database for its figures once a minute at most: older
/// ones are the last before it stopped answering.
const OLD: i64 = 2 * 60;

/// The page.
pub(super) fn database(cx: &Cx<'_>, controls: &mut Vec<Control>) -> Page {
    let Answered::Database(database) = cx.at_gateway(Question::Database)? else {
        return Err(State::Loading);
    };
    controls.push(cx.choice_of_hours());
    let mut page = Vec::new();
    let old = aged(cx, &database.at, database.told_at.as_deref(), OLD);
    page.extend(old.map(|old| Block::Note(old, Tone::Warn)));
    page.push(Block::Tiles(tiles(cx, database)));
    let mut makes = None;
    let times = match cx.at_gateway(Question::Server { hours: cx.hours() }) {
        Ok(Answered::Server(server)) => {
            let hands = server.hands.as_ref();
            makes = hands;
            page.extend(refused(cx, hands, true));
            controls.extend(hands.map(|hands| start(cx, database, hands)));
            let (usual, slowest) = charts::database(cx, server);
            halves(usual, slowest)
        }
        Ok(_) => Block::State(State::Loading),
        Err(state) => Block::State(state),
    };
    page.push(backup(cx, database.backup.as_ref(), makes));
    page.push(times);
    page.push(Block::Table(largest(cx, database)));
    page.push(Block::Table(statements(cx, database)));
    Ok(page)
}

/// The button that has a backup made now.
fn start(cx: &Cx<'_>, database: &Database, hands: &Hands) -> Control {
    let took = database.backup.as_ref().and_then(|backup| backup.secs);
    let act = Act::Ask(Intent::Own(Own::Backup { took }));
    let not = if hands.backup_since.is_some() {
        Some(Phrase::ManageBackupRuns)
    } else {
        (!hands.backup).then_some(Phrase::ManageNoBackupsHere)
    };
    Control::press(cx.text(Phrase::ManageBackupStart), act).unless(not.map(|why| cx.text(why)))
}

#[expect(clippy::cast_precision_loss, reason = "shares of counts")]
fn tiles(cx: &Cx<'_>, database: &Database) -> Vec<Tile> {
    let lang = cx.lang;
    let share = |of: u64, all: u64| (all > 0).then_some(of as f64 / all as f64);
    let taken = share(database.connections, database.connections_most);
    let pool = database.pool;
    let busy = pool.busy.zip(pool.open);
    let long = database
        .oldest_secs
        .is_some_and(|secs| secs >= LONG_STATEMENT);
    vec![
        Tile::new(
            cx.text(Phrase::ManageDatabaseSize),
            say::bytes(lang, database.size),
        )
        .noted(format!("PostgreSQL {}", database.version)),
        Tile::new(
            cx.text(Phrase::ManageDatabase),
            say::or_unknown(lang, pool.answer_ms, say::millis),
        )
        .meant(if pool.answer_ms.is_none() {
            Tone::Bad
        } else {
            Tone::Plain
        })
        .noted(
            Phrase::ManagePoolWait.fill(lang, &[&say::or_unknown(lang, pool.wait_ms, say::millis)]),
        ),
        Tile::new(
            cx.text(Phrase::ManageConnections),
            Phrase::ManageOfTotal.fill(
                lang,
                &[
                    &cx.count(database.connections),
                    &cx.count(database.connections_most),
                ],
            ),
        )
        .metered(taken)
        .meant(super::super::now::full(taken))
        .noted(match busy {
            Some((busy, open)) => {
                Phrase::ManagePool.fill(lang, &[&open.to_string(), &busy.to_string()])
            }
            None => cx.text(Phrase::ManageUnknown),
        }),
        Tile::new(
            cx.text(Phrase::ManageStatementsNow),
            cx.count(database.active),
        )
        .meant(if long || database.idle_in_transaction > 0 {
            Tone::Warn
        } else {
            Tone::Plain
        })
        .noted(if database.idle_in_transaction > 0 {
            Phrase::ManageLeftOpen.fill(lang, &[&cx.count(database.idle_in_transaction)])
        } else {
            Phrase::ManageOldest.fill(
                lang,
                &[&say::or_unknown(lang, database.oldest_secs, say::duration)],
            )
        }),
    ]
}

/// The last backup, and the one that is being made. A gateway that is told of
/// none says so and how one is set up: that is no good sign.
fn backup(cx: &Cx<'_>, backup: Option<&Backup>, hands: Option<&Hands>) -> Block {
    let lang = cx.lang;
    let unit = hands.and_then(|hands| hands.backup_unit);
    let runs = hands
        .and_then(|hands| seconds(hands.backup_since.as_ref()?))
        .map(|at| {
            let since = Phrase::ManageSinceMoment.fill(lang, &[&cx.clock.moment(lang, at)]);
            Fact::new(cx.text(Phrase::ManageBackupRuns), since)
        });
    let Some(backup) = backup else {
        return match (runs, unit) {
            (Some(runs), _) => Block::Facts(vec![runs]),
            (None, Some(true)) => Block::Note(cx.text(Phrase::ManageBackupNever), Tone::Warn),
            (None, Some(false)) => Block::Note(cx.text(Phrase::ManageBackupNoUnit), Tone::Warn),
            (None, None) if hands.is_some_and(|hands| hands.backup_awaited) => {
                Block::Note(cx.text(Phrase::ManageBackupAwaited), Tone::Quiet)
            }
            (None, None) => Block::Note(cx.text(Phrase::ManageBackupUntold), Tone::Warn),
        };
    };
    let ago = |text: &str| -> String {
        seconds(text).map_or_else(
            || text.to_owned(),
            |at| {
                let ago = say::duration(lang, cx.clock.since(at));
                format!(
                    "{} · {}",
                    cx.clock.moment(lang, at),
                    Phrase::ManageAgo.fill(lang, &[&ago])
                )
            },
        )
    };
    let late = backup
        .good()
        .and_then(seconds)
        .is_none_or(|at| cx.clock.since(at) > Backup::LATE);
    let mut facts: Vec<Fact> = runs.into_iter().collect();
    facts.push(
        Fact::new(cx.text(Phrase::ManageLastBackup), ago(&backup.at)).meant(if late {
            Tone::Warn
        } else {
            Tone::Plain
        }),
    );
    facts.push(if backup.ok {
        Fact::new(
            cx.text(Phrase::ManageBackupEnd),
            cx.text(Phrase::ManageBackupGood),
        )
        .meant(Tone::Good)
    } else {
        Fact::new(
            cx.text(Phrase::ManageBackupEnd),
            cx.text(Phrase::ManageBackupFailed),
        )
        .meant(Tone::Bad)
    });
    if !backup.ok {
        facts.push(Fact::new(
            cx.text(Phrase::ManageBackupLastGood),
            backup
                .good()
                .map_or_else(|| cx.text(Phrase::ManageUnknown), ago),
        ));
    }
    facts.extend(
        backup
            .bytes
            .map(|bytes| Fact::new(cx.text(Phrase::ManageSize), say::bytes(lang, bytes))),
    );
    facts.extend(
        backup
            .secs
            .map(|secs| Fact::new(cx.text(Phrase::ManageBackupTook), say::duration(lang, secs))),
    );
    facts.push(match &backup.tested_at {
        Some(at) => Fact::new(cx.text(Phrase::ManageBackupTested), ago(at)),
        None => Fact::new(
            cx.text(Phrase::ManageBackupTested),
            cx.text(Phrase::ManageUnknown),
        )
        .meant(Tone::Quiet),
    });
    Block::Facts(facts)
}

#[expect(clippy::cast_precision_loss, reason = "shares of bytes and rows")]
fn largest(cx: &Cx<'_>, database: &Database) -> Table {
    let lang = cx.lang;
    let when = |at: Option<&String>| {
        at.and_then(|at| seconds(at)).map_or_else(
            || Cell::unknown(lang),
            |at| Cell::ordered(cx.clock.moment(lang, at), at as f64),
        )
    };
    let rows = database
        .tables
        .iter()
        .map(|table| {
            let dead = table.dead as f64 / (table.rows + table.dead).max(1) as f64;
            let many = dead > MANY_DEAD && table.rows > FEW_ROWS;
            Row::new(
                table.table.clone(),
                vec![
                    Cell::text(table.table.clone()),
                    Cell::number(say::bytes(lang, table.bytes), table.bytes as f64)
                        .barred(table.bytes as f64 / database.size.max(1) as f64),
                    Cell::count(lang, table.rows),
                    Cell::count(lang, table.dead).meant(if many {
                        Tone::Warn
                    } else {
                        Tone::Plain
                    }),
                    when(table.cleared_at.as_ref()),
                    when(table.analysed_at.as_ref()),
                ],
            )
        })
        .collect();
    let since = database.counted_since.as_deref().and_then(|at| {
        let day = super::super::super::moments::day_number(at)?;
        Some(Phrase::ManageCountedSince.fill(lang, &[&cx.clock.day(lang, day)]))
    });
    let in_all = Phrase::ManageStoredInAll.fill(lang, &[&cx.count(database.tables_in_all)]);
    Table {
        id: "stored",
        title: Some(cx.text(Phrase::ManageLargest)),
        note: Some(
            [Some(in_all), since]
                .into_iter()
                .flatten()
                .collect::<Vec<_>>()
                .join(" · "),
        ),
        columns: vec![
            Column::text(cx.text(Phrase::ManageStored), 10.0),
            Column::number(cx.text(Phrase::ManageSize), 7.0),
            Column::number(cx.text(Phrase::ManageStoredRows), 6.0),
            Column::number(cx.text(Phrase::ManageDeadRows), 6.0).spare(1),
            Column::number(cx.text(Phrase::ManageCleared), 9.0).spare(2),
            Column::number(cx.text(Phrase::ManageAnalysed), 9.0).spare(3),
        ],
        rows,
        per_page: 10,
        ..Table::default()
    }
}

fn statements(cx: &Cx<'_>, database: &Database) -> Table {
    let lang = cx.lang;
    let time = |ms: f64| Cell::number(say::millis(lang, ms), ms);
    let rows = database
        .statements
        .iter()
        .map(|of| {
            let does = match of.does {
                Does::Read => Phrase::ManageDoesRead,
                Does::Add => Phrase::ManageDoesAdd,
                Does::Change => Phrase::ManageDoesChange,
                Does::Delete => Phrase::ManageDoesDelete,
            }
            .text(lang);
            let tables = of.tables.join(", ");
            let altogether = of.total_ms / 1000.0;
            Row::new(
                format!("{does} {tables}"),
                vec![
                    Cell::text(does),
                    if tables.is_empty() {
                        Cell::unknown(lang)
                    } else {
                        Cell::text(tables)
                    },
                    Cell::count(lang, of.times),
                    time(of.median_ms),
                    time(of.p95_ms),
                    time(of.slowest_ms),
                    Cell::number(say::duration(lang, altogether as u64), altogether),
                    Cell::count(lang, of.failed).meant(if of.failed > 0 {
                        Tone::Warn
                    } else {
                        Tone::Plain
                    }),
                ],
            )
        })
        .collect();
    Table {
        id: "statements",
        title: Some(cx.text(Phrase::ManageStatements)),
        note: Some(
            Phrase::ManageStatementsHow
                .fill(lang, &[&cx.clock.said(lang, &database.statements_since)]),
        ),
        about: 1,
        columns: vec![
            Column::text(cx.text(Phrase::ManageDoes), 6.0).growing(0.4),
            Column::text(cx.text(Phrase::ManageStoredMany), 13.0).growing(2.0),
            Column::number(cx.text(Phrase::ManageTimes), 6.0).spare(2),
            Column::number(cx.text(Phrase::ManageMiddle), 6.0),
            Column::number(cx.text(Phrase::ManageSlowTwentieth), 6.5).spare(1),
            Column::number(cx.text(Phrase::ManageSlowest), 6.5),
            Column::number(cx.text(Phrase::ManageAltogether), 7.0).spare(3),
            Column::number(cx.text(Phrase::ManageStatementsFailed), 6.0).spare(4),
        ],
        rows,
        per_page: 12,
        empty: Some(cx.text(Phrase::ManageNothingYet)),
        ..Table::default()
    }
}
