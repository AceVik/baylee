//! What comes again and again is counted, not written down again and again: a
//! stranger who is refused a thousand times a minute is ten lines and then one
//! with a number. A kind is what [`crate::faults::fixed`] leaves of a line's
//! words, of one part at one level.

use std::collections::BTreeMap;
use std::sync::Arc;

use super::{ERROR, WARN};

const SECOND: i64 = 1_000_000;
const MINUTE: i64 = 60 * SECOND;
/// The longest time between two lines that count the same kind. The first comes
/// after a minute, and each takes twice as long as the one before it.
const RARELY: i64 = 60 * MINUTE;
/// How many kinds of one part are told apart at one level.
const KINDS: usize = 20;
/// The words of all beyond them.
const OTHERS: &str = "…";

/// How many lines of a kind are written as they are, and after what time without
/// one there may be one more of them.
const fn whole(level: u8) -> (u32, i64) {
    match level {
        ERROR => (30, MINUTE),
        WARN => (10, MINUTE),
        _ => (100, SECOND),
    }
}

/// What came lately.
#[derive(Default)]
pub(super) struct Repeats {
    parts: BTreeMap<(u8, Arc<str>), BTreeMap<String, Kind>>,
    /// When the next count is due.
    due: Option<i64>,
    /// When what no longer comes was forgotten last.
    swept: i64,
}

struct Kind {
    /// How many more are written as they are.
    left: u32,
    last: i64,
    /// How many were only counted, and since when.
    again: u64,
    since: i64,
    /// After how long that is told.
    period: i64,
}

/// A count that is due: the level, the part and the words.
pub(super) type Told = (u8, Arc<str>, String);

impl Repeats {
    /// Whether a line of `part` with these `words` is written as it is; one that
    /// is not is counted.
    pub(super) fn whole(&mut self, now: i64, level: u8, part: &str, words: &str) -> bool {
        let (most, rest) = whole(level);
        let kinds = self.parts.entry((level, part.into())).or_default();
        let words = if kinds.contains_key(words) || kinds.len() < KINDS {
            words
        } else {
            OTHERS
        };
        let kind = kinds.entry(words.to_owned()).or_insert(Kind {
            left: most,
            last: now,
            again: 0,
            since: 0,
            period: MINUTE,
        });
        let quiet = u32::try_from((now - kind.last).max(0) / rest).unwrap_or(u32::MAX);
        kind.left = kind.left.saturating_add(quiet).min(most);
        kind.last = kind.last.max(now);
        if kind.again == 0 && kind.left > 0 {
            kind.left -= 1;
            return true;
        }
        if kind.again == 0 {
            kind.since = now;
            let due = now + kind.period;
            self.due = Some(self.due.map_or(due, |other| other.min(due)));
        }
        kind.again += 1;
        false
    }

    /// The counts that are due at `now`, and forgets what has not come for long.
    pub(super) fn due(&mut self, now: i64) -> Vec<Told> {
        if self.due.is_none_or(|due| now < due) && now < self.swept + MINUTE {
            return Vec::new();
        }
        self.swept = now;
        let mut told = Vec::new();
        let mut next: Option<i64> = None;
        self.parts.retain(|(level, part), kinds| {
            let (most, rest) = whole(*level);
            kinds.retain(|words, kind| {
                if kind.again > 0 && now >= kind.since + kind.period {
                    let minutes = ((now - kind.since) / MINUTE).max(1);
                    let times = kind.again;
                    let said = format!("{words} (the same again {times} times in {minutes} min)");
                    told.push((*level, Arc::clone(part), said));
                    kind.again = 0;
                    kind.period = (kind.period * 2).min(RARELY);
                }
                if kind.again > 0 {
                    let due = kind.since + kind.period;
                    next = Some(next.map_or(due, |other| other.min(due)));
                }
                let quiet = now - kind.last;
                if quiet > kind.period {
                    kind.period = MINUTE;
                }
                kind.again > 0 || quiet < rest.saturating_mul(most.into()).max(MINUTE)
            });
            !kinds.is_empty()
        });
        self.due = next;
        told
    }

    /// Every count there is, due or not.
    pub(super) fn all(&mut self, now: i64) -> Vec<Told> {
        self.due = Some(now);
        for kind in self.parts.values_mut().flat_map(BTreeMap::values_mut) {
            kind.period = 0;
        }
        self.due(now)
    }
}
