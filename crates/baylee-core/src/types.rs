//! Card types, supertypes, and subtype identifiers.
//!
//! Types are compact bitsets for fast rules evaluation; subtype constants
//! are generated from Scryfall catalogs into `crate::generated::subtypes`.

use crate::ids::SubtypeId;
use serde::{Deserialize, Serialize};

/// Which side of the table an effect wants what it names on, as its rules read.
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug, Serialize, Deserialize)]
pub enum TargetSide {
    /// It hurts what it names: an opponent's is the right side.
    Harmful,
    /// It helps what it names: the chooser's own is the right side.
    Helpful,
}

mod bitmap;

/// Const-friendly string equality (`str` cannot be matched in const fn).
pub(crate) const fn str_eq(a: &str, b: &str) -> bool {
    let (a, b) = (a.as_bytes(), b.as_bytes());
    if a.len() != b.len() {
        return false;
    }
    let mut i = 0;
    while i < a.len() {
        if a[i] != b[i] {
            return false;
        }
        i += 1;
    }
    true
}

/// Bitset of card types (CR 205.2).
#[derive(Clone, Copy, PartialEq, Eq, Hash, Default, Serialize, Deserialize)]
pub struct TypeSet(u16);

impl TypeSet {
    /// No types.
    pub const EMPTY: Self = Self(0);
    /// Artifact.
    pub const ARTIFACT: Self = Self(1 << 0);
    /// Creature.
    pub const CREATURE: Self = Self(1 << 1);
    /// Enchantment.
    pub const ENCHANTMENT: Self = Self(1 << 2);
    /// Instant.
    pub const INSTANT: Self = Self(1 << 3);
    /// Kindred (formerly "Tribal").
    pub const KINDRED: Self = Self(1 << 4);
    /// Land.
    pub const LAND: Self = Self(1 << 5);
    /// Planeswalker.
    pub const PLANESWALKER: Self = Self(1 << 6);
    /// Sorcery.
    pub const SORCERY: Self = Self(1 << 7);
    /// Battle.
    pub const BATTLE: Self = Self(1 << 8);
    /// Dungeon.
    pub const DUNGEON: Self = Self(1 << 9);
    /// Plane.
    pub const PLANE: Self = Self(1 << 10);
    /// Scheme.
    pub const SCHEME: Self = Self(1 << 11);
    /// Vanguard.
    pub const VANGUARD: Self = Self(1 << 12);
    /// Phenomenon.
    pub const PHENOMENON: Self = Self(1 << 13);
    /// Conspiracy.
    pub const CONSPIRACY: Self = Self(1 << 14);
    /// Attraction (silver-bordered).
    pub const ATTRACTION: Self = Self(1 << 15);

    /// Every card type CR 205.2a lists, in stable bit order, for "choose a
    /// card type" (Serra's Emissary). Attraction is held as a bit for the
    /// silver-bordered type line, but it is an artifact type (CR 205.3g), not a
    /// card type, so it is not offered.
    pub const CARD_TYPES: [Self; 15] = [
        Self::ARTIFACT,
        Self::CREATURE,
        Self::ENCHANTMENT,
        Self::INSTANT,
        Self::KINDRED,
        Self::LAND,
        Self::PLANESWALKER,
        Self::SORCERY,
        Self::BATTLE,
        Self::DUNGEON,
        Self::PLANE,
        Self::SCHEME,
        Self::VANGUARD,
        Self::PHENOMENON,
        Self::CONSPIRACY,
    ];

    /// Parses a type word from a type line ("Artifact", "Creature", …).
    #[must_use]
    pub const fn from_word(word: &str) -> Option<Self> {
        if str_eq(word, "Artifact") {
            Some(Self::ARTIFACT)
        } else if str_eq(word, "Creature") {
            Some(Self::CREATURE)
        } else if str_eq(word, "Enchantment") {
            Some(Self::ENCHANTMENT)
        } else if str_eq(word, "Instant") {
            Some(Self::INSTANT)
        } else if str_eq(word, "Kindred") || str_eq(word, "Tribal") {
            Some(Self::KINDRED)
        } else if str_eq(word, "Land") {
            Some(Self::LAND)
        } else if str_eq(word, "Planeswalker") {
            Some(Self::PLANESWALKER)
        } else if str_eq(word, "Sorcery") {
            Some(Self::SORCERY)
        } else if str_eq(word, "Battle") {
            Some(Self::BATTLE)
        } else if str_eq(word, "Dungeon") {
            Some(Self::DUNGEON)
        } else if str_eq(word, "Plane") {
            Some(Self::PLANE)
        } else if str_eq(word, "Scheme") {
            Some(Self::SCHEME)
        } else if str_eq(word, "Vanguard") {
            Some(Self::VANGUARD)
        } else if str_eq(word, "Phenomenon") {
            Some(Self::PHENOMENON)
        } else if str_eq(word, "Conspiracy") {
            Some(Self::CONSPIRACY)
        } else if str_eq(word, "Attraction") {
            Some(Self::ATTRACTION)
        } else {
            None
        }
    }

    /// Whether the set contains the given type.
    #[inline]
    #[must_use]
    pub const fn contains(self, t: Self) -> bool {
        self.0 & t.0 != 0
    }

    /// Union.
    #[must_use]
    pub const fn union(self, other: Self) -> Self {
        Self(self.0 | other.0)
    }

    /// Intersection.
    #[must_use]
    pub const fn intersection(self, other: Self) -> Self {
        Self(self.0 & other.0)
    }

    /// Whether both sets share at least one type.
    #[inline]
    #[must_use]
    pub const fn intersects(self, other: Self) -> bool {
        self.0 & other.0 != 0
    }

    /// Difference.
    #[must_use]
    pub const fn difference(self, other: Self) -> Self {
        Self(self.0 & !other.0)
    }

    /// Whether no types are set.
    #[must_use]
    pub const fn is_empty(self) -> bool {
        self.0 == 0
    }

    /// Raw bits.
    #[must_use]
    pub const fn bits(self) -> u16 {
        self.0
    }

    /// Whether this describes a permanent type (CR 110.4).
    ///
    /// An instant or a sorcery is never one, whatever else it has become.
    /// CR 304.4 and CR 307.4 say so in as many words — such a card cannot
    /// enter the battlefield and stays where it was — and the clause is
    /// load-bearing rather than defensive, because a type-adding continuous
    /// effect reaches cards off the battlefield: Mycosynth Lattice made every
    /// instant in the game an artifact, the resolution branch in `progress`
    /// asks exactly this question, and Brainstorm went to the battlefield and
    /// stayed there. A permanent type gained is still a permanent type
    /// gained, so the answer belongs here and not at the one call site.
    #[must_use]
    pub const fn is_permanent(self) -> bool {
        !self.is_instant_or_sorcery()
            && self.intersects(
                Self::ARTIFACT
                    .union(Self::CREATURE)
                    .union(Self::ENCHANTMENT)
                    .union(Self::LAND)
                    .union(Self::PLANESWALKER)
                    .union(Self::BATTLE),
            )
    }

    /// Whether this describes a spell type (instant/sorcery/kindred spells).
    #[must_use]
    pub const fn is_instant_or_sorcery(self) -> bool {
        self.intersects(Self::INSTANT.union(Self::SORCERY))
    }

    /// The type words in the set, in the order a card prints them.
    ///
    /// Printed order is not the bit order and not alphabetical: a card reads
    /// "Artifact Creature", never "Creature Artifact", and "Land Creature"
    /// (Dryad Arbor) rather than the reverse. The order below is that printed
    /// order, so a constructed type line matches the physical card.
    pub fn words(self) -> impl Iterator<Item = &'static str> {
        const PRINTED_ORDER: [(TypeSet, &str); 16] = [
            (TypeSet::KINDRED, "Kindred"),
            (TypeSet::ENCHANTMENT, "Enchantment"),
            (TypeSet::ARTIFACT, "Artifact"),
            (TypeSet::LAND, "Land"),
            (TypeSet::CREATURE, "Creature"),
            (TypeSet::PLANESWALKER, "Planeswalker"),
            (TypeSet::BATTLE, "Battle"),
            (TypeSet::INSTANT, "Instant"),
            (TypeSet::SORCERY, "Sorcery"),
            (TypeSet::DUNGEON, "Dungeon"),
            (TypeSet::PLANE, "Plane"),
            (TypeSet::PHENOMENON, "Phenomenon"),
            (TypeSet::SCHEME, "Scheme"),
            (TypeSet::VANGUARD, "Vanguard"),
            (TypeSet::CONSPIRACY, "Conspiracy"),
            (TypeSet::ATTRACTION, "Attraction"),
        ];
        PRINTED_ORDER
            .into_iter()
            .filter(move |(t, _)| self.contains(*t))
            .map(|(_, w)| w)
    }
}

impl core::fmt::Debug for TypeSet {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        write!(f, "TypeSet({:#06x})", self.0)
    }
}

/// Bitset of supertypes (CR 205.4).
#[derive(Clone, Copy, PartialEq, Eq, Hash, Default, Serialize, Deserialize)]
pub struct SupertypeSet(u8);

impl SupertypeSet {
    /// No supertypes.
    pub const EMPTY: Self = Self(0);
    /// Basic.
    pub const BASIC: Self = Self(1 << 0);
    /// Legendary.
    pub const LEGENDARY: Self = Self(1 << 1);
    /// Snow.
    pub const SNOW: Self = Self(1 << 2);
    /// World.
    pub const WORLD: Self = Self(1 << 3);
    /// Ongoing.
    pub const ONGOING: Self = Self(1 << 4);
    /// Host.
    pub const HOST: Self = Self(1 << 5);

    /// Parses a supertype word ("Basic", "Legendary", …).
    #[must_use]
    pub const fn from_word(word: &str) -> Option<Self> {
        if str_eq(word, "Basic") {
            Some(Self::BASIC)
        } else if str_eq(word, "Legendary") {
            Some(Self::LEGENDARY)
        } else if str_eq(word, "Snow") {
            Some(Self::SNOW)
        } else if str_eq(word, "World") {
            Some(Self::WORLD)
        } else if str_eq(word, "Ongoing") {
            Some(Self::ONGOING)
        } else if str_eq(word, "Host") {
            Some(Self::HOST)
        } else {
            None
        }
    }

    /// Whether the set contains the given supertype.
    #[inline]
    #[must_use]
    pub const fn contains(self, t: Self) -> bool {
        self.0 & t.0 != 0
    }

    /// Whether both sets share at least one supertype.
    #[inline]
    #[must_use]
    pub const fn intersects(self, other: Self) -> bool {
        self.0 & other.0 != 0
    }

    /// Union.
    #[must_use]
    pub const fn union(self, other: Self) -> Self {
        Self(self.0 | other.0)
    }

    /// Difference.
    #[must_use]
    pub const fn difference(self, other: Self) -> Self {
        Self(self.0 & !other.0)
    }

    /// Whether no supertypes are set.
    #[must_use]
    pub const fn is_empty(self) -> bool {
        self.0 == 0
    }

    /// Raw bits.
    #[must_use]
    pub const fn bits(self) -> u8 {
        self.0
    }

    /// The supertype words in the set, in printed order (CR 205.4a — they
    /// come before every card type: "Legendary Snow Artifact").
    pub fn words(self) -> impl Iterator<Item = &'static str> {
        const PRINTED_ORDER: [(SupertypeSet, &str); 6] = [
            (SupertypeSet::BASIC, "Basic"),
            (SupertypeSet::LEGENDARY, "Legendary"),
            (SupertypeSet::ONGOING, "Ongoing"),
            (SupertypeSet::SNOW, "Snow"),
            (SupertypeSet::WORLD, "World"),
            (SupertypeSet::HOST, "Host"),
        ];
        PRINTED_ORDER
            .into_iter()
            .filter(move |(t, _)| self.contains(*t))
            .map(|(_, w)| w)
    }
}

impl core::fmt::Debug for SupertypeSet {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        write!(f, "SupertypeSet({:#04x})", self.0)
    }
}

/// The kind a subtype belongs to (determines which type line it may appear on).
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug, Serialize, Deserialize)]
pub enum SubtypeKind {
    /// Creature subtypes ("Elf", "Ally", …).
    Creature,
    /// Artifact subtypes ("Equipment", "Clue", …).
    Artifact,
    /// Enchantment subtypes ("Aura", "Saga", …).
    Enchantment,
    /// Land subtypes ("Forest", "Urza's", …).
    Land,
    /// Planeswalker subtypes ("Jace", "Teferi", …).
    Planeswalker,
    /// Spell subtypes ("Arcane", "Lesson", …).
    Spell,
    /// Battle subtypes ("Siege").
    ///
    /// Last, and that is load-bearing rather than tidy: ids are assigned
    /// sequentially in the order [`SubtypeCatalogs::ordered`] lists the
    /// kinds, so a kind inserted anywhere else renumbers every subtype after
    /// it — and a `SubtypeSet` is serialized onto the wire. Appending costs
    /// one id and renumbers nothing.
    Battle,
}

/// Words in a [`SubtypeSet`], and therefore how many subtypes there is room
/// for: 16 × 64 = 1024.
///
/// Doubled from 8 on 2026-09-19 (#43) while 507 of the old 512 were assigned.
/// The width is not what breaks first — a `SubtypeSet::from_slice` past the
/// end is a `const` index and so a compile error — but it had to move before
/// a set forced it, because the *renumbering* that a full table would also
/// force is silent and this one is not. Sixteen words rather than nine: the
/// cost is paid once and a second widening would cost it again.
///
/// Measured on a 25-object view (20 permanents), before against after: the
/// serialized payload 10 531 → 10 851 bytes, which is eight JSON zeros — 16
/// bytes — per object that carries a set; `Characteristics` 256 → 320 and
/// `PublicObject` 304 → 368, both one set wider; `GameObject` unchanged at
/// 272, because it holds its characteristics behind an indirection.
const SUBTYPE_WORDS: usize = 16;

/// 1024-bit subtype bitmap.
///
/// Fixed-size so "has all creature types" (changeling, Maskwood Nexus) is a
/// single `set_all` and membership tests are one bitmask operation.
#[derive(Clone, Copy, PartialEq, Eq, Hash, Default, Serialize, Deserialize)]
pub struct SubtypeSet([u64; SUBTYPE_WORDS]);

impl SubtypeSet {
    /// Words per set; [`Self::CAPACITY`] is this times 64.
    pub const WORDS: usize = SUBTYPE_WORDS;
    /// How many subtypes fit. The generated table asserts `COUNT` against it,
    /// so outgrowing the map is a compile error and never a panic.
    pub const CAPACITY: u16 = (SUBTYPE_WORDS * 64) as u16;

    /// No subtypes.
    pub const EMPTY: Self = Self([0; SUBTYPE_WORDS]);
    /// Every bit set — all [`Self::CAPACITY`] *possible* subtypes, which is
    /// more than the table assigns. "Every creature type" is
    /// [`Self::EVERY_CREATURE_TYPE`], and that is the one a card ever means.
    pub const ALL: Self = Self([u64::MAX; SUBTYPE_WORDS]);

    /// Whether the subtype is present.
    ///
    /// An id past the end answers `false` rather than panicking, and that is
    /// not defensive tidiness: a host built after this one assigns ids this
    /// build has no name for, and a client asking "is this object a Wizard"
    /// about a number it has never heard of is asking a question with a true
    /// answer.
    #[inline]
    #[must_use]
    pub const fn contains(self, id: SubtypeId) -> bool {
        if id.get() >= Self::CAPACITY {
            return false;
        }
        let word = (id.get() / 64) as usize;
        let bit = id.get() % 64;
        (self.0[word] >> bit) & 1 == 1
    }

    /// Adds a subtype.
    ///
    /// # Panics
    ///
    /// If the id is past [`Self::CAPACITY`]. Every id the engine puts in a set
    /// comes from the generated table, which is asserted against the capacity
    /// at compile time, and an id off the wire is validated against the
    /// enumeration that offered it before it ever reaches here — so this
    /// panicking is a bug in this crate and not a reachable state.
    pub const fn insert(&mut self, id: SubtypeId) {
        assert!(id.get() < Self::CAPACITY, "subtype id past the bitmap");
        let word = (id.get() / 64) as usize;
        let bit = id.get() % 64;
        self.0[word] |= 1 << bit;
    }

    /// Removes a subtype.
    ///
    /// An id past the end removes nothing, for the reason [`Self::contains`]
    /// answers `false`: it was never in the set to begin with.
    pub const fn remove(&mut self, id: SubtypeId) {
        if id.get() >= Self::CAPACITY {
            return;
        }
        let word = (id.get() / 64) as usize;
        let bit = id.get() % 64;
        self.0[word] &= !(1 << bit);
    }

    /// Adds all subtypes of `other`.
    #[inline]
    pub fn union_with(&mut self, other: Self) {
        bitmap::union_with(&mut self.0, &other.0);
    }

    /// Whether no subtype is set.
    #[inline]
    #[must_use]
    pub fn is_empty(self) -> bool {
        bitmap::is_empty(&self.0)
    }

    /// A set built from a slice of subtypes (const-friendly for codegen).
    #[must_use]
    pub const fn from_slice(ids: &[SubtypeId]) -> Self {
        let mut set = Self::EMPTY;
        let mut i = 0;
        while i < ids.len() {
            set.insert(ids[i]);
            i += 1;
        }
        set
    }

    /// Union of two sets.
    #[inline]
    #[must_use]
    pub const fn union(self, other: Self) -> Self {
        let mut out = [0u64; SUBTYPE_WORDS];
        let mut i = 0;
        while i < SUBTYPE_WORDS {
            out[i] = self.0[i] | other.0[i];
            i += 1;
        }
        Self(out)
    }

    /// Intersection of two sets.
    #[inline]
    #[must_use]
    pub const fn intersection(self, other: Self) -> Self {
        let mut out = [0u64; SUBTYPE_WORDS];
        let mut i = 0;
        while i < SUBTYPE_WORDS {
            out[i] = self.0[i] & other.0[i];
            i += 1;
        }
        Self(out)
    }

    /// The subtypes of `self` that are not in `other`.
    #[inline]
    #[must_use]
    pub const fn difference(self, other: Self) -> Self {
        let mut out = [0u64; SUBTYPE_WORDS];
        let mut i = 0;
        while i < SUBTYPE_WORDS {
            out[i] = self.0[i] & !other.0[i];
            i += 1;
        }
        Self(out)
    }

    /// Whether the two sets share at least one subtype.
    ///
    /// The first word short-circuits common creature types. The remaining
    /// words reduce with SIMD (`aarch64` NEON, `x86_64` SSE2, `wasm32`
    /// `simd128`) or branchless integer AND/OR.
    #[inline]
    #[must_use]
    pub fn intersects(self, other: Self) -> bool {
        bitmap::intersects(&self.0, &other.0)
    }

    /// Number of subtypes in the set.
    #[must_use]
    pub const fn len(self) -> u32 {
        let mut n = 0;
        let mut i = 0;
        while i < SUBTYPE_WORDS {
            n += self.0[i].count_ones();
            i += 1;
        }
        n
    }

    /// Raw 64-bit words (snapshot hashing).
    #[must_use]
    pub const fn words(&self) -> &[u64; SUBTYPE_WORDS] {
        &self.0
    }

    /// Whether every subtype in `other` is also in this set.
    #[inline]
    #[must_use]
    pub fn contains_all(self, other: Self) -> bool {
        bitmap::contains_all(&self.0, &other.0)
    }

    /// The subtypes in the set, in ascending id order.
    ///
    /// Ascending id order was also kind order (every creature type, then
    /// every artifact type, then …) while ids were one sorted range
    /// partitioned by kind. Since #43 they are **appended**, so a subtype
    /// printed after that day sits past every kind's block and ascending id
    /// order is no longer kind order. Anything building a type line asks
    /// [`kind`](crate::generated::subtypes::kind) per id — which is what the
    /// client already did, because a type line is grouped by card type rather
    /// than sorted.
    ///
    /// Iteration walks set bits rather than all [`Self::CAPACITY`] slots, so a
    /// card with two subtypes costs two steps, not a thousand.
    pub fn iter(self) -> impl Iterator<Item = SubtypeId> {
        (0..SUBTYPE_WORDS).flat_map(move |word| {
            let mut bits = self.0[word];
            core::iter::from_fn(move || {
                if bits == 0 {
                    return None;
                }
                let bit = bits.trailing_zeros();
                bits &= bits - 1;
                Some(SubtypeId::new((word as u16) * 64 + bit as u16))
            })
        })
    }

    /// The five basic land types (CR 305.6).
    ///
    /// Not a codegen range — the basics are five specific ids inside the
    /// land block, not the whole block (Desert and Gate are land types
    /// too, and Dryad Arbor does not have them).
    pub const BASIC_LANDS: Self = Self::from_slice(&[
        crate::generated::subtypes::land::PLAINS,
        crate::generated::subtypes::land::ISLAND,
        crate::generated::subtypes::land::SWAMP,
        crate::generated::subtypes::land::MOUNTAIN,
        crate::generated::subtypes::land::FOREST,
    ]);

    /// What the subtype catalog names and the rules do not (CR 205.3i,
    /// 205.3m), because no card the rules are about has it. Each keeps its id
    /// and its kind, but "every creature type" is none of them, and nobody
    /// chooses one. Mindless One is not among them: a set after the rules of
    /// November 2026 prints it, so the next ones will name it.
    pub const OUTSIDE_THE_RULES: Self = Self::from_slice(&[
        crate::generated::subtypes::land::CLOUD,
        crate::generated::subtypes::creature::AUTOMATON,
        crate::generated::subtypes::creature::BRAINIAC,
        crate::generated::subtypes::creature::CHICKEN,
        crate::generated::subtypes::creature::HEAD,
        crate::generated::subtypes::creature::NAGA,
        crate::generated::subtypes::creature::REVELER,
        crate::generated::subtypes::creature::RUKH,
        crate::generated::subtypes::creature::TEDDY,
        crate::generated::subtypes::creature::URZAN,
    ]);

    /// Every land type there is (CR 205.3i).
    pub const EVERY_LAND_TYPE: Self =
        crate::generated::subtypes::ALL_LAND_TYPES.difference(Self::OUTSIDE_THE_RULES);

    /// Every land type but the five basic ones: Desert, Gate, Urza's and the
    /// rest (CR 205.3i).
    pub const NONBASIC_LANDS: Self = Self::EVERY_LAND_TYPE.difference(Self::BASIC_LANDS);

    /// Every subtype a creature is known to print: which *kind* a subtype is.
    /// What changeling grants is [`Self::EVERY_CREATURE_TYPE`].
    pub const ALL_CREATURE: Self = crate::generated::subtypes::ALL_CREATURE_TYPES;

    /// Every creature type there is (CR 205.3m), which is what changeling
    /// grants (CR 702.73a).
    pub const EVERY_CREATURE_TYPE: Self = Self::ALL_CREATURE.difference(Self::OUTSIDE_THE_RULES);
}

impl core::fmt::Debug for SubtypeSet {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        write!(f, "SubtypeSet(..)")
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn type_words() {
        assert_eq!(TypeSet::from_word("Creature"), Some(TypeSet::CREATURE));
        assert!(TypeSet::CREATURE.is_permanent());
        assert!(!TypeSet::INSTANT.is_permanent());
        // CR 304.4 / 307.4: gaining a permanent type does not make an
        // instant one. Mycosynth Lattice is what asks.
        assert!(!TypeSet::INSTANT.union(TypeSet::ARTIFACT).is_permanent());
        assert!(!TypeSet::SORCERY.union(TypeSet::ARTIFACT).is_permanent());
        assert!(TypeSet::ARTIFACT.union(TypeSet::CREATURE).is_permanent());
        assert!(SupertypeSet::from_word("Legendary").is_some());
    }

    /// `iter` is what a client turns a projected object into a type line
    /// with, so it has to walk set bits in ascending id order and nothing
    /// else — an out-of-order or over-long iteration would misprint every
    /// type line rather than fail loudly.
    #[test]
    fn subtypes_iterate_in_ascending_id_order() {
        use crate::generated::subtypes;
        let set = SubtypeSet::from_slice(&[
            subtypes::land::FOREST,
            subtypes::creature::WIZARD,
            subtypes::creature::ALLY,
        ]);
        let ids: Vec<_> = set.iter().collect();
        assert_eq!(ids.len(), 3);
        assert!(ids.windows(2).all(|w| w[0].get() < w[1].get()));
        assert_eq!(ids[0], subtypes::creature::ALLY);
        assert_eq!(ids[2], subtypes::land::FOREST);
        assert_eq!(SubtypeSet::EMPTY.iter().count(), 0);
        assert_eq!(
            SubtypeSet::ALL_CREATURE.iter().count(),
            SubtypeSet::ALL_CREATURE.len() as usize
        );
    }

    /// Changeling grants every creature type; a client has to be able to ask
    /// "is this the all-types case" cheaply so it can collapse the type line
    /// instead of printing three hundred words.
    #[test]
    fn contains_all_recognises_the_changeling_case() {
        use crate::generated::subtypes;
        assert!(SubtypeSet::EVERY_CREATURE_TYPE.contains_all(SubtypeSet::EVERY_CREATURE_TYPE));
        assert!(
            SubtypeSet::ALL_CREATURE.contains_all(SubtypeSet::EVERY_CREATURE_TYPE),
            "what an older host sends is still all of them"
        );
        assert!(
            SubtypeSet::ALL_CREATURE
                .contains_all(SubtypeSet::from_slice(&[subtypes::creature::WIZARD]))
        );
        assert!(
            !SubtypeSet::from_slice(&[subtypes::creature::WIZARD])
                .contains_all(SubtypeSet::EVERY_CREATURE_TYPE)
        );
    }

    /// The lists of CR 205.3i and 205.3m, counted. A set that prints a new
    /// type changes the number: look it up in the rules, and a name the rules
    /// do not have goes to `OUTSIDE_THE_RULES`.
    #[test]
    fn every_type_is_a_type_of_the_rules() {
        use crate::generated::subtypes;
        assert_eq!(SubtypeSet::EVERY_LAND_TYPE.len(), 17, "CR 205.3i");
        assert_eq!(SubtypeSet::NONBASIC_LANDS.len(), 12, "CR 205.3i");
        // 367 in the rules of November 2026, and Mindless One.
        assert_eq!(SubtypeSet::EVERY_CREATURE_TYPE.len(), 368, "CR 205.3m");
        assert!(SubtypeSet::EVERY_CREATURE_TYPE.contains(subtypes::creature::MINDLESS_ONE));
        assert!(!SubtypeSet::EVERY_LAND_TYPE.contains(subtypes::land::CLOUD));
        assert!(!SubtypeSet::EVERY_CREATURE_TYPE.contains(subtypes::creature::CHICKEN));
        assert_eq!(
            SubtypeSet::OUTSIDE_THE_RULES
                .difference(subtypes::ALL_LAND_TYPES.union(SubtypeSet::ALL_CREATURE)),
            SubtypeSet::EMPTY,
            "each of them is a land or creature type of the catalog"
        );
    }

    #[test]
    fn subtype_bitmap() {
        let mut set = SubtypeSet::EMPTY;
        let id = SubtypeId::new(300);
        assert!(!set.contains(id));
        set.insert(id);
        assert!(set.contains(id));
        assert!(SubtypeSet::ALL.contains(SubtypeId::new(SubtypeSet::CAPACITY - 1)));
    }

    /// An id past the end is what a host built *after* this one sends, and
    /// the whole of #43 is that such a number must not be answered wrongly.
    /// `contains` says no, `remove` does nothing, and neither touches a word
    /// that is not there.
    #[test]
    fn an_id_past_the_bitmap_is_absent_rather_than_a_panic() {
        let mut set = SubtypeSet::ALL;
        let future = SubtypeId::new(SubtypeSet::CAPACITY);
        assert!(!set.contains(future));
        set.remove(future);
        assert_eq!(set, SubtypeSet::ALL);
        assert_eq!(SubtypeSet::CAPACITY as usize, SubtypeSet::WORDS * 64);
    }
}
