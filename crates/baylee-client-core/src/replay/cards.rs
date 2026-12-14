//! Cards the viewer's seat played in one replay, through the playhead.
//! Borrow only the log already shown, so seeking drops future events and
//! repeated snapshots do not accumulate. Nothing survives the open sheet.

use super::{Check, Header, Source, TapePerspective, Timeline};
use baylee_core::ids::{CardIndex, PlayerId};
use baylee_view::{LogEntry, LogEvent, LogObject};
use std::cmp::Reverse;
use std::collections::BTreeMap;

/// A played face of a card. Multiple printings contribute to one row.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct CardPlay<'a> {
    /// Rules identity as projected in the log.
    pub index: CardIndex,
    /// The face played.
    pub face: u8,
    /// Its name when played, retained for the clone guard.
    pub name: &'a str,
    /// True for a land play, false for a cast.
    pub land: bool,
    /// Times played, including folded repeats.
    pub count: u64,
    /// The most recent play, as a replay step.
    pub step: usize,
    /// The turn of that play, from the event itself.
    pub turn: u32,
}

/// A sample of plays, not cards drawn, deck membership or resolved spells.
#[derive(Debug, Default, PartialEq, Eq)]
pub struct CardPlays<'a> {
    /// Confirmed own spells cast.
    pub casts: u64,
    /// Confirmed own lands played.
    pub lands: u64,
    /// Most played first, then most recently played.
    pub rows: Vec<CardPlay<'a>>,
}

/// A public table is labelled seat zero too. Only the viewer's own seat
/// projection of a kept or hosted game can support a personal review.
#[must_use]
pub fn own_seat(header: &Header, viewer: PlayerId) -> bool {
    header.source != Source::File
        && header.perspective == TapePerspective::Seat
        && header.own
        && header.seat == viewer.get()
}

impl<'a> CardPlays<'a> {
    /// Count named plays in the checked part of the replay up to `through`.
    /// A cast without an origin can be a copy. Both the player and the
    /// recorded owner must be this seat, even for plays out of exile.
    #[must_use]
    pub fn through(
        timeline: &Timeline,
        through: usize,
        viewer: PlayerId,
        mut log: &'a [LogEntry],
    ) -> Self {
        let mut sample = Self::default();
        let mut rows = BTreeMap::new();
        for step in 0..=through.min(timeline.last()) {
            let Some(mark) = timeline.step(step) else {
                break;
            };
            if mark.check == Check::Unverified {
                break;
            }
            let Some((new, rest)) = log.split_at_checked(mark.lines) else {
                break;
            };
            log = rest;
            for entry in new {
                let (player, object, from, is_land) = match &entry.event {
                    LogEvent::Cast {
                        player,
                        spell,
                        from: Some(from),
                    } => (player, spell, from, false),
                    LogEvent::LandPlayed {
                        player,
                        land,
                        from: Some(from),
                    } => (player, land, from, true),
                    _ => continue,
                };
                if *player != viewer || from.owner != viewer || entry.repeat == 0 {
                    continue;
                }
                let LogObject::Known {
                    card: Some(card),
                    token: None,
                    name,
                    ..
                } = object
                else {
                    continue;
                };
                if name.trim().is_empty() {
                    continue;
                }
                let count = u64::from(entry.repeat);
                if is_land {
                    sample.lands += count;
                } else {
                    sample.casts += count;
                }
                let row = rows
                    .entry((card.index, card.face, name, is_land))
                    .or_insert(CardPlay {
                        index: card.index,
                        face: card.face,
                        name,
                        land: is_land,
                        count: 0,
                        step,
                        turn: entry.turn,
                    });
                row.count += count;
                row.step = step;
                row.turn = entry.turn;
            }
        }
        sample.rows = rows.into_values().collect();
        sample
            .rows
            .sort_by_key(|row| Reverse((row.count, row.step)));
        sample
    }
}
