//! The sets a host chooses from: complete ones with their real boosters, the
//! others as Baylee packs. The gateway says which are which, because its
//! registry deals the packs.

use baylee_cards::draft::{
    DraftSet, DraftSets, DraftSource, FACES, MISSING_NAMED, PackKind, PackSlot, ProductKind,
    SlotKind,
};

/// A list longer than this is no answer of a gateway.
const MAX_BYTES: usize = 1024 * 1024;
const MAX_SETS: usize = 1_000;
const MAX_NAME: usize = 200;

/// The choice of sets while a table is being made.
#[derive(Clone, Debug, Default)]
pub struct SetShelf {
    products: Vec<ProductKind>,
    sets: Vec<DraftSet>,
    pick_seconds: Option<u32>,
    build_seconds: Option<u32>,
    /// The gateway lists its sets, so it knows real boosters.
    boosters: bool,
}

impl SetShelf {
    /// Where a gateway lists its sets. It asks for the session bearer.
    pub const PATH: &'static str = "/lobby/draft/sets";

    /// Fill the shelf with a gateway's answer. False, and the shelf stays as
    /// it was, when it is not one.
    pub fn answered(&mut self, bytes: &[u8]) -> bool {
        let Some(answer) = read(bytes) else {
            return false;
        };
        let known = |seconds: u32| (seconds > 0).then_some(seconds);
        *self = Self {
            products: answer.products,
            pick_seconds: known(answer.pick_seconds),
            build_seconds: known(answer.build_seconds),
            sets: answer.sets,
            boosters: true,
        };
        true
    }

    /// A gateway that drafts but answers 404 here is a build from before this
    /// list; no release up to 0.4.4 drafts at all. The only real boosters it
    /// knows are the two editions of 1994. Baylee packs of every card and
    /// cubes need no list, so the host still finds those.
    pub fn older_gateway(&mut self) {
        *self = Self {
            sets: [("FEM", "1994-11-01"), ("DRK", "1994-08-01")]
                .map(|(code, released)| edition(code, released))
                .into(),
            ..Self::default()
        };
    }

    /// The whole time of a pick, for the length of its bar. None from an
    /// older gateway.
    #[must_use]
    pub const fn pick_seconds(&self) -> Option<u32> {
        self.pick_seconds
    }

    /// The whole time to build the deck.
    #[must_use]
    pub const fn build_seconds(&self) -> Option<u32> {
        self.build_seconds
    }

    /// Whether an answer has arrived.
    #[must_use]
    pub const fn is_empty(&self) -> bool {
        self.sets.is_empty()
    }

    /// Additional products must be advertised explicitly.
    #[must_use]
    pub fn offers(&self, product: ProductKind) -> bool {
        self.products.contains(&product)
    }

    /// Whether this gateway opens the set's real boosters.
    #[must_use]
    pub fn real(&self, set: &DraftSet) -> bool {
        set.complete() && self.source(set).is_some()
    }

    /// What to send to open `set`. None for a set that is not complete and
    /// has too few cards for Baylee packs.
    #[must_use]
    pub fn source(&self, set: &DraftSet) -> Option<DraftSource> {
        if self.boosters {
            set.source()
        } else {
            edition_name(&set.code).map(|_| DraftSource::Edition {
                set: set.code.clone(),
            })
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

fn edition_name(code: &str) -> Option<&'static str> {
    DraftSource::EDITIONS
        .iter()
        .find(|(edition, _)| *edition == code)
        .map(|&(_, name)| name)
}

/// The eight cards such a gateway deals under [`DraftSource::Edition`].
fn edition(code: &str, released: &str) -> DraftSet {
    let slot = |kind, cards| PackSlot {
        kind,
        min: cards,
        max: cards,
    };
    DraftSet {
        code: code.to_owned(),
        name: edition_name(code).unwrap_or(code).to_owned(),
        released: released.to_owned(),
        kind: PackKind::Classic,
        packs: 6,
        size: 8,
        slots: vec![slot(SlotKind::Common, 6), slot(SlotKind::Uncommon, 2)],
        cards: 0,
        missing: 0,
        missing_names: Vec::new(),
        replaced: Vec::new(),
        faces: Vec::new(),
        baylee: true,
    }
}

/// Bound every text and count before one can reach the interface.
fn read(bytes: &[u8]) -> Option<DraftSets> {
    if bytes.len() > MAX_BYTES {
        return None;
    }
    let answer: DraftSets = serde_json::from_slice(bytes).ok()?;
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
            && set.faces.len() <= FACES
    };
    (answer.sets.len() <= MAX_SETS && answer.sets.iter().all(fits)).then_some(answer)
}

#[cfg(test)]
mod tests;
