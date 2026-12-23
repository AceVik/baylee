//! The sets a host chooses from: complete ones with their real boosters, the
//! others as Baylee packs. The gateway says which are which, because its
//! registry deals the packs.

use baylee_cards::draft::{DraftSet, DraftSets, DraftSource, MISSING_NAMED, draft_sets};

/// A list longer than this is no answer of a gateway.
const MAX_BYTES: usize = 1024 * 1024;
const MAX_SETS: usize = 1_000;
const MAX_NAME: usize = 200;

/// The choice of sets while a table is being made.
#[derive(Clone, Debug, Default)]
pub struct SetShelf {
    sets: Vec<DraftSet>,
    /// The gateway lists its sets, so it knows real boosters.
    boosters: bool,
}

impl SetShelf {
    /// Where a gateway lists its sets. It asks for the session bearer.
    pub const PATH: &'static str = "/lobby/draft/sets";

    /// Fill the shelf with a gateway's answer. False, and the shelf stays as
    /// it was, when it is not one.
    pub fn answered(&mut self, bytes: &[u8]) -> bool {
        let Some(sets) = read(bytes) else {
            return false;
        };
        self.sets = sets;
        self.boosters = true;
        true
    }

    /// A gateway up to 0.4.4 answers 404. It deals Baylee packs and the two
    /// editions of 1994, so this build's own list says what there is.
    pub fn older_gateway(&mut self) {
        self.sets = draft_sets(|_| true).sets;
        self.sets.retain(|set| set.baylee || is_edition(&set.code));
        self.boosters = false;
    }

    /// Whether an answer has arrived.
    #[must_use]
    pub const fn is_empty(&self) -> bool {
        self.sets.is_empty()
    }

    /// Whether this gateway opens the set's real boosters.
    #[must_use]
    pub fn real(&self, set: &DraftSet) -> bool {
        set.complete() && (self.boosters || is_edition(&set.code))
    }

    /// What to send to open `set`. None for a set that is not complete and
    /// has too few cards for Baylee packs.
    #[must_use]
    pub fn source(&self, set: &DraftSet) -> Option<DraftSource> {
        let code = set.code.clone();
        if self.boosters {
            set.source()
        } else if is_edition(&code) {
            Some(DraftSource::Edition { set: code })
        } else {
            set.baylee
                .then_some(DraftSource::Baylee { set: Some(code) })
        }
    }

    /// Sets that match every word of `query` in name, code or year, newest
    /// first: the ones with their real boosters, then the unfinished ones.
    #[must_use]
    pub fn search(&self, query: &str) -> [Vec<&DraftSet>; 2] {
        let words: Vec<_> = query.split_whitespace().map(str::to_lowercase).collect();
        let (real, unfinished) = self
            .sets
            .iter()
            .filter(|set| {
                let name = set.name.to_lowercase();
                words.iter().all(|word| {
                    name.contains(word) || set.code.eq_ignore_ascii_case(word) || set.year() == word
                })
            })
            .filter(|set| self.source(set).is_some())
            .partition(|set| self.real(set));
        [real, unfinished]
    }

    /// A set by its code.
    #[must_use]
    pub fn get(&self, code: &str) -> Option<&DraftSet> {
        self.sets.iter().find(|set| set.code == code)
    }
}

fn is_edition(code: &str) -> bool {
    DraftSource::EDITIONS
        .iter()
        .any(|(edition, _)| *edition == code)
}

/// Bound every text and count before one can reach the interface.
fn read(bytes: &[u8]) -> Option<Vec<DraftSet>> {
    if bytes.len() > MAX_BYTES {
        return None;
    }
    let DraftSets { sets, .. } = serde_json::from_slice(bytes).ok()?;
    let named = |names: &[String]| {
        names.len() <= MISSING_NAMED && names.iter().all(|name| name.len() <= MAX_NAME)
    };
    let fits = |set: &DraftSet| {
        (1..=5).contains(&set.code.len())
            && set.code.bytes().all(|c| c.is_ascii_alphanumeric())
            && set.name.len() <= MAX_NAME
            && set.released.len() == 10
            && set.released.is_ascii()
            && (1..=6).contains(&set.packs)
            && (1..=20).contains(&set.size)
            && set.slots.len() <= 20
            && named(&set.missing_names)
            && named(&set.replaced)
    };
    (sets.len() <= MAX_SETS && sets.iter().all(fits)).then_some(sets)
}

#[cfg(test)]
mod tests;
