//! Typed integer handles used across the whole platform.
//!
//! Rules code never touches strings; every entity is addressed by a compact,
//! copyable id. All ids are `Copy + Ord + Hash` and serialize transparently.

use serde::{Deserialize, Serialize};

macro_rules! id_type {
    ($($(#[$meta:meta])* $name:ident($inner:ty);)*) => {
        $(
            $(#[$meta])*
            #[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
            #[serde(transparent)]
            #[repr(transparent)]
            pub struct $name(pub $inner);

            impl $name {
                /// Creates the id from its raw value.
                #[inline]
                #[must_use]
                pub const fn new(value: $inner) -> Self {
                    Self(value)
                }

                /// Returns the raw value.
                #[inline]
                #[must_use]
                pub const fn get(self) -> $inner {
                    self.0
                }
            }

            impl core::fmt::Debug for $name {
                fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
                    write!(f, concat!(stringify!($name), "({})"), self.0)
                }
            }

            impl core::fmt::Display for $name {
                fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
                    write!(f, "{}", self.0)
                }
            }
        )*
    };
}

id_type! {
    /// Rules identity of a card definition (oracle-keyed, assigned by
    /// `cargo xtask ledger` over the whole card corpus).
    ///
    /// [`crate::generated::index`] names every one of them.
    CardIndex(u32);
    /// Opaque index into a game's print table (presentation-only payload).
    PrintRef(u16);
    /// Index into the separately validated rules-print table of a preset.
    RulePrintRef(u16);
    /// A watermark interned in a preset's rules metadata, never an art id.
    WatermarkId(u16);
    /// Player/seat handle within a game.
    PlayerId(u8);
    /// Handle of a registered continuous effect.
    EffectId(u32);
    /// Handle of a triggered ability instance.
    TriggerId(u32);
    /// Handle of an ability instance on the stack.
    AbilityInstanceId(u32);
    /// Subtype identifier; constants live in `crate::generated::subtypes`.
    SubtypeId(u16);
    /// Interned name handle (rules identity for "cards named X", not display).
    NameRef(u32);
    /// One exact damage-source choice; stale answers cannot choose again.
    SourceChoiceId(u64);
    /// One temporary special action granted by a resolving effect.
    GrantedActionId(u64);
}

/// One rules incarnation of an object (CR 400.7), including a remembered
/// source referred to by a waiting spell, ability or effect.
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Debug, Serialize, Deserialize)]
pub struct DamageSourceRef {
    /// Stable arena handle, which can survive changes of zone.
    pub object: ObjectId,
    /// Incarnation at the time the rules reference was captured.
    pub version: u32,
}

/// An exact rules target, retaining an object's incarnation through zone changes.
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Debug, Serialize, Deserialize)]
pub enum TargetRef {
    /// The particular object chosen, rather than a later object at its handle.
    Object(DamageSourceRef),
    /// A player whose identity does not change between zones.
    Player(PlayerId),
}

impl GrantedActionId {
    /// The roll of the planar die, a special action the rules give and no
    /// effect granted (CR 116.2i). One reserved identity at the end of the
    /// range, which the ids the engine counts out from zero never reach.
    pub const PLANAR_ROLL: Self = Self::new(u64::MAX);
}

impl PrintRef {
    /// The printing a game's table does not have.
    ///
    /// Every ordinary `PrintRef` comes from a deck entry, so the table has a
    /// row for it. A card the *rules* conjure has none — the spell Emeritus
    /// of Woe prepares is linked by the ability and sits in nobody's deck —
    /// and an index picked out of the air is not a harmless placeholder: it
    /// is some other card's art under this one's name, and a seat shown it
    /// would *earn* a printing out of an opponent's deck it has never seen.
    ///
    /// Saying "no printing" costs no new handling. Every lookup is already
    /// fallible, because a seat starts entitled only to its own deck's rows,
    /// so this reads exactly like a row that has not been earned yet.
    pub const UNKNOWN: Self = Self(u16::MAX);
}

/// One ability of one card, addressed the same way in every game.
///
/// Unlike a game object's ability instance, this carries no per-game
/// handle: it is `(which card, which ability of it)` and nothing else.
/// That is what lets a client label a stack entry ("Ondu Cleric's rally
/// trigger") and what lets a player's standing answer for an ability —
/// "always yes for this one" — be stored once by an account and replayed
/// into every future game.
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Debug, Serialize, Deserialize)]
pub struct AbilityRef {
    /// The card the ability is printed on.
    pub card: CardIndex,
    /// Index into that card's ability list.
    pub index: u32,
}

impl AbilityRef {
    /// Builds a handle.
    #[inline]
    #[must_use]
    pub const fn new(card: CardIndex, index: u32) -> Self {
        Self { card, index }
    }

    /// The card's spell ability — what an instant or sorcery does when it
    /// resolves, which is not an entry in its ability list.
    pub const SPELL: u32 = u32::MAX;
    /// The card's as-it-enters question (a shockland's "pay 2 life?").
    pub const ENTERS: u32 = u32::MAX - 1;
    /// The card's optional additional cost at cast time (kicker).
    pub const ADDITIONAL_COST: u32 = u32::MAX - 2;
    /// The card's miracle offer (CR 702.94).
    pub const MIRACLE: u32 = u32::MAX - 3;
    // `u32::MAX - 4` was a recurring upkeep payment's, until echo and a pact's
    // price went on the stack as listed abilities. Not given to anything
    // else: an account's standing answers may still name it.

    /// An ability the card does not print: one a continuous effect granted
    /// it, a keyword the engine synthesises a trigger for (prowess, ward), or
    /// a reflexive triggered ability an effect created (CR 603.12).
    ///
    /// Its own index because it used to have [`Self::SPELL`]'s. The engine
    /// puts such an ability on the stack under a raw `u32::MAX`, and
    /// `resolve::resolving_ability` turns whatever is on the stack into one
    /// of these handles — so a ward tax and the card's own spell question
    /// arrived as the same handle, and a standing "always yes" for either
    /// one answered both. They are different questions about the same card.
    pub const SYNTHETIC: u32 = u32::MAX - 5;
    /// The commander's "put it into the command zone instead?" (CR 903.9a).
    ///
    /// The odd one out among these: the others name a question the card
    /// itself raises or one an effect gave it, and this one is raised by the
    /// rules about a card that prints nothing of the sort. It is a handle
    /// here all the same, because what it addresses is what they all address
    /// — a card-scoped question a player may want answered once and for good.
    pub const COMMANDER_ZONE: u32 = u32::MAX - 6;
    /// The commander's "put it into the command zone instead of your hand
    /// or library?" (CR 903.9b).
    ///
    /// Deliberately not [`Self::COMMANDER_ZONE`], though both questions send
    /// the same card to the same zone. A commander in a graveyard is doing
    /// nothing, so "always yes" is what nearly every player means there. A
    /// commander in *hand* recasts for its printed cost — CR 903.8 taxes
    /// only casts from the command zone — so saying no to a bounce is
    /// ordinary play, and a single standing answer would have made the
    /// cheap choice for a player who only ever agreed to the free one.
    pub const COMMANDER_REPLACE: u32 = u32::MAX - 7;
    /// "If you would lose unspent mana, that mana becomes … instead", asked
    /// about where several cards say so (CR 616.1): whether this card's is
    /// the one that applies.
    pub const UNSPENT_MANA: u32 = u32::MAX - 8;
    /// Suspend's second ability, "at the beginning of your upkeep, if this
    /// card is suspended, remove a time counter from it" (CR 702.62a).
    pub const SUSPEND_COUNTDOWN: u32 = u32::MAX - 9;
    /// Suspend's third ability, "when the last time counter is removed from
    /// this card, if it's exiled, you may play it" (CR 702.62a).
    pub const SUSPEND_CAST: u32 = u32::MAX - 10;
    /// Rebound's "at the beginning of your next upkeep, you may cast this
    /// card from exile" (CR 702.88a).
    pub const REBOUND: u32 = u32::MAX - 11;

    /// The lowest reserved index. Real ability indices are positions in a
    /// card's ability list and never come close; reserving the top of the
    /// range lets card-level questions that are not abilities — a
    /// shockland's entry choice, a kicker — be addressed by the same
    /// handle, so "always yes for this card's question" works for them
    /// too.
    pub const FIRST_RESERVED: u32 = u32::MAX - 11;

    /// Whether this handle names a real entry in the card's ability list.
    #[must_use]
    pub const fn is_listed_ability(self) -> bool {
        self.index < Self::FIRST_RESERVED
    }
}

impl core::fmt::Display for AbilityRef {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        write!(f, "card {}#{}", self.card.get(), self.index)
    }
}

/// Generational arena handle for a game object: `slot:24 | generation:8`.
///
/// The generation distinguishes an object from earlier objects that occupied
/// the same arena slot (e.g. after zone changes into hidden zones).
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[serde(transparent)]
#[repr(transparent)]
pub struct ObjectId(u32);

impl ObjectId {
    /// Mask for the slot portion.
    pub const SLOT_MASK: u32 = 0x00FF_FFFF;
    /// Highest addressable arena slot (~16.7M objects per game).
    pub const MAX_SLOT: u32 = Self::SLOT_MASK;
    /// The source of a triggered ability that has none.
    ///
    /// The monarch's two inherent triggered abilities have no source
    /// (CR 726.2), but an ability on the stack names one. This handle names
    /// no object: the arena never reaches its slot, so every lookup of it
    /// answers `None`, the answer a missing source should get.
    pub const NO_SOURCE: Self = Self(u32::MAX);

    /// A triggered ability waiting to go on the stack, at `place` in the
    /// queue, as the question about its order names it (CR 603.3b).
    ///
    /// Such an ability is no object yet, and neither its source nor its
    /// card tells it from another: one Dingus Egg triggers once per land,
    /// so a question naming sources could not say which of them goes first.
    /// Like [`Self::NO_SOURCE`] this handle names no object: its slot is at
    /// the far end the arena never reaches, so every lookup of it answers
    /// `None`.
    ///
    /// # Panics
    /// When `place` is past [`Self::MAX_SLOT`], more waiting abilities than
    /// a game has objects.
    #[inline]
    #[must_use]
    pub const fn queued_trigger(place: u32) -> Self {
        Self::new(Self::MAX_SLOT - 1 - place, u8::MAX)
    }

    /// The queue place [`Self::queued_trigger`] named, `None` for any other
    /// handle.
    #[inline]
    #[must_use]
    pub const fn queued_trigger_place(self) -> Option<u32> {
        if self.generation() == u8::MAX && self.slot() < Self::MAX_SLOT {
            Some(Self::MAX_SLOT - 1 - self.slot())
        } else {
            None
        }
    }

    /// A card in a pile that lies face down, at `place` in that pile, as a
    /// question names it to a player who may not look at it (CR 700.3).
    ///
    /// A card keeps its handle across zones, so its own would tell a player
    /// who has seen it before which card it is. This one names no object, as
    /// [`Self::queued_trigger`] names none, and says only that a card is
    /// there.
    ///
    /// # Panics
    /// When `place` is past [`Self::MAX_SLOT`].
    #[inline]
    #[must_use]
    pub const fn face_down_in_pile(place: u32) -> Self {
        Self::new(Self::MAX_SLOT - 1 - place, u8::MAX - 1)
    }

    /// Whether [`Self::face_down_in_pile`] made this handle. The slots it
    /// uses are at the far end, where the arena never comes.
    #[inline]
    #[must_use]
    pub const fn is_face_down_in_pile(self) -> bool {
        self.generation() == u8::MAX - 1 && self.slot() >= Self::MAX_SLOT / 2
    }

    /// Packs a slot and a generation into one handle.
    ///
    /// # Panics
    /// When `slot` exceeds [`ObjectId::MAX_SLOT`].
    #[inline]
    #[must_use]
    pub const fn new(slot: u32, generation: u8) -> Self {
        assert!(slot <= Self::SLOT_MASK, "ObjectId slot out of range");
        Self(((generation as u32) << 24) | (slot & Self::SLOT_MASK))
    }

    /// The arena slot.
    #[inline]
    #[must_use]
    pub const fn slot(self) -> u32 {
        self.0 & Self::SLOT_MASK
    }

    /// The generation.
    #[inline]
    #[must_use]
    pub const fn generation(self) -> u8 {
        (self.0 >> 24) as u8
    }

    /// The same slot with the generation incremented (wrapping).
    #[inline]
    #[must_use]
    pub const fn bumped(self) -> Self {
        Self::new(self.slot(), self.generation().wrapping_add(1))
    }

    /// Portable reference linear scan for [`Self::position_in`].
    #[inline]
    #[must_use]
    pub const fn position_in_scalar(haystack: &[Self], needle: Self) -> Option<usize> {
        let mut i = 0;
        while i < haystack.len() {
            if haystack[i].0 == needle.0 {
                return Some(i);
            }
            i += 1;
        }
        None
    }

    /// Returns the index of the first occurrence of `needle` in `haystack`.
    ///
    /// Uses 128-bit SIMD (`aarch64` NEON, `x86_64` SSE2, `wasm32` `simd128`)
    /// to compare four [`ObjectId`]s per cycle before finishing any `< 4`
    /// remainder with the scalar loop.
    #[inline]
    #[must_use]
    pub fn position_in(haystack: &[Self], needle: Self) -> Option<usize> {
        position_in_u32_slice(haystack, needle)
    }

    /// Whether `needle` appears anywhere in `haystack`.
    #[inline]
    #[must_use]
    pub fn contained_in(haystack: &[Self], needle: Self) -> bool {
        Self::position_in(haystack, needle).is_some()
    }
}

#[inline]
fn position_in_u32_slice(haystack: &[ObjectId], needle: ObjectId) -> Option<usize> {
    #[cfg(target_arch = "aarch64")]
    {
        use core::arch::aarch64::{vceqq_u32, vdupq_n_u32, vld1q_u32, vmaxvq_u32};
        let len = haystack.len();
        let ptr = haystack.as_ptr().cast::<u32>();
        let mut i = 0;
        // SAFETY: `ObjectId` is `#[repr(transparent)]` over `u32`, so `haystack`
        // has the exact layout and alignment of `[u32]`. Each iteration reads
        // 4 `u32`s (`16` bytes) starting at `i` while `i + 4 <= len`.
        unsafe {
            let splat = vdupq_n_u32(needle.0);
            while i + 4 <= len {
                let chunk = vld1q_u32(ptr.add(i));
                if vmaxvq_u32(vceqq_u32(chunk, splat)) != 0 {
                    for lane in 0..4 {
                        if *ptr.add(i + lane) == needle.0 {
                            return Some(i + lane);
                        }
                    }
                }
                i += 4;
            }
        }
        while i < len {
            if haystack[i].0 == needle.0 {
                return Some(i);
            }
            i += 1;
        }
        None
    }
    #[cfg(all(target_arch = "x86_64", target_feature = "sse2"))]
    #[allow(clippy::cast_ptr_alignment)] // loadu/storeu explicitly accept unaligned addresses.
    {
        use core::arch::x86_64::{
            __m128i, _mm_cmpeq_epi32, _mm_loadu_si128, _mm_movemask_epi8, _mm_set1_epi32,
        };
        let len = haystack.len();
        let ptr = haystack.as_ptr().cast::<u32>();
        let mut i = 0;
        // SAFETY: `ObjectId` is `#[repr(transparent)]` over `u32`. Each iteration
        // performs an unaligned 16-byte load (`4 * u32`) in bounds while `i + 4 <= len`.
        unsafe {
            #[allow(clippy::cast_possible_wrap)]
            let splat = _mm_set1_epi32(needle.0 as i32);
            while i + 4 <= len {
                let chunk = _mm_loadu_si128(ptr.add(i).cast::<__m128i>());
                let mask = _mm_movemask_epi8(_mm_cmpeq_epi32(chunk, splat));
                if mask != 0 {
                    return Some(i + (mask.trailing_zeros() as usize >> 2));
                }
                i += 4;
            }
        }
        while i < len {
            if haystack[i].0 == needle.0 {
                return Some(i);
            }
            i += 1;
        }
        None
    }
    #[cfg(all(target_arch = "wasm32", target_feature = "simd128"))]
    #[allow(clippy::cast_ptr_alignment)] // A v128 load or store takes any address.
    {
        use core::arch::wasm32::{u32x4_eq, u32x4_splat, v128, v128_any_true, v128_load};
        let len = haystack.len();
        let ptr = haystack.as_ptr().cast::<u32>();
        let mut i = 0;
        // SAFETY: `ObjectId` is `#[repr(transparent)]` over `u32`. Each iteration
        // reads 16 bytes (`4 * u32`) in bounds while `i + 4 <= len`.
        unsafe {
            let splat = u32x4_splat(needle.0);
            while i + 4 <= len {
                let chunk = v128_load(ptr.add(i).cast::<v128>());
                if v128_any_true(u32x4_eq(chunk, splat)) {
                    for lane in 0..4 {
                        if *ptr.add(i + lane) == needle.0 {
                            return Some(i + lane);
                        }
                    }
                }
                i += 4;
            }
        }
        while i < len {
            if haystack[i].0 == needle.0 {
                return Some(i);
            }
            i += 1;
        }
        None
    }
    #[cfg(not(any(
        target_arch = "aarch64",
        all(target_arch = "x86_64", target_feature = "sse2"),
        all(target_arch = "wasm32", target_feature = "simd128")
    )))]
    {
        ObjectId::position_in_scalar(haystack, needle)
    }
}

impl core::fmt::Debug for ObjectId {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        write!(f, "ObjectId({}#{})", self.slot(), self.generation())
    }
}

impl core::fmt::Display for ObjectId {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        write!(f, "{}#{}", self.slot(), self.generation())
    }
}

/// What an attack is aimed at (CR 506.2).
///
/// A creature does not attack a *player*; it attacks a **defender**, and
/// the defending player's planeswalkers are defenders too (CR 506.2).
/// Modelling that as a plain [`PlayerId`] made planeswalkers unattackable
/// by construction, which is why this handle exists. Battles (CR 310) join
/// the enum as a third case when they arrive; every match on it is written
/// so that adding one is a compile error rather than a silent fallthrough.
///
/// It lives in `baylee-core` because both halves of the wire — the engine's
/// `PlayerAction` and the client-facing view — have to name the same thing.
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Debug, Serialize, Deserialize)]
pub enum Defender {
    /// The defending player themself.
    Player(PlayerId),
    /// A planeswalker the defending player controls.
    Planeswalker(ObjectId),
    /// A battle protected by the defending player.
    Battle(ObjectId),
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn object_id_roundtrip() {
        let id = ObjectId::new(42, 7);
        assert_eq!(id.slot(), 42);
        assert_eq!(id.generation(), 7);
        assert_eq!(id.bumped().generation(), 8);
    }

    /// Each reserved index is a different question about a card, so no two of
    /// them may be the same number.
    ///
    /// `SYNTHETIC` was `SPELL` — not by declaration, but because the engine
    /// wrote a bare `u32::MAX` into an ability object on the stack and
    /// `resolving_ability` handed that straight back as an `AbilityRef`. A
    /// standing "always yes" for a ward tax therefore also answered the card's
    /// own spell question. This test does not see what the engine writes; it
    /// checks the half that lives here — that the reserved range is a set, and
    /// that `FIRST_RESERVED` still names its floor, which is what silently
    /// stops being true when a sixth one is added.
    #[test]
    fn every_reserved_ability_index_is_its_own_question() {
        let reserved = [
            ("SPELL", AbilityRef::SPELL),
            ("ENTERS", AbilityRef::ENTERS),
            ("ADDITIONAL_COST", AbilityRef::ADDITIONAL_COST),
            ("MIRACLE", AbilityRef::MIRACLE),
            ("SYNTHETIC", AbilityRef::SYNTHETIC),
            ("COMMANDER_ZONE", AbilityRef::COMMANDER_ZONE),
            ("COMMANDER_REPLACE", AbilityRef::COMMANDER_REPLACE),
            ("UNSPENT_MANA", AbilityRef::UNSPENT_MANA),
            ("SUSPEND_COUNTDOWN", AbilityRef::SUSPEND_COUNTDOWN),
            ("SUSPEND_CAST", AbilityRef::SUSPEND_CAST),
            ("REBOUND", AbilityRef::REBOUND),
        ];
        for (i, (name, value)) in reserved.iter().enumerate() {
            for (other, other_value) in &reserved[i + 1..] {
                assert_ne!(value, other_value, "{name} and {other} are one index");
            }
            assert!(
                !AbilityRef::new(CardIndex::new(1), *value).is_listed_ability(),
                "{name} would be read as a position in the ability list"
            );
        }
        assert_eq!(
            AbilityRef::FIRST_RESERVED,
            reserved.iter().map(|(_, v)| *v).min().expect("non-empty"),
            "the floor is the lowest reserved index, or a real ability index \
             collides with one"
        );
    }
}

/// A set of seats, as a bitmask over [`PlayerId`].
///
/// Player *targets* are a set, not a list: CR 601.2c makes each target of a
/// spell distinct, so nothing is lost by dropping order and identity. What is
/// gained is size: the engine rides one of these on every game object,
/// through every `GameState` clone, which is the AI's per-ply primitive, and
/// a `SmallVec<[PlayerId; 2]>` would spend 24 bytes there on a field that is
/// empty for all but a handful of spells on the stack.
#[derive(Clone, Copy, Default, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[serde(transparent)]
#[repr(transparent)]
pub struct SeatSet(u16);

impl SeatSet {
    /// The largest seat this set can hold. A table has at most four chairs;
    /// the width is generous so the limit is never the thing that bites.
    pub const MAX_SEAT: u8 = 15;

    /// An empty set.
    #[inline]
    #[must_use]
    pub const fn new() -> Self {
        Self(0)
    }

    /// Adds a seat.
    ///
    /// # Panics
    /// If `player` is above [`Self::MAX_SEAT`]. Silently dropping a target
    /// would be a rules bug that no test could see; a game runs in its own
    /// process, so a panic here ends one game and names the cause.
    #[inline]
    pub fn insert(&mut self, player: PlayerId) {
        assert!(
            player.get() <= Self::MAX_SEAT,
            "seat {player} is beyond the {} a SeatSet holds",
            Self::MAX_SEAT
        );
        self.0 |= 1 << player.get();
    }

    /// Whether the set holds no seat.
    #[inline]
    #[must_use]
    pub const fn is_empty(self) -> bool {
        self.0 == 0
    }

    /// How many seats the set holds.
    #[inline]
    #[must_use]
    pub const fn len(self) -> usize {
        self.0.count_ones() as usize
    }

    /// Whether `player` is in the set.
    #[inline]
    #[must_use]
    pub const fn contains(self, player: PlayerId) -> bool {
        player.get() <= Self::MAX_SEAT && self.0 & (1 << player.get()) != 0
    }

    /// The seats, in seat order. Walks the set bits, because nearly every set
    /// asked is empty: a view reads two of them for every object on the table.
    pub fn iter(self) -> impl Iterator<Item = PlayerId> {
        let mut left = self.0;
        core::iter::from_fn(move || {
            if left == 0 {
                return None;
            }
            let seat = left.trailing_zeros() as u8;
            left &= left - 1;
            Some(PlayerId::new(seat))
        })
    }
}

impl FromIterator<PlayerId> for SeatSet {
    fn from_iter<I: IntoIterator<Item = PlayerId>>(iter: I) -> Self {
        let mut set = Self::new();
        for player in iter {
            set.insert(player);
        }
        set
    }
}

impl core::fmt::Debug for SeatSet {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        f.debug_set().entries(self.iter()).finish()
    }
}

#[cfg(test)]
mod seat_set_tests {
    use super::*;

    #[test]
    fn a_seat_set_is_two_bytes() {
        // The whole reason it exists rather than a `SmallVec`.
        assert_eq!(size_of::<SeatSet>(), 2);
    }

    #[test]
    fn seats_go_in_and_come_back_in_order() {
        let set: SeatSet = [PlayerId::new(3), PlayerId::new(0)].into_iter().collect();
        assert_eq!(set.len(), 2);
        assert!(!set.is_empty());
        assert!(set.contains(PlayerId::new(0)));
        assert!(!set.contains(PlayerId::new(1)));
        assert_eq!(
            set.iter().collect::<Vec<_>>(),
            vec![PlayerId::new(0), PlayerId::new(3)]
        );
    }

    /// Every set there is, against the plain reading: each seat asked in
    /// order. A seat's order decides who is asked first, so it is not a
    /// detail of the walk.
    #[test]
    fn every_set_walks_its_seats_in_order() {
        for bits in 0..=u16::MAX {
            let set = SeatSet(bits);
            let plain: Vec<PlayerId> = (0..=SeatSet::MAX_SEAT)
                .map(PlayerId::new)
                .filter(|&seat| set.contains(seat))
                .collect();
            assert_eq!(set.iter().collect::<Vec<_>>(), plain);
        }
    }

    #[test]
    fn a_seat_named_twice_is_one_target() {
        // CR 601.2c: the targets of a spell are distinct, so a set loses
        // nothing — and a caller that repeats one must not double the damage.
        let mut set = SeatSet::new();
        set.insert(PlayerId::new(2));
        set.insert(PlayerId::new(2));
        assert_eq!(set.len(), 1);
    }

    #[test]
    #[should_panic(expected = "beyond the 15")]
    fn a_seat_the_set_cannot_hold_is_loud() {
        SeatSet::new().insert(PlayerId::new(16));
    }
}

#[cfg(test)]
mod handle_tests {
    use super::*;

    #[test]
    fn a_generation_wraps_without_touching_its_slot() {
        let id = ObjectId::new(ObjectId::MAX_SLOT, 255);
        assert_eq!(id.slot(), ObjectId::MAX_SLOT);
        let next = id.bumped();
        assert_eq!(next.generation(), 0);
        assert_eq!(next.slot(), ObjectId::MAX_SLOT);
        assert_ne!(id, next, "a bumped handle is another object");
    }

    #[test]
    #[should_panic(expected = "slot out of range")]
    fn a_slot_past_the_arena_is_loud() {
        let _ = ObjectId::new(ObjectId::MAX_SLOT + 1, 0);
    }

    #[test]
    fn a_handle_prints_its_slot_and_generation_in_both_spellings() {
        let id = ObjectId::new(42, 7);
        assert_eq!(id.to_string(), "42#7");
        assert_eq!(format!("{id:?}"), "ObjectId(42#7)");
    }

    #[test]
    fn an_object_id_travels_as_one_number() {
        let id = ObjectId::new(5, 3);
        let json = serde_json::to_string(&id).unwrap();
        assert_eq!(json, ((3u32 << 24) | 5).to_string(), "transparent");
        assert_eq!(serde_json::from_str::<ObjectId>(&json).unwrap(), id);
    }

    #[test]
    fn an_ability_is_listed_only_below_the_reserved_range() {
        let card = CardIndex::new(9);
        assert!(AbilityRef::new(card, 0).is_listed_ability());
        assert!(AbilityRef::new(card, AbilityRef::FIRST_RESERVED - 1).is_listed_ability());
        for reserved in [
            AbilityRef::SPELL,
            AbilityRef::ENTERS,
            AbilityRef::FIRST_RESERVED,
            AbilityRef::COMMANDER_REPLACE,
        ] {
            assert!(!AbilityRef::new(card, reserved).is_listed_ability());
        }
        assert_eq!(AbilityRef::new(card, 2).to_string(), "card 9#2");
    }

    #[test]
    fn the_unknown_print_is_the_last_reference_a_table_can_name() {
        assert_eq!(PrintRef::UNKNOWN.get(), u16::MAX);
        assert_ne!(PrintRef::UNKNOWN, PrintRef::new(0));
    }

    #[test]
    fn object_id_position_in_matches_scalar_across_lengths_and_duplicates() {
        for len in 0..=37u32 {
            let haystack: Vec<ObjectId> = (0..len)
                .map(|i| ObjectId::new(i * 13 + 1, (i % 7) as u8))
                .collect();
            let missing = ObjectId::new(999_999, 250);
            assert_eq!(
                ObjectId::position_in(&haystack, missing),
                ObjectId::position_in_scalar(&haystack, missing)
            );
            assert!(!ObjectId::contained_in(&haystack, missing));

            for pos in 0..len as usize {
                let needle = haystack[pos];
                assert_eq!(
                    ObjectId::position_in(&haystack, needle),
                    Some(pos),
                    "len={len}, pos={pos}"
                );
                assert_eq!(
                    ObjectId::position_in(&haystack, needle),
                    ObjectId::position_in_scalar(&haystack, needle)
                );
                assert!(ObjectId::contained_in(&haystack, needle));
            }
        }

        // Duplicate entries in the same 4-lane vector must still return the lowest index.
        let dup = ObjectId::new(77, 3);
        let other = ObjectId::new(88, 4);
        for first in 0..8 {
            for second in (first + 1)..8 {
                let mut v = vec![other; 9];
                v[first] = dup;
                v[second] = dup;
                assert_eq!(
                    ObjectId::position_in(&v, dup),
                    ObjectId::position_in_scalar(&v, dup)
                );
                assert_eq!(ObjectId::position_in(&v, dup), Some(first));
            }
        }
    }
}
