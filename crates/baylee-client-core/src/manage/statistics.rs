//! A period in counts: `GET /manage/statistics`.

use serde::Deserialize;

use super::games::Played;

/// `GET /manage/statistics`: the games and players of a period.
///
/// Its days are UTC days, today the last. What a game's record did not say when
/// it was kept is counted as unknown, never guessed: see [`Self::kinds_since`].
#[derive(Clone, Debug, Default, PartialEq, Deserialize)]
#[serde(default)]
pub struct Statistics {
    /// The gateway's clock when it counted.
    pub at: String,
    /// How many days it covers.
    pub days: u16,
    /// Since when a game's record says its kind and its format; none while no
    /// game says it.
    pub kinds_since: Option<String>,
    /// Day by day.
    pub daily: Daily,
    /// Every finished game of the period: how long they were.
    pub lengths: Lengths,
    /// The same for each kind that was played.
    pub kinds: Vec<KindLengths>,
    /// How they ended.
    pub ends: Ends,
    /// Against whom people played.
    pub against: Against,
    /// The commanders people played most, the most played first.
    pub commanders: Vec<Commander>,
    /// The colours of the decks people played, the most played first.
    pub colours: Vec<Colours>,
    /// How many decks a commander or a colour identity must have been played
    /// with to be listed.
    pub listed_from: u64,
    /// Different accounts that played in the period, as [`Daily::players`] counts
    /// them.
    pub players: u64,
    /// The sums of the period before, which is as long and ends where this one
    /// begins; none from a gateway that does not count it.
    pub before: Option<Before>,
}

/// The sums of the period before, to tell a change by.
#[derive(Clone, Debug, Default, PartialEq, Eq, Deserialize)]
#[serde(default)]
pub struct Before {
    /// The games begun, by their kind.
    pub kinds: Vec<KindSum>,
    /// Different accounts that played.
    pub players: u64,
    /// How long its finished games were.
    pub lengths: Lengths,
    /// How they ended.
    pub ends: Ends,
    /// Against whom people played.
    pub against: Against,
}

/// How many games of one kind were begun.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Deserialize)]
#[serde(default)]
pub struct KindSum {
    /// Which.
    pub kind: Played,
    /// How many.
    pub games: u64,
}

/// Counts for each day: every column has one number a day.
#[derive(Clone, Debug, Default, PartialEq, Eq, Deserialize)]
#[serde(default)]
pub struct Daily {
    /// The days, `2026-12-24`, the oldest first and none left out.
    pub day: Vec<String>,
    /// The accounts, guests among them, that sat in a game begun that day. A
    /// ranked chair has no account at the gateway and is not among them.
    pub players: Vec<u64>,
    /// The games begun that day, by their kind; only kinds that were played.
    pub kinds: Vec<KindDays>,
    /// The same by their format, the most played first; the last may be `None`,
    /// for the formats that are not listed and the games that say none.
    pub formats: Vec<FormatDays>,
}

/// One kind's games for each day.
#[derive(Clone, Debug, Default, PartialEq, Eq, Deserialize)]
#[serde(default)]
pub struct KindDays {
    /// Which.
    pub kind: Played,
    /// Begun that day.
    pub games: Vec<u64>,
}

/// One format's games for each day.
#[derive(Clone, Debug, Default, PartialEq, Eq, Deserialize)]
#[serde(default)]
pub struct FormatDays {
    /// Which, by Scryfall's key.
    pub format: Option<String>,
    /// Begun that day.
    pub games: Vec<u64>,
}

/// How long finished games were. One that was cut off has no end and is not
/// among them.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Deserialize)]
#[serde(default)]
pub struct Lengths {
    /// How many games.
    pub games: u64,
    /// The median of their length.
    pub median_secs: Option<u64>,
    /// Nine of ten took at most this long.
    pub p90_secs: Option<u64>,
    /// The median of their turns.
    pub median_turns: Option<u32>,
    /// Nine of ten had at most this many.
    pub p90_turns: Option<u32>,
}

/// How long one kind's games were.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Deserialize)]
#[serde(default)]
pub struct KindLengths {
    /// Which.
    pub kind: Played,
    /// How long.
    #[serde(flatten)]
    pub lengths: Lengths,
}

/// How the games of a period ended, in counts.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Deserialize)]
#[serde(default)]
pub struct Ends {
    /// Somebody won.
    pub won: u64,
    /// Nobody won, by the rules.
    pub drawn: u64,
    /// Somebody won because the others gave up; none where the engines of the
    /// period did not say so, and those games are in `won`.
    pub given_up: Option<u64>,
    /// Everybody left.
    pub abandoned: u64,
    /// Ended by an administrator: void.
    pub closed: u64,
    /// Its engine or the gateway stopped: void.
    pub cut_off: u64,
    /// Another way.
    pub other: u64,
}

impl Ends {
    /// All of them.
    #[must_use]
    pub fn all(&self) -> u64 {
        self.won
            + self.drawn
            + self.given_up.unwrap_or(0)
            + self.abandoned
            + self.closed
            + self.cut_off
            + self.other
    }

    /// Those without a result.
    #[must_use]
    pub fn void(&self) -> u64 {
        self.closed + self.cut_off
    }
}

/// Against whom people played, in games. A game is counted once.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Deserialize)]
#[serde(default)]
pub struct Against {
    /// Two people or more sat there.
    pub people: u64,
    /// One person, and a language model or an AI player of the ladder.
    pub models: u64,
    /// One person and the house AI alone.
    pub house: u64,
    /// No person.
    pub nobody: u64,
    /// Nothing says who sat there.
    pub unknown: u64,
}

/// A commander and the decks people played it with.
#[derive(Clone, Debug, Default, PartialEq, Eq, Deserialize)]
#[serde(default)]
pub struct Commander {
    /// Its `CardIndex`.
    pub card: u32,
    /// Its English name.
    pub name: String,
    /// Decks of the period: one for each game it was played in.
    pub decks: u64,
}

/// A colour identity and the decks people played with it.
#[derive(Clone, Debug, Default, PartialEq, Eq, Deserialize)]
#[serde(default)]
pub struct Colours {
    /// `WUBRG` letters; empty for colourless.
    pub colours: String,
    /// Decks of the period: one for each game one was played in.
    pub decks: u64,
}
