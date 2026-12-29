//! The ladder's seasons, the calendar of the tasks, and for how long there are some.

use super::super::Answered;
use super::super::wanted::AtCentral;
use super::central::task_kind;
use super::{Block, Cell, Column, Cx, Page, Phrase, Row, State, Table, Tile, Tone, halves};
use crate::manage::central::calendar::{Calendar, Entry, LadderSeason, Standing, Stock};
use crate::manage::central::{Answer, written};

const DAY: i64 = 86_400;
/// From how many days ahead on nobody needs to look at it.
const ENOUGH: u32 = 7;

/// For how long there is a Daily or a Weekly.
fn stock(cx: &Cx<'_>, stock: &Stock) -> Tile {
    let days = usize::try_from(stock.days).unwrap_or(usize::MAX);
    let value = Phrase::ManagePeriod.fill_count(cx.lang, days, &[&stock.days.to_string()]);
    let (note, tone) = match stock.until {
        Some(until) => (
            Phrase::ManageReadyUntil.fill(cx.lang, &[&last_day(cx, until).text]),
            if stock.days < ENOUGH {
                Tone::Warn
            } else {
                Tone::Plain
            },
        ),
        None => (cx.text(Phrase::ManageNoneReady), Tone::Bad),
    };
    Tile::new(task_kind(cx, &stock.kind), value)
        .noted(note)
        .meant(tone)
}

/// The last day of what ends as the one after it begins.
fn last_day(cx: &Cx<'_>, end: i64) -> Cell {
    day(cx, end - 1)
}

/// The day of a moment. Seasons and tasks turn with the UTC day.
fn day(cx: &Cx<'_>, at: i64) -> Cell {
    Cell::ordered(cx.clock.day(cx.lang, at.div_euclid(DAY)), at as f64)
}

/// Whether what lasts from `from` to `to` is over, runs or is to come.
fn running(cx: &Cx<'_>, from: i64, to: Option<i64>) -> Cell {
    let now = cx.clock.now;
    let (phrase, tone) = if now < from {
        (Phrase::ManageStandsPrepared, Tone::Quiet)
    } else if to.is_some_and(|to| to <= now) {
        (Phrase::ManageOver, Tone::Quiet)
    } else {
        (Phrase::ManageRunningNow, Tone::Good)
    };
    Cell::text(cx.text(phrase)).meant(tone)
}

fn ladder(cx: &Cx<'_>, seasons: &[LadderSeason]) -> Table {
    let row = |season: &LadderSeason| {
        Row::new(
            written(season.id),
            vec![
                day(cx, season.starts_at),
                season
                    .ends_at
                    .map_or_else(|| Cell::unknown(cx.lang), |at| last_day(cx, at)),
                running(cx, season.starts_at, season.ends_at),
                Cell::count(cx.lang, season.players),
                Cell::count(cx.lang, season.matches),
            ],
        )
    };
    Table {
        id: "ladder-seasons",
        title: Some(cx.text(Phrase::ManageLadderSeasons)),
        columns: vec![
            Column::text(cx.text(Phrase::ManageBegins), 6.0),
            Column::text(cx.text(Phrase::ManageEndsAt), 8.5),
            Column::text(cx.text(Phrase::ManageState), 5.0),
            Column::number(cx.text(Phrase::ManageTabPlayers), 5.0).spare(1),
            Column::number(cx.text(Phrase::ManageGames), 5.0),
        ],
        rows: seasons.iter().map(row).collect(),
        per_page: 12,
        empty: Some(cx.text(Phrase::ManageNothingYet)),
        ..Table::default()
    }
}

fn tasks(cx: &Cx<'_>, calendar: &Calendar) -> Table {
    // What runs and what comes next, then what was, the last first.
    let mut entries: Vec<&Entry> = calendar.entries.iter().collect();
    entries.sort_by_key(|entry| {
        let over = entry.ends_at <= cx.clock.now;
        (
            over,
            if over {
                -entry.starts_at
            } else {
                entry.starts_at
            },
        )
    });
    let rows = entries
        .iter()
        .map(|entry| {
            let (standing, tone) = match entry.standing {
                Standing::Published => (Phrase::ManageStandsPublished, Tone::Good),
                Standing::Withdrawn => (Phrase::ManageStandsWithdrawn, Tone::Bad),
                Standing::Prepared => (Phrase::ManageStandsPrepared, Tone::Quiet),
            };
            Row::new(
                written(entry.id),
                vec![
                    Cell::text(task_kind(cx, &entry.kind)),
                    day(cx, entry.starts_at),
                    last_day(cx, entry.ends_at),
                    Cell::text(cx.text(standing)).meant(tone),
                ],
            )
        })
        .collect();
    Table {
        id: "task-calendar",
        title: Some(cx.text(Phrase::ManageTaskCalendar)),
        columns: vec![
            Column::text(cx.text(Phrase::ManageKind), 11.5),
            Column::text(cx.text(Phrase::ManageBegins), 7.0),
            Column::text(cx.text(Phrase::ManageEndsAt), 7.0).spare(1),
            Column::text(cx.text(Phrase::ManageState), 9.0),
        ],
        rows,
        per_page: 12,
        empty: Some(cx.text(Phrase::ManageNothingYet)),
        ..Table::default()
    }
}

pub(super) fn seasons(cx: &Cx<'_>) -> Page {
    let Answered::Central(answer) = cx.at_central(AtCentral::Seasons)? else {
        return Err(State::Loading);
    };
    let Answer::Seasons { calendar } = &**answer else {
        return Err(State::Loading);
    };
    Ok(vec![
        Block::Tiles(calendar.stock.iter().map(|kind| stock(cx, kind)).collect()),
        halves(
            Block::Table(tasks(cx, calendar)),
            Block::Table(ladder(cx, &calendar.ladder)),
        ),
        Block::Note(cx.text(Phrase::ManageSeasonsHow), Tone::Quiet),
    ])
}
