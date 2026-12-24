//! The page's two tables: who is here and which tables there are, searched
//! and sorted.

use std::cmp::Ordering;

use super::answers::{Barred, Kind, Live, Sample, Seat, Stage, Table};
use crate::replay::library::rfc3339_ms;

/// Where somebody is, by the name of the table where there is one.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum Place {
    /// Playing at a table.
    Playing(String),
    /// Watching a table.
    Watching(String),
    /// Waiting in a room.
    Waiting(String),
    /// In the lobby.
    Lobby,
}

/// Somebody who is here.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PlayerRow {
    /// Their account here.
    pub id: String,
    /// `Name#Tag`, or nothing for an account without a name.
    pub name: String,
    /// Whether they are a guest.
    pub guest: bool,
    /// Where they are.
    pub place: Place,
    /// For how many seconds they are here without a break.
    pub here: Option<u64>,
}

/// How the players are sorted.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum PlayerSort {
    /// By name.
    #[default]
    Name,
    /// The longest here first.
    Longest,
    /// By where they are.
    Place,
}

/// A table: one that waits, a draft, or a running game.
#[derive(Clone, Debug, PartialEq)]
pub struct GameRow {
    /// Its id.
    pub id: String,
    /// The table's name, else its host's.
    pub name: String,
    /// What kind it is.
    pub kind: Kind,
    /// How far it is.
    pub stage: Stage,
    /// Who opened it.
    pub host: Option<String>,
    /// Whether one needs its password.
    pub locked: bool,
    /// Whether it plays an earlier table again.
    pub rematch: bool,
    /// The formats it admits, or those of the decks that were brought.
    pub formats: Vec<String>,
    /// What a draft opens.
    pub opens: Option<String>,
    /// Who sits there, in the order of the chairs.
    pub seats: Vec<Seat>,
    /// For how many seconds it is being played, or open while it is not.
    pub age: Option<u64>,
    /// How many spectators the players are told of.
    pub spectators: u32,
    /// Cores it uses.
    pub cpu: Option<f64>,
    /// Memory it uses.
    pub rss: Option<u64>,
    /// How long it takes to answer.
    pub answer_ms: Option<f64>,
    /// Why it cannot be followed.
    pub watch: Option<Barred>,
    /// Why it cannot be ended.
    pub close: Option<Barred>,
}

/// How the games are sorted.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum GameSort {
    /// The newest first.
    #[default]
    Newest,
    /// The busiest first.
    Cpu,
    /// The largest first.
    Memory,
    /// The slowest first.
    Slowest,
}

/// Whether every word of `asked` stands in one of `fields`.
fn finds<'a>(asked: &str, fields: &(impl Iterator<Item = &'a str> + Clone)) -> bool {
    asked.split_whitespace().all(|word| {
        let word = word.to_lowercase();
        fields
            .clone()
            .any(|field| field.to_lowercase().contains(&word))
    })
}

fn seconds_between(from: Option<&str>, now: &str) -> Option<u64> {
    let now = rfc3339_ms(now)?;
    Some(now.saturating_sub(rfc3339_ms(from?)?) / 1000)
}

/// Descending, with nothing measured last.
fn most_first(a: Option<f64>, b: Option<f64>) -> Ordering {
    match (a, b) {
        (Some(a), Some(b)) => b.total_cmp(&a),
        (Some(_), None) => Ordering::Less,
        (None, Some(_)) => Ordering::Greater,
        (None, None) => Ordering::Equal,
    }
}

/// Who is here, as `asked` and `sort` want it.
#[must_use]
pub fn player_rows(live: &Live, asked: &str, sort: PlayerSort) -> Vec<PlayerRow> {
    let named = |id: &str| {
        live.tables
            .iter()
            .find(|table| table.id == id)
            .map_or_else(String::new, |table| table.name.clone())
    };
    let mut rows: Vec<PlayerRow> = live
        .players
        .iter()
        .map(|player| PlayerRow {
            id: player.id.clone(),
            name: player.handle.clone().unwrap_or_default(),
            guest: player.guest.unwrap_or(false),
            place: if let Some(id) = &player.playing {
                Place::Playing(named(id))
            } else if let Some(id) = player.watching.first() {
                Place::Watching(named(id))
            } else if let Some(id) = &player.waiting {
                Place::Waiting(named(id))
            } else {
                Place::Lobby
            },
            here: seconds_between(player.since.as_deref(), &live.at),
        })
        .filter(|row| {
            let table = match &row.place {
                Place::Playing(name) | Place::Watching(name) | Place::Waiting(name) => name,
                Place::Lobby => "",
            };
            finds(asked, &[row.name.as_str(), table].into_iter())
        })
        .collect();
    let by_name = |a: &PlayerRow, b: &PlayerRow| {
        a.name
            .to_lowercase()
            .cmp(&b.name.to_lowercase())
            .then_with(|| a.id.cmp(&b.id))
    };
    rows.sort_by(|a, b| {
        match sort {
            PlayerSort::Name => Ordering::Equal,
            // Somebody who is only seated has no beginning: last.
            PlayerSort::Longest => b.here.cmp(&a.here),
            PlayerSort::Place => a.place.cmp(&b.place),
        }
        .then_with(|| by_name(a, b))
    });
    rows
}

/// The tables, as `asked` and `sort` want them, with what `sample` measured of
/// each: first those that wait, then the drafts, then the running games.
#[must_use]
pub fn game_rows(
    live: &Live,
    sample: Option<&Sample>,
    asked: &str,
    sort: GameSort,
) -> Vec<GameRow> {
    let mut rows: Vec<GameRow> = live
        .tables
        .iter()
        .filter(|table| {
            let sitting = table
                .seats
                .iter()
                .flat_map(|seat| [&seat.player, &seat.bridge])
                .chain([&table.host])
                .filter_map(Option::as_deref);
            finds(asked, &std::iter::once(table.name.as_str()).chain(sitting))
        })
        .map(|table| game_row(live, sample, table))
        .collect();
    rows.sort_by(|a, b| {
        b.stage
            .cmp(&a.stage)
            .then_with(|| match sort {
                GameSort::Newest => Ordering::Equal,
                GameSort::Cpu => most_first(a.cpu, b.cpu),
                GameSort::Memory => b.rss.cmp(&a.rss),
                GameSort::Slowest => most_first(a.answer_ms, b.answer_ms),
            })
            .then_with(|| a.age.cmp(&b.age))
            .then_with(|| a.id.cmp(&b.id))
    });
    rows
}

fn game_row(live: &Live, sample: Option<&Sample>, table: &Table) -> GameRow {
    let used = sample.and_then(|s| s.games.iter().find(|game| game.game_id == table.id));
    let passed = sample.and_then(|s| s.relay.iter().find(|game| game.game_id == table.id));
    let acts = live.acts.iter().find(|acts| acts.id == table.id);
    // Without the gateway's word nothing is offered.
    let unsaid = Some(Barred::NotPlaying);
    let begun = if table.state == Stage::Playing {
        table.started_at.as_deref()
    } else {
        Some(table.created_at.as_str())
    };
    let mut formats = table.formats.clone();
    if formats.is_empty() {
        for format in table.seats.iter().filter_map(|seat| seat.format.as_ref()) {
            if !formats.contains(format) {
                formats.push(format.clone());
            }
        }
    }
    let host = table.host.clone();
    GameRow {
        id: table.id.clone(),
        name: Some(table.name.trim())
            .filter(|name| !name.is_empty())
            .map_or_else(|| host.clone().unwrap_or_default(), str::to_owned),
        kind: table.kind,
        stage: table.state,
        host,
        locked: table.locked,
        rematch: table.rematch,
        formats,
        opens: table.opens.clone(),
        seats: table.seats.clone(),
        age: seconds_between(begun, &live.at),
        spectators: table.spectators,
        cpu: used.and_then(|used| used.cpu),
        rss: used.map(|used| used.rss),
        answer_ms: passed.and_then(|passed| passed.answer_ms),
        watch: acts.map_or(unsaid, |acts| acts.watch),
        close: acts.map_or(unsaid, |acts| acts.close),
    }
}
