//! The games of a player's own book, one row for each.
//!
//! Three lists know of them, and no single one knows them all. The replay
//! library ([`Entry`]) has what can be watched, casual games and games
//! against the house among them. This computer's journal ([`Seen`]) has the
//! ranked games it saw confirmed. Central ([`Game`]) has every ranked game of
//! the account, on every device, but neither its time nor its replay.
//!
//! [`rows`] puts them together. A game that two lists may both mean stands
//! once: a row too few is a gap, a row too many is a game nobody played.

use crate::ranks::api::Format;
use crate::replay::library::{Entry, EntrySource, Filters, Outcome, ResultFilter, SourceFilter};
pub use central_api::games::{Game, GameCursor, GamePage, Opponent};
pub use central_api::ranked::export::Verdict;

/// The milliseconds of a day.
const DAY: i64 = 86_400_000;

/// A ranked game this computer saw confirmed.
#[derive(Clone, PartialEq, Eq, Debug)]
pub struct Seen {
    /// Its number in the ladder.
    pub id: [u8; 16],
    /// The gateway's id of the same game, which names its replay.
    pub replay: Option<String>,
    /// The seat it was played from.
    pub seat: u8,
    /// The ladder's format.
    pub format: Format,
    /// When the result was seen, Unix milliseconds.
    pub at: i64,
    /// None for a draw.
    pub won: Option<bool>,
    /// The player's Elo after it, and what it changed.
    pub elo: (i32, i32),
    /// The same of the deck.
    pub deck: (i32, i32),
}

impl Seen {
    /// How it went.
    #[must_use]
    pub const fn outcome(&self) -> Outcome {
        match self.won {
            Some(true) => Outcome::Won,
            Some(false) => Outcome::Lost,
            None => Outcome::Draw,
        }
    }
}

/// How a ranked game went, in the library's words.
#[must_use]
pub const fn outcome(result: Verdict) -> Outcome {
    match result {
        Verdict::Won => Outcome::Won,
        Verdict::Lost => Outcome::Lost,
        Verdict::Drawn => Outcome::Draw,
    }
}

/// Everything known of the player's games.
#[derive(Clone, Copy, Debug)]
pub struct Known<'a> {
    /// The gateway in use: a journal's replay is one of its games.
    pub gateway: &'a str,
    /// What can be watched.
    pub entries: &'a [Entry],
    /// What this computer saw confirmed.
    pub seen: &'a [Seen],
    /// What Central has sent so far, newest first.
    pub central: &'a [Game],
}

/// One game: which of the lists know it, by their places.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub struct Row {
    /// In the replay library.
    pub entry: Option<usize>,
    /// In this computer's journal.
    pub seen: Option<usize>,
    /// In Central's list.
    pub central: Option<usize>,
    /// Where it stands among the others, Unix milliseconds.
    order: i64,
}

impl Row {
    /// When it was played, Unix milliseconds, where a list says so. Central
    /// alone gives a day only.
    #[must_use]
    pub fn at(&self, known: &Known) -> Option<i64> {
        self.entry
            .and_then(|at| i64::try_from(known.entries[at].started).ok())
            .or_else(|| self.seen.map(|at| known.seen[at].at))
    }

    /// How it went.
    #[must_use]
    pub fn outcome(&self, known: &Known) -> Outcome {
        self.central
            .map(|at| outcome(known.central[at].result))
            .or_else(|| self.seen.map(|at| known.seen[at].outcome()))
            .or_else(|| self.entry.map(|at| known.entries[at].result))
            .unwrap_or(Outcome::Unknown)
    }

    /// The ladder's format, for a ranked game.
    #[must_use]
    pub fn format(&self, known: &Known) -> Option<Format> {
        self.central
            .map(|at| known.central[at].format)
            .or_else(|| self.seen.map(|at| known.seen[at].format))
    }

    /// The player's Elo after it and what it changed, for a ranked game.
    #[must_use]
    pub fn elo(&self, known: &Known) -> Option<(i32, i32)> {
        self.central
            .map(|at| (known.central[at].elo, known.central[at].delta))
            .or_else(|| self.seen.map(|at| known.seen[at].elo))
    }
}

/// The day a moment falls in, in UTC.
const fn day(ms: i64) -> i64 {
    ms.div_euclid(DAY)
}

/// Every game once, newest first.
#[must_use]
pub fn rows(known: &Known) -> Vec<Row> {
    let mut rows: Vec<Row> = known
        .entries
        .iter()
        .enumerate()
        .map(|(at, entry)| Row {
            entry: Some(at),
            order: i64::try_from(entry.started).unwrap_or(0),
            ..Row::default()
        })
        .collect();
    // The journal names its replay, so this pair is certain.
    for (at, seen) in known.seen.iter().enumerate() {
        let of = |row: &&mut Row| {
            row.seen.is_none()
                && row
                    .entry
                    .is_some_and(|at| is_replay(&known.entries[at], seen, known.gateway))
        };
        if let Some(row) = rows.iter_mut().find(of) {
            row.seen = Some(at);
        } else {
            rows.push(Row {
                seen: Some(at),
                order: seen.at,
                ..Row::default()
            });
        }
    }
    for (at, game) in known.central.iter().enumerate() {
        let best = rows
            .iter()
            .enumerate()
            .filter(|(_, row)| row.central.is_none())
            .filter_map(|(place, row)| Some((likeness(game, row, known)?, place)))
            .min();
        if let Some((_, place)) = best {
            rows[place].central = Some(at);
        }
    }
    // A game only Central knows stands on its day, later than the older ones
    // of Central's own order: that much the list says, and no hour.
    let mut later = i64::MIN;
    let mut lone = Vec::new();
    for (at, game) in known.central.iter().enumerate().rev() {
        if let Some(row) = rows.iter().find(|row| row.central == Some(at)) {
            later = later.max(row.order);
            continue;
        }
        later = later.saturating_add(1).max(game.day.saturating_mul(DAY));
        lone.push(Row {
            central: Some(at),
            order: later,
            ..Row::default()
        });
    }
    rows.extend(lone);
    rows.sort_by_key(|row| (std::cmp::Reverse(row.order), row.central, row.entry));
    rows
}

/// Whether the entry is the replay of a journal's game.
fn is_replay(entry: &Entry, seen: &Seen, gateway: &str) -> bool {
    let EntrySource::Hosted { gateway: on, game } = &entry.source else {
        return false;
    };
    on == gateway && entry.seat == seen.seat && seen.replay.as_ref() == Some(game)
}

/// How well a row answers to a game of Central's: less is better, none for a
/// row that is certainly another game.
fn likeness(game: &Game, row: &Row, known: &Known) -> Option<(u8, i64)> {
    if row.outcome(known) != outcome(game.result) {
        return None;
    }
    if let Some(at) = row.seen {
        // The same Elo after the same change: this one, seen when the client
        // came back to it.
        let seen = &known.seen[at];
        let same = seen.format == game.format && seen.elo == (game.elo, game.delta);
        let late = day(seen.at) - game.day;
        return (same && late >= -1).then_some((0, late.abs()));
    }
    // A hosted game of two that ended about then, against whoever Central
    // names. The library does not say whether it was ranked.
    let entry = &known.entries[row.entry?];
    if entry.is_local() || entry.players.len() != 2 {
        return None;
    }
    let ended = day(i64::try_from(entry.ended.unwrap_or(entry.started)).ok()?);
    let apart = (ended - game.day).abs();
    let named = same_opponent(&game.opponent, entry)?;
    (apart <= 1).then_some((if named { 1 } else { 2 }, apart))
}

/// Whether Central's opponent is the entry's: certainly, perhaps, or, with
/// none, certainly not.
fn same_opponent(opponent: &Opponent, entry: &Entry) -> Option<bool> {
    let other = entry.players.iter().find(|p| !p.you)?;
    if other.house.is_some() {
        return None;
    }
    let (Opponent::Person { name, tag } | Opponent::Ai { name, tag, .. }) = opponent else {
        return Some(false);
    };
    // Only two full handles can be told apart, and somebody who took another
    // name since keeps the number.
    let Some((theirs, number)) = other.name.rsplit_once('#') else {
        return Some(false);
    };
    (number.parse() == Ok(*tag)).then_some(theirs == name)
}

/// How many sat at the table.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub enum Seats {
    /// Any number.
    #[default]
    Any,
    /// Two.
    Duel,
    /// Three and more.
    Several,
}

/// In which order the games stand.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub enum Order {
    /// The newest first.
    #[default]
    Newest,
    /// The longest first.
    Longest,
    /// The one with the most turns first.
    MostTurns,
}

/// Leaves the rows out that the filters do not pass, and puts the rest in
/// order. `named` says what a ranked game without a replay can be found by.
pub fn sift(
    rows: &mut Vec<Row>,
    known: &Known,
    filters: &Filters,
    (seats, order): (Seats, Order),
    commander: &dyn Fn(u32) -> Option<String>,
    named: &dyn Fn(&Row) -> String,
) {
    let query = filters.query.trim().to_lowercase();
    rows.retain(|row| {
        let players = row.entry.map_or(2, |at| known.entries[at].players.len());
        let seated = match seats {
            Seats::Any => true,
            Seats::Duel => players <= 2,
            Seats::Several => players > 2,
        };
        seated
            && match row.entry {
                Some(at) => filters.pass(&known.entries[at], commander),
                // A ranked game was played online, and there is nothing of it
                // to put into an archive.
                None => {
                    matches!(filters.source, SourceFilter::All | SourceFilter::Online)
                        && match filters.result {
                            ResultFilter::Any => true,
                            ResultFilter::Only(only) => row.outcome(known) == only,
                        }
                        && (query.is_empty() || named(row).to_lowercase().contains(&query))
                }
            }
    });
    let of = |row: &Row| row.entry.map(|at| &known.entries[at]);
    match order {
        Order::Newest => {}
        Order::Longest => {
            rows.sort_by_key(|row| std::cmp::Reverse(of(row).and_then(Entry::minutes)));
        }
        Order::MostTurns => {
            rows.sort_by_key(|row| std::cmp::Reverse(of(row).and_then(|entry| entry.turns)));
        }
    }
}

/// What the recorded games come to.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub struct Figures {
    /// Recorded on this computer, and by the gateway.
    pub local: usize,
    /// See `local`.
    pub online: usize,
    /// Won, lost and drawn.
    pub results: [usize; 3],
    /// Wins in a row, at best and now.
    pub streaks: [usize; 2],
    /// The middle game: minutes and turns.
    pub average: (u64, u64),
    /// The longest: minutes and turns.
    pub longest: (u64, u32),
    /// Known to play the same today.
    pub verified: usize,
    /// Those that show every hand.
    pub open: usize,
}

impl Figures {
    /// Reads them off the library, whose newest game stands first.
    #[must_use]
    pub fn over(entries: &[Entry]) -> Self {
        let mut all = Self::default();
        let (mut run, mut broken) = (0, false);
        let (mut minutes, mut turns) = ((0, 0), (0, 0));
        for entry in entries {
            *(if entry.is_local() {
                &mut all.local
            } else {
                &mut all.online
            }) += 1;
            match entry.result {
                Outcome::Won => {
                    all.results[0] += 1;
                    run += 1;
                    all.streaks[0] = all.streaks[0].max(run);
                    all.streaks[1] += usize::from(!broken);
                }
                Outcome::Lost | Outcome::Draw => {
                    all.results[if entry.result == Outcome::Lost { 1 } else { 2 }] += 1;
                    (run, broken) = (0, true);
                }
                Outcome::Unfinished | Outcome::Unknown => {}
            }
            if let Some(played) = entry.minutes() {
                minutes = (minutes.0 + played, minutes.1 + 1);
                all.longest.0 = all.longest.0.max(played);
            }
            if let Some(took) = entry.turns {
                turns = (turns.0 + u64::from(took), turns.1 + 1);
                all.longest.1 = all.longest.1.max(took);
            }
            all.verified +=
                usize::from(entry.check != crate::replay::library::EntryCheck::Unverified);
            let seat = baylee_core::ids::PlayerId::new(entry.seat);
            all.open += usize::from(entry.can.offers(crate::replay::Perspective::AllHands(seat)));
        }
        let middle = |(sum, n): (u64, u64)| sum.checked_div(n).unwrap_or(0);
        all.average = (middle(minutes), middle(turns));
        all
    }
}

#[cfg(test)]
mod tests;
