//! Dice and coins, without a renderer: which throws are news, and who rolled
//! what for the first turn.
//!
//! The result of a die is the engine's and comes in the game's log, to every
//! seat, watcher and replay alike. [`Throws`] reads the lines as they arrive
//! and keeps what has not been shown yet; [`first`] works out a roll for who
//! goes first that ends as the engine has decided, and [`opening`] keeps back
//! who that is until the dice lie. A throw holds nothing up: the table shows
//! it while the game goes on, and one that comes too late for that is only in
//! the log.

pub mod first;
pub mod opening;

use std::collections::VecDeque;

use baylee_core::ids::PlayerId;
pub use baylee_core::planar::PlanarFace;
use baylee_view::{LogEntry, LogEvent, LogTail, PlayerView};

/// How many throws may wait behind the one on the table. A loop that rolls a
/// die a step would otherwise still be throwing them when the game is over;
/// the oldest waiting one is let go, and every one of them is in the log.
pub const WAITING_CAP: usize = 3;

/// How many single results of one throw are kept. No table shows more dice.
pub const RESULTS_CAP: usize = 10;

/// Dice of one kind thrown together.
#[derive(Clone, PartialEq, Eq, Debug)]
pub struct Dice {
    /// The sides each of them has.
    pub sides: u32,
    /// The first [`RESULTS_CAP`] results, in the order they were rolled.
    pub results: Vec<u32>,
    /// How many there were.
    pub count: u32,
    /// All of them together.
    pub sum: u64,
}

impl Dice {
    /// One die, or `count` that all show the same.
    #[must_use]
    pub fn new(sides: u32, result: u32, count: u32) -> Self {
        Self {
            sides,
            results: vec![result; (count as usize).min(RESULTS_CAP)],
            count,
            sum: u64::from(result) * u64::from(count),
        }
    }

    fn add(&mut self, more: &Self) {
        let room = RESULTS_CAP.saturating_sub(self.results.len());
        self.results.extend(more.results.iter().take(room));
        self.count = self.count.saturating_add(more.count);
        self.sum = self.sum.saturating_add(more.sum);
    }
}

/// Coins flipped together.
#[derive(Clone, PartialEq, Eq, Debug)]
pub struct Coins {
    /// The first [`RESULTS_CAP`] of them, and whether each was won.
    pub won: Vec<bool>,
    /// How many there were.
    pub count: u32,
    /// How many of them were won.
    pub wins: u32,
}

impl Coins {
    /// One coin, or `count` that all fell the same way.
    #[must_use]
    pub fn new(won: bool, count: u32) -> Self {
        Self {
            won: vec![won; (count as usize).min(RESULTS_CAP)],
            count,
            wins: if won { count } else { 0 },
        }
    }

    fn add(&mut self, more: &Self) {
        let room = RESULTS_CAP.saturating_sub(self.won.len());
        self.won.extend(more.won.iter().take(room));
        self.count = self.count.saturating_add(more.count);
        self.wins = self.wins.saturating_add(more.wins);
    }
}

/// What was thrown.
#[derive(Clone, PartialEq, Eq, Debug)]
pub enum What {
    /// Dice with numbers.
    Dice(Dice),
    /// Coins.
    Coins(Coins),
    /// The planar die, always alone.
    Planar(PlanarFace),
}

impl What {
    /// Puts `more` with it if they are one throw: dice of one kind, or coins.
    fn join(&mut self, more: &Self) -> bool {
        match (self, more) {
            (Self::Dice(held), Self::Dice(more)) if held.sides == more.sides => held.add(more),
            (Self::Coins(held), Self::Coins(more)) => held.add(more),
            _ => return false,
        }
        true
    }
}

/// A throw to be shown.
#[derive(Clone, PartialEq, Eq, Debug)]
pub struct Thrown {
    /// Counts the throws of this game, from 1.
    pub number: u64,
    /// Whose it is.
    pub player: PlayerId,
    /// What was thrown.
    pub what: What,
}

/// The throws the table has not shown yet, oldest first.
///
/// Only lines this socket hears happen are news: a telling from the log's
/// first line is history, and so is every further part of it, which repeats
/// its view's `seq` (see [`crate::reveals`], which reads the same log by the
/// same rule).
#[derive(Clone, Default, Debug)]
pub struct Throws {
    waiting: VecDeque<Thrown>,
    retold: Option<u64>,
    numbered: u64,
}

/// What a line of the log throws. The one place that knows the log's lines
/// for it.
fn thrown(entry: &LogEntry) -> Option<(PlayerId, What)> {
    match entry.event {
        LogEvent::DiceRolled {
            player,
            sides,
            result,
        } => Some((player, What::Dice(Dice::new(sides, result, entry.repeat)))),
        LogEvent::CoinFlipped { player, won } => {
            Some((player, What::Coins(Coins::new(won, entry.repeat))))
        }
        LogEvent::PlanarDieRolled { player, face } => Some((player, What::Planar(face))),
        _ => None,
    }
}

impl Throws {
    /// Reads a frame's log: `tail` as it arrived beside `view`, and `new`,
    /// its entries the book did not hold yet. What one player throws of one
    /// kind in one frame is one throw.
    pub fn heard(&mut self, tail: &LogTail, view: &PlayerView, new: &[LogEntry]) -> bool {
        if tail.entries.is_empty() {
            return false;
        }
        if tail.from == 0 {
            self.retold = Some(view.seq);
        }
        if self.retold == Some(view.seq) {
            return false;
        }
        let mut together: Vec<(PlayerId, What)> = Vec::new();
        for (player, what) in new.iter().filter_map(thrown) {
            let joined = together
                .iter_mut()
                .any(|(held, with)| *held == player && with.join(&what));
            if !joined {
                together.push((player, what));
            }
        }
        for (player, what) in together {
            self.throw(player, what);
        }
        true
    }

    /// The glass can load while the die is waiting for its turn.
    #[must_use]
    pub fn planar_waits(&self) -> bool {
        self.waiting
            .iter()
            .any(|t| matches!(t.what, What::Planar(_)))
    }

    /// Puts one throw behind the others, from wherever it is known.
    pub fn throw(&mut self, player: PlayerId, what: What) {
        self.numbered += 1;
        self.waiting.push_back(Thrown {
            number: self.numbered,
            player,
            what,
        });
        if self.waiting.len() > WAITING_CAP {
            self.waiting.pop_front();
        }
    }

    /// The next throw to show, taken off the pile.
    pub fn take(&mut self) -> Option<Thrown> {
        self.waiting.pop_front()
    }

    /// Whether one waits: what lies on the table makes room sooner.
    #[must_use]
    pub fn waits(&self) -> bool {
        !self.waiting.is_empty()
    }

    /// How many there were since the start. Less than before means that this
    /// is another telling: a replay jumped elsewhere.
    #[must_use]
    pub const fn told(&self) -> u64 {
        self.numbered
    }

    /// Forgets what waits.
    pub fn clear(&mut self) {
        self.waiting.clear();
    }
}

#[cfg(test)]
mod tests;
