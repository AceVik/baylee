//! Game objects and their characteristics.
//!
//! Identity model: an object's [`ObjectId`] is stable for its whole
//! lifetime; zone changes bump [`GameObject::version`] (CR 400.7 — "it
//! becomes a new object"). Effects and targets that must track identity
//! record `(ObjectId, version)`; blinked permanents naturally invalidate
//! old references.

use crate::copiable_abilities::{AbilityBundle, AbilityDefs};
use crate::zone::Zone;
mod cast_history;
use baylee_cards_dsl::{CardDef, KeywordSet};
use baylee_core::color::{Color, ColorSet};
use baylee_core::ids::{CardIndex, NameRef, ObjectId, PlayerId, PrintRef, SeatSet};
use baylee_core::mana::ManaCost;
use baylee_core::types::{SubtypeSet, SupertypeSet, TypeSet};
pub use cast_history::CastHistory;
use smallvec::SmallVec;
use std::sync::Arc;

/// What kind of object this is.
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum ObjectKind {
    /// A card outside the battlefield (library, hand, graveyard, exile, command).
    Card,
    /// A card (or copy) on the stack.
    Spell,
    /// A permanent on the battlefield — card-backed or token.
    Permanent,
    /// An emblem in the command zone.
    Emblem,
    /// An activated/triggered ability on the stack.
    AbilityOnStack,
}

/// Rules identity + print identity of a card-backed object.
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct CardRef {
    /// Rules identity.
    pub index: CardIndex,
    /// Print identity (presentation-only; the engine never reads it).
    pub print: PrintRef,
}

/// The card and face whose printed ability list an object's abilities are.
///
/// Not the object's own card, and that is the whole reason it exists. A
/// copy's abilities are the copied card's (CR 707.2), and an ability on the
/// stack keeps the list its source had when it was put there (CR 113.7a),
/// so a Spark Double's ability and a Phyrexian Metamorph's dies trigger
/// are printed on some *other* card — which is the card whose sentence a
/// client has to draw.
///
/// Carried rather than recovered, because the list itself cannot say where
/// it came from. Two cards whose ability lists are byte-identical may share
/// one address — they are promoted constants, and the compiler merges
/// them. Measured 2026-09-24 over the pool's 2533 non-empty face and token
/// lists: 31 addresses shared by more than one owner in a debug build
/// (Fyndhorn Elves and Skyshroud Troopers) and 162 in release (Lotus
/// Petal and the Treasure token), so an address answers "which card" for
/// neither profile.
///
/// The engine reads none of it.
///
/// Packed into one non-zero `u32` — the card's index, three bits of face,
/// plus one — so that `Option<PrintedFace>` is four bytes. It sits on every
/// `GameObject`, and a plain `{ card, face }` pair costs twelve there once
/// the `Option` needs a tag of its own: measured, it took the object from
/// 280 to 296 B against `tests/footprint.rs`, where this takes it to 288.
/// Three bits because no card has more than eight faces; a face past that
/// is refused by [`PrintedFace::new`] rather than stored as another one.
#[derive(Clone, Copy, PartialEq, Eq, Hash)]
pub struct PrintedFace(std::num::NonZeroU32);

impl PrintedFace {
    /// The bits the face takes at the bottom of the packed value.
    const FACE_BITS: u32 = 3;

    /// The face `face` of `card`; `None` where the pair does not fit.
    #[must_use]
    pub fn new(card: CardIndex, face: u8) -> Option<Self> {
        if u32::from(face) >> Self::FACE_BITS != 0 {
            return None;
        }
        let packed = card
            .get()
            .checked_shl(Self::FACE_BITS)
            .filter(|packed| packed >> Self::FACE_BITS == card.get())?
            | u32::from(face);
        packed
            .checked_add(1)
            .and_then(std::num::NonZeroU32::new)
            .map(Self)
    }

    /// The card the list is printed on.
    #[must_use]
    pub fn card(self) -> CardIndex {
        CardIndex::new((self.0.get() - 1) >> Self::FACE_BITS)
    }

    /// Which of its faces.
    #[must_use]
    pub fn face(self) -> u8 {
        // Three bits, so the cast cannot truncate.
        #[allow(clippy::cast_possible_truncation)]
        let face = ((self.0.get() - 1) & ((1 << Self::FACE_BITS) - 1)) as u8;
        face
    }
}

impl std::fmt::Debug for PrintedFace {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("PrintedFace")
            .field("card", &self.card())
            .field("face", &self.face())
            .finish()
    }
}

/// A Room's unlocked designations (CR 709.5c), and whether it is one.
///
/// A permanent with a shared type line has two halves, each locked or
/// unlocked; nothing else has either designation. One byte says both "not a
/// Room" and "a Room with both doors locked" apart: the high bit marks a
/// Room, the low two its unlocked halves (bit 0 the left, bit 1 the right).
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug, Default)]
pub struct Doors(u8);

impl Doors {
    /// Not a Room permanent: nothing to be locked.
    pub const NONE: Self = Self(0);
    const ROOM: u8 = 0b1000_0000;

    /// A Room permanent with the halves `unlocked` names unlocked.
    #[must_use]
    pub const fn room(unlocked: u8) -> Self {
        Self(Self::ROOM | (unlocked & 0b11))
    }

    /// Whether this is a Room permanent at all.
    #[must_use]
    pub const fn is_room(self) -> bool {
        self.0 & Self::ROOM != 0
    }

    /// The unlocked halves: bit 0 the left, bit 1 the right.
    #[must_use]
    pub const fn unlocked(self) -> u8 {
        self.0 & 0b11
    }

    /// Whether `half` (0 the left, 1 the right) is unlocked.
    #[must_use]
    pub const fn is_unlocked(self, half: u8) -> bool {
        half < 2 && self.unlocked() & (1 << half) != 0
    }

    /// The byte, for a hash.
    #[must_use]
    pub const fn bits(self) -> u8 {
        self.0
    }
}

/// Compact provenance of captured rules: a card face or a registry token.
/// The top bit tags tokens; card faces use the remaining 31 bits. This keeps
/// provenance at four bytes per object instead of growing every AI search ply.
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct AbilityOrigin(std::num::NonZeroU32);

impl AbilityOrigin {
    /// Capture one known origin. Token ids retain their id-plus-one encoding.
    /// Returns `None` for card faces outside the 31-bit presentation range.
    #[must_use]
    pub fn new(printed: Option<PrintedFace>, token: Option<std::num::NonZeroU16>) -> Option<Self> {
        if let Some(face) = printed {
            return (face.0.get() < 1 << 31).then_some(Self(face.0));
        }
        token
            .and_then(|id| std::num::NonZeroU32::new((1 << 31) | u32::from(id.get())))
            .map(Self)
    }

    /// The captured card face, if this is a card's list.
    #[must_use]
    pub fn printed(self) -> Option<PrintedFace> {
        (self.0.get() < 1 << 31).then_some(PrintedFace(self.0))
    }

    /// The captured token id plus one, if this is a token's list.
    #[must_use]
    pub fn token(self) -> Option<std::num::NonZeroU16> {
        (self.0.get() >= 1 << 31)
            .then(|| {
                u16::try_from(self.0.get() & 0xffff)
                    .ok()
                    .and_then(std::num::NonZeroU16::new)
            })
            .flatten()
    }
}

/// An ability list and its primary card-face or token provenance.
/// Composed lists retain each sentence's own origin in their bundle;
/// [`AbilityList::origin`] resolves the origin of a runtime index.
///
/// One value so the list and its provenance cannot come apart: every place the engine sets a
/// list aside — a trigger waiting for the stack, an activation paying its
/// cost, a copy that has just left the battlefield — sets this aside
/// instead, and whatever it later writes onto an object carries both.
#[derive(Clone, Debug)]
pub struct AbilityList {
    /// Acquisition of this rules text; linked choices do not cross new copies.
    /// Zero denotes the object's original printed abilities.
    pub acquisition: u64,
    /// What the object can do.
    pub abilities: AbilityDefs,
    /// The primary copied face; individual composed entries may differ.
    /// `None` for a token's list and an emblem's, which no card prints.
    pub printed: Option<PrintedFace>,
    /// Registry token identity, encoded as id + 1 to occupy two bytes.
    pub token: Option<std::num::NonZeroU16>,
}

impl AbilityList {
    /// No abilities, printed nowhere — what an object that is gone has.
    pub const NONE: Self = Self {
        acquisition: 0,
        abilities: AbilityDefs::EMPTY,
        printed: None,
        token: None,
    };
}

/// Which ability an `AbilityOnStack` object represents.
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct AbilityLoc {
    /// The card the ability belongs to, when there is one.
    ///
    /// `None` for a token, a token copy and an emblem (CR 111.1, CR 114.2):
    /// none of the three has a card, and the ability came off the object's
    /// own list rather than out of a printing. It used to be
    /// `CardIndex::new(0)` there, which is not a hole but a *claim* — index
    /// 0 is a real card, and this handle leaves the engine twice, as the
    /// stack entry a client draws and as the name a player's standing
    /// answer is filed under. Every token's ability answered to the same
    /// stranger's.
    ///
    /// The engine itself reads none of it: what an ability on the stack
    /// *does* is the list captured beside it (CR 608.2, `own_abilities`).
    pub card: Option<CardIndex>,
    /// Index into `CardDef::abilities`.
    pub index: u32,
    /// The permanent/spell that produced the ability (the source).
    pub source: ObjectId,
}

/// What the ability at `index` of `abilities` may target with its first
/// instance of the word "target", `mode_index` naming a modal trigger's
/// announced mode (CR 603.3c).
///
/// One arm list for two askers: `Engine::stack_target_req`, CR 608.2b's
/// re-check, which reads the list an ability on the stack carries or its
/// source's, and a copy of an ability (CR 707.10c), which writes the answer
/// onto the copy so its new targets can be chosen against it. The
/// activated twins are both here for the reason `stack_target_req` gives.
///
/// # Panics
///
/// On a modal trigger with no announced mode: the mode is announced as the
/// ability goes on the stack (CR 603.3c), so one without it came off a push
/// site that forgot to carry it, and falling back to the first mode is how a
/// card resolves the wrong half of itself in silence.
#[must_use]
pub fn ability_target_req(
    abilities: impl Into<AbilityDefs>,
    index: u32,
    mode_index: Option<u8>,
) -> Option<baylee_cards_dsl::TargetReq> {
    use baylee_cards_dsl::AbilityDef;
    let abilities = abilities.into();
    if let Some(several) = abilities
        .get(index as usize)
        .and_then(AbilityDef::several_trigger_modes)
    {
        return crate::trigger_modes::clause(
            several,
            Some(mode_index.expect("a modal trigger on the stack has its modes")),
            0,
        );
    }
    match abilities.get(index as usize)? {
        AbilityDef::Activated { targets, .. }
        | AbilityDef::ActivatedConditional { targets, .. }
        | AbilityDef::Loyalty { targets, .. }
        | AbilityDef::Triggered { targets, .. }
        | AbilityDef::SagaChapter { targets, .. } => *targets,
        AbilityDef::ModalTriggered { modes, .. } | AbilityDef::ModalActivated { modes, .. } => {
            let idx = mode_index.expect("a modal trigger on the stack has its mode") as usize;
            modes.get(idx).and_then(|m| m.targets)
        }
        _ => None,
    }
}

/// The second target requirement of `abilities[index]` (`mode_index` for modal
/// abilities), mirroring [`ability_target_req`].
#[must_use]
pub fn ability_second_target_req(
    abilities: impl Into<AbilityDefs>,
    index: u32,
    mode_index: Option<u8>,
) -> Option<baylee_cards_dsl::TargetReq> {
    use baylee_cards_dsl::AbilityDef;
    let abilities = abilities.into();
    if let Some(several) = abilities
        .get(index as usize)
        .and_then(AbilityDef::several_trigger_modes)
    {
        return crate::trigger_modes::clause(several, mode_index, 1);
    }
    match abilities.get(index as usize)? {
        AbilityDef::Activated { second_targets, .. }
        | AbilityDef::ActivatedConditional { second_targets, .. }
        | AbilityDef::Loyalty { second_targets, .. }
        | AbilityDef::Triggered { second_targets, .. } => *second_targets,
        AbilityDef::ModalTriggered { modes, .. } | AbilityDef::ModalActivated { modes, .. } => {
            let idx = mode_index? as usize;
            modes.get(idx).and_then(|m| m.second_targets)
        }
        _ => None,
    }
}

/// The third target requirement of `abilities[index]`, mirroring
/// [`ability_second_target_req`].
#[must_use]
pub fn ability_third_target_req(
    abilities: impl Into<AbilityDefs>,
    index: u32,
    mode_index: Option<u8>,
) -> Option<baylee_cards_dsl::TargetReq> {
    use baylee_cards_dsl::AbilityDef;
    let abilities = abilities.into();
    if let Some(several) = abilities
        .get(index as usize)
        .and_then(AbilityDef::several_trigger_modes)
    {
        return crate::trigger_modes::clause(several, mode_index, 2);
    }
    match abilities.get(index as usize)? {
        AbilityDef::Activated { third_targets, .. }
        | AbilityDef::ActivatedConditional { third_targets, .. }
        | AbilityDef::Loyalty { third_targets, .. }
        | AbilityDef::Triggered { third_targets, .. } => *third_targets,
        _ => None,
    }
}

#[cfg(test)]
thread_local! {
    /// Set, a split card is its left half off the stack, as the engine read
    /// it before the split boundary: nothing combined, no face switched for
    /// a left half cast, no left half projected for a probe. The engine as it
    /// was, for `split_card_tests` and `recorded_lockstep_tests`.
    pub(crate) static SPLIT_BY_LEFT_HALF: std::cell::Cell<bool> =
        const { std::cell::Cell::new(false) };
}

/// Whether `def` is a split card this engine reads as both halves off the
/// stack (CR 709.4, `CardDef::is_split_spell_card`): every engine site that
/// treats such a card apart asks this, so the engine as it was before the
/// split boundary is one switch away in tests ([`SPLIT_BY_LEFT_HALF`]).
pub(crate) fn reads_both_halves(def: &CardDef) -> bool {
    #[cfg(test)]
    if SPLIT_BY_LEFT_HALF.with(std::cell::Cell::get) {
        return false;
    }
    def.is_split_spell_card()
}

/// Copiable values (CR 707.2): printed or token-defined characteristics.
///
/// Computed/layered characteristics are a *projection* of this base plus
/// continuous effects (M2); for M1 the projection IS the base.
#[derive(Clone, PartialEq, Debug)]
#[allow(clippy::struct_excessive_bools)] // Independent projected rules facts, not mutually exclusive states.
pub struct Characteristics {
    /// Interned name.
    pub name: NameRef,
    /// Mana cost (`ManaCost::ZERO` if none).
    pub mana_cost: ManaCost,
    /// Colors.
    pub colors: ColorSet,
    /// Types.
    pub types: TypeSet,
    /// Supertypes.
    pub supertypes: SupertypeSet,
    /// Subtypes (1024-bit bitmap; changeling = one mask OR).
    pub subtypes: SubtypeSet,
    /// Simple keywords.
    pub keywords: KeywordSet,
    /// Power (creatures).
    pub power: Option<i16>,
    /// Toughness (creatures).
    pub toughness: Option<i16>,
    /// Loyalty (planeswalkers).
    pub loyalty: Option<u16>,
    /// Printed, copiable defense; distinct from defense counters on a permanent.
    pub defense: Option<u16>,
    /// Color identity (commander rules: mana symbols in cost + rules text).
    /// Not a characteristic in the CR sense — never layer-modified.
    pub color_identity: ColorSet,
    /// Mana colors this object's abilities could produce (Exotic Orchard,
    /// Reflecting Pool). Includes basic-land-type derivation.
    pub produced_colors: ColorSet,
    /// Whether any ability could produce colorless mana.
    pub produced_colorless: bool,
    /// Whether one of this object's mana abilities makes *the chosen color*
    /// (Uncharted Haven, the Thriving cycle).
    ///
    /// A card-level fact beside two card-level fields, and it exists so that
    /// the object-level one stays honest: `GameObject::chosen_color` is set
    /// by an entry and says nothing about what the permanent does with it,
    /// so Reflecting Pool asks this before counting that colour as mana.
    pub produced_chosen: bool,
    /// The active printed face has a mana ability, including one producing no mana now.
    pub has_mana_ability: bool,
    /// Whether an effect set this land's subtype to a basic land type, so it
    /// lost every ability its rules text gives it (CR 305.7): Evil Presence
    /// makes a land a Swamp and nothing else. Never a printed value.
    ///
    /// Not [`Self::abilities_lost`]: a land set to a basic land type gains
    /// that type's mana ability (CR 305.6) and keeps every ability granted to
    /// it by another effect (CR 305.7), whatever the timestamps; only what
    /// its own text prints is gone. [`GameObject::abilities`] reads it.
    pub rules_text_lost: bool,
    /// The timestamp of the latest effect under which this object lost all
    /// its abilities (CR 613.1f), if one did; never a printed value.
    ///
    /// Not a characteristic either, and nothing a copy takes: layer 1 copies
    /// from the target's copiable values, which no layer-6 effect reaches
    /// (CR 707.2). It is what [`GameObject::abilities`] reads to answer with
    /// nothing, and the timestamp is what lets a grant applied after it
    /// still land (CR 613.7): `effects::applies_to` compares against it.
    ///
    /// A `NonZeroU32` so the `Option` is four bytes and fits the padding the
    /// three flags above leave (`tests/footprint.rs`); a timestamp is never
    /// zero, and a game four billion timestamps long saturates rather than
    /// wraps (`lost_at`).
    pub abilities_lost: Option<std::num::NonZeroU32>,
    /// The mana value, where it is not the mana cost's (CR 202.3b). A
    /// nonmodal double-faced card's back face has no mana cost of its own,
    /// and its mana value is its front face's, whether it is up on the
    /// battlefield (CR 712.6d) or was cast transformed (CR 712.6b): a
    /// Ravager of the Fells is a four, Benevolent Geist a two. A copy of such
    /// a face is 0 (`layers::copiable_values`). `None` on every other face,
    /// whose mana value is its cost's. Read it through [`Self::mana_value`],
    /// never `mana_cost.cmc()`: a disturb face keeps its disturb cost in
    /// `mana_cost`, which is what it is cast for and not its mana value.
    pub front_mana_value: Option<u8>,
    /// The number chosen for X while the object is a spell on the stack, 0
    /// everywhere else (CR 202.3e: X is that number on the stack and 0
    /// elsewhere). Written by the projection, never by a card.
    pub x_on_stack: u32,
    /// Power and toughness before layers 7c and 7d (CR 208.4b), where those
    /// changed them; `None` where they did not, and in a game no card of
    /// which asks (`PerTurn::track_base_pt`). Written by the projection, never
    /// by a card. Read it through [`Self::base_power`] and
    /// [`Self::base_toughness`].
    pub base_pt: Option<BasePt>,
}

/// A power and a toughness as layer 7b left them.
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct BasePt {
    /// The base power, if the object had a power there.
    pub power: Option<i16>,
    /// The base toughness, if the object had a toughness there.
    pub toughness: Option<i16>,
}

impl Characteristics {
    /// The base power (CR 208.4b): [`Self::base_pt`], else the power itself.
    #[must_use]
    pub fn base_power(&self) -> Option<i16> {
        self.base_pt.map_or(self.power, |base| base.power)
    }

    /// The base toughness (CR 208.4b), as [`Self::base_power`] is the power.
    #[must_use]
    pub fn base_toughness(&self) -> Option<i16> {
        self.base_pt.map_or(self.toughness, |base| base.toughness)
    }

    /// The mana value (CR 202.3): the front face's for a nonmodal
    /// double-faced card's back face ([`Self::front_mana_value`]), else the
    /// mana cost's, with X as chosen while the object is on the stack
    /// (CR 202.3e).
    #[must_use]
    pub fn mana_value(&self) -> u32 {
        match self.front_mana_value {
            Some(value) => u32::from(value),
            None if self.x_on_stack > 0 => self.mana_cost.with_x(self.x_on_stack).cmc(),
            None => self.mana_cost.cmc(),
        }
    }

    /// The timestamp [`Self::abilities_lost`] stores for an effect's, which
    /// is never zero; past `u32::MAX` it saturates, so a later effect never
    /// sorts before an earlier one.
    #[must_use]
    pub fn lost_at(timestamp: u64) -> std::num::NonZeroU32 {
        std::num::NonZeroU32::new(u32::try_from(timestamp).unwrap_or(u32::MAX))
            .unwrap_or(std::num::NonZeroU32::MIN)
    }

    /// Builds the base characteristics from a card definition face.
    #[must_use]
    #[allow(clippy::too_many_lines)] // the color scan is one flat table
    pub fn from_face(def: &CardDef, face: usize, name: NameRef) -> Self {
        let face = face.min(def.faces.len() - 1);
        let f = &def.faces[face];
        let mut subtypes = SubtypeSet::from_slice(f.subtypes);
        // CR 702.73a: changeling is a **characteristic-defining ability** —
        // "this object is every creature type" — and CR 604.3 makes a CDA
        // work in every zone, even outside the game. The layer projection
        // unions the same set (`layers::recompute_with`), but it only runs
        // over the battlefield and the stack, so a changeling *card* was
        // every creature type in play and none of them in a hand, a library
        // or a graveyard.
        //
        // Nothing read those subtypes until a reveal land did, which is why
        // this sat unnoticed: Rustic Clachan asks for a Kithkin card in
        // hand, this pool prints no Kithkin at all, and Crib Swap — which
        // *is* a Kithkin card by 702.73a — was not on the menu. The base is
        // the right place because a CDA is not a continuous effect: it is
        // part of what the object is, wherever it is.
        if def.keywords_for_face(face).contains(KeywordSet::CHANGELING) {
            subtypes = subtypes.union(SubtypeSet::ALL_CREATURE);
        }
        if def.keywords_for_face(face).contains(KeywordSet::RANGELING) {
            subtypes.union_with(baylee_core::generated::subtypes::ALL_LAND_TYPES);
        } else if def
            .keywords_for_face(face)
            .contains(KeywordSet::ALL_NONBASIC_LAND_TYPES)
        {
            subtypes.union_with(
                baylee_core::generated::subtypes::ALL_LAND_TYPES
                    .difference(SubtypeSet::BASIC_LANDS),
            );
        }
        let mut produced = ColorSet::EMPTY;
        let mut produced_colorless = false;
        let mut produced_chosen = false;
        // Basic-land-type derivation (CR 305.6).
        let land_types = [
            (baylee_core::generated::subtypes::land::PLAINS, Color::White),
            (baylee_core::generated::subtypes::land::ISLAND, Color::Blue),
            (baylee_core::generated::subtypes::land::SWAMP, Color::Black),
            (baylee_core::generated::subtypes::land::MOUNTAIN, Color::Red),
            (baylee_core::generated::subtypes::land::FOREST, Color::Green),
        ];
        for (subtype, color) in land_types {
            if subtypes.contains(subtype) {
                produced = produced.union(ColorSet::of(color));
            }
        }
        // Mana abilities on the card.
        let all_abilities = def
            .abilities
            .iter()
            .chain(def.faces.iter().flat_map(|f| f.abilities.iter()));
        for ability in all_abilities {
            if !ability.is_mana_ability() {
                continue;
            }
            // A conditional mana ability counts, and counts unconditionally.
            // CR 106.7 asks what an ability "would produce if the ability
            // were to resolve at that time", and the only thing it says to
            // ignore is whether the costs could be paid. An "activate only
            // if…" clause is not a cost — it is a restriction on
            // *beginning* the activation (CR 602.5) — so reading it as no
            // part of what 106.7 asks about is this engine's inference and
            // not a sentence of the rule. The alternative makes the answer
            // depend on the board, and the whole point of the field is that
            // it does not. So Bleachbone Verge could produce {W} whether or
            // not a Plains is on the table — and a Fellwar Stone across
            // from it was being offered {B} alone.
            let (baylee_cards_dsl::AbilityDef::Activated {
                mana_ability: true,
                effects,
                ..
            }
            | baylee_cards_dsl::AbilityDef::ActivatedConditional {
                mana_ability: true,
                effects,
                ..
            }) = ability
            else {
                continue;
            };
            let add_color = |produced: &mut ColorSet,
                             produced_colorless: &mut bool,
                             c: &baylee_core::mana::ManaColor| {
                match c {
                    baylee_core::mana::ManaColor::Colorless => *produced_colorless = true,
                    baylee_core::mana::ManaColor::White => {
                        *produced = produced.union(ColorSet::of(Color::White));
                    }
                    baylee_core::mana::ManaColor::Blue => {
                        *produced = produced.union(ColorSet::of(Color::Blue));
                    }
                    baylee_core::mana::ManaColor::Black => {
                        *produced = produced.union(ColorSet::of(Color::Black));
                    }
                    baylee_core::mana::ManaColor::Red => {
                        *produced = produced.union(ColorSet::of(Color::Red));
                    }
                    baylee_core::mana::ManaColor::Green => {
                        *produced = produced.union(ColorSet::of(Color::Green));
                    }
                }
            };
            for effect in *effects {
                let baylee_cards_dsl::Effect::AddMana { source, .. } = effect else {
                    continue;
                };
                match source {
                    baylee_cards_dsl::ManaSource::Fixed(c) => {
                        add_color(&mut produced, &mut produced_colorless, c);
                    }
                    baylee_cards_dsl::ManaSource::Choice(colors) => {
                        for c in *colors {
                            add_color(&mut produced, &mut produced_colorless, c);
                        }
                    }
                    // Command Tower: which colors depends on the command
                    // zone, so the printed card promises all five.
                    baylee_cards_dsl::ManaSource::CommanderIdentity => {
                        produced = produced.union(ColorSet::from_slice(&[
                            Color::White,
                            Color::Blue,
                            Color::Black,
                            Color::Red,
                            Color::Green,
                        ]));
                    }
                    // Reflecting Pool and Exotic Orchard produce nothing on
                    // their own: what they could produce is read *off* this
                    // very field of the other lands, so claiming all five
                    // here would let a lone Pool tap for any color and would
                    // make two Pools promise each other the rainbow.
                    baylee_cards_dsl::ManaSource::IntrinsicBasicLandTypes
                    | baylee_cards_dsl::ManaSource::ColorsAmong { .. }
                    | baylee_cards_dsl::ManaSource::ExiledWithSource
                    | baylee_cards_dsl::ManaSource::CircledColors
                    | baylee_cards_dsl::ManaSource::NotedActivationMana
                    | baylee_cards_dsl::ManaSource::LandColor { .. } => {}
                    // The chosen colour is on the *object* and this is a
                    // reading of the card, so there is nothing to put here.
                    // Only Reflecting Pool and Exotic Orchard read this
                    // field, and they read it off an object they are holding
                    // — `resolve::mana` unions the chosen colour in there,
                    // where it is knowable.
                    // The chosen colour is on the *object* and this is a
                    // reading of the card, so there is no colour to put
                    // here — only the fact that this card reads one, which
                    // is what lets Reflecting Pool ask the object for it.
                    baylee_cards_dsl::ManaSource::Chosen => produced_chosen = true,
                    baylee_cards_dsl::ManaSource::ChosenOr(colors) => {
                        produced_chosen = true;
                        for c in *colors {
                            add_color(&mut produced, &mut produced_colorless, c);
                        }
                    }
                }
            }
        }
        // CR 702.114a: the CDA supplies the colorless base in every zone;
        // later color-changing effects still apply in layer 5.
        let devoid = def.keywords_for_face(face).contains(KeywordSet::DEVOID);
        // CR 710.2: flipping a Kamigawa flip permanent replaces only its name,
        // text box, type line, power and toughness — mana cost and color stay
        // the unflipped face's, and copies of a flipped permanent copy those
        // values too (CR 707.2).
        let mana_cost = if face > 0 && f.flip && f.mana_cost == ManaCost::ZERO {
            def.faces[0].mana_cost
        } else {
            f.mana_cost
        };
        let color_indicator = if face > 0 && f.flip {
            def.faces[0].color_indicator.union(f.color_indicator)
        } else {
            f.color_indicator
        };
        Self {
            name,
            mana_cost,
            // CR 202.2e: a face with no mana cost takes its color from the
            // indicator printed on it. The union rather than an either/or,
            // because the two never coexist on a printed face and a card
            // that somehow stated both should be the sum, not one of them.
            colors: if devoid {
                ColorSet::EMPTY
            } else {
                mana_cost.colors().union(color_indicator)
            },
            types: f.types,
            supertypes: f.supertypes,
            subtypes,
            keywords: def.keywords_for_face(face),
            power: f.power,
            toughness: f.toughness,
            loyalty: f.loyalty,
            defense: f.defense,
            color_identity: def.color_identity,
            produced_colors: produced,
            produced_chosen,
            has_mana_ability: def
                .abilities_for_face(face)
                .iter()
                .any(|a| a.is_mana_ability() || a.is_triggered_mana_ability()),
            produced_colorless,
            rules_text_lost: false,
            abilities_lost: None,
            // A back face nobody may cast out of hand is a nonmodal one
            // (`xtask validate` holds the flag against Scryfall's layout):
            // its mana value is the front face's (CR 202.3b). A modal back,
            // an adventure and a split half (including aftermath, CR 709.3b)
            // are cast for their own cost and keep it.
            front_mana_value: (face > 0 && !f.castable_from_hand && !f.aftermath && !f.flip)
                .then(|| u8::try_from(def.faces[0].mana_cost.cmc()).unwrap_or(u8::MAX)),
            x_on_stack: 0,
            base_pt: None,
        }
    }

    /// The card as it is in every zone but the stack and the battlefield
    /// (CR 400.7): its front face, and for a split card whose halves are
    /// spells (`CardDef::is_split_spell_card`) both halves combined
    /// (CR 709.4). The mana cost is the two costs together, so the colours
    /// are both halves' and the mana value their sum (CR 709.4b); the card
    /// types and keywords are each half's (CR 709.4c). Fire // Ice in a hand
    /// is a blue and red instant of mana value 4.
    ///
    /// The name stays the left half's: an object here has one name, and a
    /// split card has two (CR 709.4a). A rule that asks for a name off the
    /// stack (a search for a card by name) therefore finds such a card by
    /// its left half only; where a half is cast, the stack object has that
    /// half's name (`GameState::switch_face`), which is where the names the
    /// pool's locks read are asked (Meddling Mage).
    #[must_use]
    pub fn of_card(def: &CardDef, name: NameRef) -> Self {
        let mut whole = Self::from_face(def, 0, name);
        if reads_both_halves(def) {
            let right = &def.faces[1];
            let devoid = def.keywords_for_face(0).contains(KeywordSet::DEVOID)
                || def.keywords_for_face(1).contains(KeywordSet::DEVOID);
            whole.mana_cost = whole.mana_cost.combine(&right.mana_cost);
            whole.colors = if devoid {
                ColorSet::EMPTY
            } else {
                whole
                    .mana_cost
                    .colors()
                    .union(def.faces[0].color_indicator)
                    .union(right.color_indicator)
            };
            whole.types = whole.types.union(right.types);
            whole.supertypes = whole.supertypes.union(right.supertypes);
            whole.subtypes = whole.subtypes.union(SubtypeSet::from_slice(right.subtypes));
            whole.keywords = whole.keywords.union(def.keywords_for_face(1));
        }
        whole
    }
}

/// Cached layered projection (CR 613).
///
/// The projection is stored **only when it differs from the base**. Every
/// card in a library, hand or graveyard, and every permanent on a board
/// with no continuous effect touching it, stores nothing at all — which is
/// the difference between a `GameObject` carrying one set of
/// characteristics and carrying two. At 256 bytes per [`Characteristics`]
/// that is a third of the object, on every object, paid again on every
/// state clone the AI lookahead does.
///
/// It holds no generation: whether a projection is current is the state's
/// question (`GameState::characteristics_generation`, one compare for the
/// whole board), and a stamp per object that nothing read was eight bytes on
/// every object and a write to every projected object on every refresh,
/// which made each refresh copy the arena chunks a checkpoint shared.
#[derive(Clone, Debug, Default)]
pub struct CachedChar {
    /// The projection, when it differs from the base.
    value: Option<Box<Characteristics>>,
}

impl CachedChar {
    /// The cached projection, if one is stored.
    #[must_use]
    pub fn value(&self) -> Option<&Characteristics> {
        self.value.as_deref()
    }

    /// Drops the projection: the base is authoritative again.
    ///
    /// Called for objects the layer pass found nothing to change, and on
    /// every zone change — a permanent that dies is a new object (CR
    /// 400.7) and must not carry the anthem it was standing under into
    /// the graveyard.
    pub fn clear(&mut self) {
        self.value = None;
    }

    /// Whether nothing is stored: the base is the projection.
    #[must_use]
    pub fn is_clear(&self) -> bool {
        self.value.is_none()
    }

    /// Whether [`Self::store`] of this projection would leave the cache as
    /// it is. The refresh asks before it writes, so an object whose
    /// projection did not move is not written, and its arena chunk stays
    /// shared with the answer's checkpoint.
    #[must_use]
    pub fn holds(&self, characteristics: &Characteristics, base: &Characteristics) -> bool {
        match self.value.as_deref() {
            // A stored projection the base has since caught up with is
            // released by a store, so it is not "held".
            Some(stored) => stored == characteristics && characteristics != base,
            None => characteristics == base,
        }
    }

    /// Stores a projection, reusing the allocation when one is already
    /// held and releasing it when the projection collapsed onto the base.
    ///
    /// The projected *controller* is not cached: the refresh writes it
    /// straight to [`GameObject::controller`], so there is one answer to
    /// "who controls this" rather than a cached second one.
    pub fn store(&mut self, characteristics: Characteristics, base: &Characteristics) {
        if characteristics == *base {
            self.value = None;
            return;
        }
        match &mut self.value {
            Some(slot) => **slot = characteristics,
            None => self.value = Some(Box::new(characteristics)),
        }
    }
}

pub use baylee_cards_dsl::CounterKind;

/// Counters on an object.
#[derive(Clone, PartialEq, Eq, Hash, Debug, Default)]
pub struct Counters(SmallVec<[(CounterKind, u16); 4]>);

impl Counters {
    /// Amount of a counter kind.
    #[must_use]
    pub fn get(&self, kind: CounterKind) -> u16 {
        self.0
            .iter()
            .find(|(k, _)| *k == kind)
            .map_or(0, |(_, n)| *n)
    }

    /// Adds counters, returning the new total.
    pub fn add(&mut self, kind: CounterKind, n: u16) -> u16 {
        if n == 0 {
            return self.get(kind);
        }
        if let Some(entry) = self.0.iter_mut().find(|(k, _)| *k == kind) {
            entry.1 = entry.1.saturating_add(n);
            entry.1
        } else {
            self.0.push((kind, n));
            n
        }
    }

    /// Sets the amount directly.
    pub fn set(&mut self, kind: CounterKind, n: u16) {
        if n == 0 {
            self.0.retain(|(k, _)| *k != kind);
        } else if let Some(entry) = self.0.iter_mut().find(|(k, _)| *k == kind) {
            entry.1 = n;
        } else {
            self.0.push((kind, n));
        }
    }

    /// Whether no counters are present.
    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.0.is_empty()
    }

    /// Iterates all counter entries.
    pub fn iter(&self) -> impl Iterator<Item = (CounterKind, u16)> + '_ {
        self.0.iter().copied()
    }

    pub(crate) fn count(&self, kind: Option<CounterKind>) -> u32 {
        kind.map_or_else(
            || {
                self.iter()
                    .map(|(_, n)| u32::from(n))
                    .fold(0, u32::saturating_add)
            },
            |kind| u32::from(self.get(kind)),
        )
    }
}

/// Status bits of an object (CR 110.5; phasing per CR 702.26).
#[derive(Clone, Copy, PartialEq, Eq, Hash, Default, Debug)]
pub struct Status(u8);

impl Status {
    /// No status.
    pub const NONE: Self = Self(0);
    /// Tapped.
    pub const TAPPED: Self = Self(1);
    /// Face down (morph, manifest, …).
    pub const FACE_DOWN: Self = Self(2);
    /// Phased out (treated as though it doesn't exist, CR 702.26).
    pub const PHASED_OUT: Self = Self(4);
    /// Flipped (flip cards).
    pub const FLIPPED: Self = Self(8);
    /// Beside [`Self::PHASED_OUT`]: phased out *indirectly*, with the
    /// permanent it is attached to (CR 702.26g), so it phases in with that
    /// permanent and never by itself. Not a status of CR 110.5, which has
    /// four; the view leaves it out ([`Self::public`]).
    pub const PHASED_OUT_INDIRECTLY: Self = Self(16);
    /// Historical bookkeeping, not a status of CR 110.5: this exact
    /// incarnation was present and untapped when the current turn began.
    /// Reset on departure and every turn boundary, hidden from the wire.
    #[doc(hidden)]
    pub const UNTAPPED_AT_TURN_START: Self = Self(32);
    /// Native inventory bookkeeping, never a public permanent status. Only the
    /// owning seat may inspect this command-zone emblem's unspent charges.
    pub const PRIVATE_INVENTORY: Self = Self(64);

    /// Whether all bits of `other` are set.
    #[must_use]
    pub const fn contains(self, other: Self) -> bool {
        self.0 & other.0 == other.0
    }

    /// Sets bits.
    pub const fn insert(&mut self, other: Self) {
        self.0 |= other.0;
    }

    /// Clears bits.
    pub const fn remove(&mut self, other: Self) {
        self.0 &= !other.0;
    }

    /// Raw bits.
    #[must_use]
    pub const fn bits(self) -> u8 {
        self.0
    }

    /// The four statuses of CR 110.5, which is what a player is shown: how
    /// a permanent phased out is the engine's bookkeeping for when it phases
    /// in, and "phased out" says all a player can see of it.
    #[must_use]
    pub const fn public(self) -> Self {
        Self(self.0 & (Self::TAPPED.0 | Self::FACE_DOWN.0 | Self::PHASED_OUT.0 | Self::FLIPPED.0))
    }
}

/// Typed payload attached to cards in exile (or similar) by effects.
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum Rider {
    /// One exact exiled incarnation remembered by a delayed return on the stack.
    DelayedReturnObject(baylee_core::ids::DamageSourceRef),
    /// The creature a triggered ability on the stack is about besides its
    /// event object (`PendingTrigger::event_subject`): Infinite Authority's
    /// "the first creature".
    EventSubject(baylee_core::ids::DamageSourceRef),
    /// Face-down cast whose resolved permanent turns face up before tap/damage.
    Masked,
    /// Incarnation of the graveyard card whose printed ability triggered.
    TriggerSourceVersion(u32),
    /// Source incarnation captured when its ability went on the stack.
    AbilitySourceVersion(u32),
    /// A granted activated ability whose synthetic body has no printed ability index.
    GrantedActivated,
    /// The graveyard incarnation of an Aura whose ability triggered on its
    /// host leaving the battlefield, where the Aura went at the same time or
    /// by a state-based action (CR 400.7f): the object "this card" still
    /// finds (Puppet Master). Recorded as the trigger is put on the stack,
    /// before anything else can have moved the Aura.
    SourceAuraSuccessor(u32),
    /// The attachment the ability's source had when it left or phased out.
    /// Paired with `SourceAttachmentVersion`: separate eight-byte riders
    /// preserve the full identity without growing every object's inline list.
    SourceAttachmentLki(ObjectId),
    /// Incarnation of `SourceAttachmentLki`, preventing a returning creature
    /// from receiving damage meant for its previous battlefield incarnation.
    SourceAttachmentVersion(u32),
    /// A phased-out attachment's host left. It phases in unattached even
    /// if a later incarnation of the same host handle has returned.
    AttachmentHostLeft,
    /// Incarnation and last known power of a trigger's event object.
    EventObjectIdentity(u32, i16),
    /// Exact stack ability whose activation caused this trigger.
    EventAbility(baylee_core::ids::DamageSourceRef),
    /// Mana value captured from the triggering spell, with its announced X.
    EventManaValue(u32),
    /// One returned creature linked to this acquisition of a printed ability.
    ReanimatedCreature {
        /// Returned battlefield incarnation.
        creature: baylee_core::ids::DamageSourceRef,
        /// Exact rules family performing the return.
        acquisition: u64,
    },
    /// The source incarnation captured by a linked-counter ability.
    CounterSourceVersion(u32),
    /// Exiled by another object, which finds it again as a card "exiled
    /// with" it (CR 607.2a): Skyclave Apparition, Safe Haven, and the two
    /// "until" exiles.
    Linked {
        /// The host object this card is linked to.
        host: ObjectId,
        /// The event that returns it, when the exile named one (CR 610.3).
        until: Option<LinkUntil>,
    },
    /// Phased out until `host` leaves the battlefield (Oubliette, CR 610.4):
    /// does not phase in during its controller's untap step, and phases in
    /// immediately as `host` leaves (tapped when `tap_on_phase_in` is set).
    PhasedOutUntilHostLeaves {
        /// The permanent whose departure ends the phasing-out.
        host: ObjectId,
        /// Whether to tap the permanent as it phases in this way.
        tap_on_phase_in: bool,
    },
    /// Token created by a specific permanent incarnation (Tetravus's
    /// "tokens created with this creature").
    CreatedBy(baylee_core::ids::DamageSourceRef),
    /// Exiled **with** another object (CR 406.6, 607.2a): what
    /// `Effect::ExileTargetsWithSource` marks and `PtCount::ExiledWithThis`
    /// counts. Not [`Rider::Linked`], which an "until" exile is released by.
    /// The host's version is kept because a host that left and came back
    /// is a new object (CR 400.7), and nothing was exiled with that one.
    ExiledWith {
        /// The object the card was exiled with.
        host: ObjectId,
        /// Its version at the time, in sixteen bits ([`Rider::version_of`]).
        version: u16,
    },
    /// Rebound: cast from hand, may be cast again at the next upkeep.
    Rebound,
    /// On an adventure; this player may play its non-Adventure face from exile.
    Adventure(PlayerId),
    /// This incarnation was foretold on the given turn. In exile it grants
    /// the later-turn alternative cost; on the stack it answers "was foretold".
    Foretold {
        /// Turn on which this exact incarnation entered exile by foretell.
        turn: u32,
    },
    /// Plotted (castable without paying as a sorcery).
    Plotted,
    /// Suspended (time counters tick down at upkeep; cast for free at zero).
    Suspend,
    /// Cast via flashback: exile instead of the graveyard on resolution
    /// (CR 702.34).
    Flashback,
    /// A spell whose face prints "if this would be put into a graveyard from
    /// anywhere, exile it instead" (a disturb back,
    /// `ReplacementRule::ExileSelfInsteadOfGraveyard`): the stack's half of
    /// that rule, read only while the object is on the stack and set or
    /// cleared by every cast. On the battlefield the registered rule takes
    /// over.
    ExileInsteadOfGraveyard,
    /// Can't be countered (Cavern of Souls mana rider).
    Uncounterable,
    /// Additional entry counters carried from paid mana through resolution.
    EntryP1P1(u32),
    /// The Tomb's cast permission: this spell enters with a finality counter.
    EntryFinality,
    /// The permanent has the prepared marker (Emeritus of Woe & co.).
    Prepared,
    /// Saddled until cleanup or departure (CR 702.171b); not copiable.
    Saddled,
    /// This copy has only the indicated prepare spell's characteristics.
    PrepareSpellFace(u8),
    /// May be played from exile by the given player, spending mana of
    /// any color (Opposition Agent's search takeover).
    PlayableFromExileFor(PlayerId),
    /// This object is a copy of a spell, and ceases to exist as soon as it
    /// is anywhere but the stack or the battlefield (CR 704.5e).
    ///
    /// It cannot be read off the object itself. A copy carries the copied
    /// card so that [`crate::engine::Engine::resolve_stack_top`] can find
    /// the spell's effects, which makes it indistinguishable from the card
    /// it was copied from — and a token is the opposite thing, card-less
    /// and swept up by CR 704.5d.
    SpellCopy,
    /// This stack ability was copied rather than activated or triggered.
    AbilityCopy,
    /// Cast for its dash cost (CR 702.109a): the spell, and the permanent
    /// it becomes, which has haste while this is on it. Written by every
    /// cast, set or cleared, and given up by every zone change but the one
    /// from the stack to the battlefield (`GameState::move_object`).
    Dashed,
    /// "That player": the player the triggering event was about, on a
    /// triggered ability put on the stack for one — who drew (Sheoldred,
    /// the Apocalypse), who cast (Rhystic Study), who was dealt the damage
    /// (Ragavan, Nimble Pilferer) — read by `PlayerRel::EventPlayer` and
    /// its damage spelling `PlayerRel::DamagedPlayer`. A rider and not a
    /// field because `GameObject` had no byte to spare for it
    /// (`tests/footprint.rs`), and a triggered ability carries no other.
    EventPlayer(PlayerId),
    /// Full damage amount captured by a triggered ability. Sparse because
    /// only damage-triggered stack objects need this 32-bit value.
    EventAmount(u32),
    /// Event-time controller and toughness of a permanent that departed, tapped, or untapped.
    EventDeparture(PlayerId, i16),
    /// Opponent chosen as this permanent entered; not a target. Stored in
    /// the sparse rider list to preserve the per-object size budget.
    ChosenOpponent(PlayerId),
    /// Noncopiable protector designation, retained through type and copy changes.
    BattleProtector(PlayerId),
    /// Cast from a graveyard with escape (CR 702.138b): the spell, and the
    /// permanent it becomes, "escaped". Kept and given up as
    /// [`Rider::Dashed`] is.
    Escaped,
    /// This printed exhaust ability was activated on this incarnation.
    ExhaustedAbility(u32),
    /// Count sacrificed as this particular incarnation entered.
    EntrySacrifices(u32),
    /// The second basic land type chosen for this permanent incarnation.
    SecondChosenSubtype(baylee_core::ids::SubtypeId),
    /// The card type chosen as this permanent incarnation entered (Serra's
    /// Emissary, CR 205.2a), read by `Filter::OfSourceChosenCardType`. A
    /// rider rather than a field: one card in the pool chooses one, and a
    /// field cost every object eight bytes (`tests/footprint.rs`).
    ChosenCardType(baylee_core::types::TypeSet),
    /// Last number chosen for this permanent incarnation (not a copiable value).
    ChosenNumber {
        /// Linked ability acquisition that owns this value.
        acquisition: u64,
        /// Chosen bounded integer.
        number: u8,
    },
    /// Name remembered by one acquisition of this permanent's linked abilities.
    ChosenName {
        /// Rules acquisition making the choice (CR 607.5).
        acquisition: u64,
        /// Displayable Oracle face.
        printed: PrintedFace,
        /// Interned rules name.
        name: baylee_core::ids::NameRef,
    },
    /// Current copied rules acquisition, sparse so ordinary objects stay small.
    RulesAcquisition(u64),
    /// Sparse fast-path marker: this incarnation has granted hideaway inspection rights.
    HideawayHost(u32),
    /// Exile owned by one acquisition of a source's linked abilities (CR 607.5).
    LinkedExile {
        /// Exact permanent incarnation that exiled this card.
        source: baylee_core::ids::DamageSourceRef,
        /// Ability acquisition captured by the resolving instruction.
        acquisition: u64,
    },
    /// Private inspection rights persist until this card leaves exile (CR 406.3).
    ExileVisibility {
        /// Players who have received permission to look.
        seen: baylee_core::ids::SeatSet,
        /// Hideaway also grants permission to the source's current controller.
        follow_source: bool,
    },
    /// Mana types paid for one linked ability activation, and the last card
    /// that activation exiled. The note belongs to this permanent incarnation.
    ActivationManaNote {
        /// Rules acquisition shared by the linked abilities (CR 607.5).
        acquisition: u64,
        /// Actual mana paid, indexed by `ManaColor::index`, not merely X.
        mana_types: [u32; 6],
        /// The exact last exile, retained even if that card later leaves exile.
        last_exile: Option<baylee_core::ids::DamageSourceRef>,
    },
    /// Copy entry replacement already considered before this incarnation arrived.
    EntryCopyApplied,
    /// Orientation replacements were already applied before this arrival.
    EntryTappingApplied,
    /// Returned to its owner's hand by Firestorm Phoenix's death replacement:
    /// revealed in that hand and unplayable until its owner's next turn.
    RevealedInHandCantPlayUntilTurn,
    /// Counter kind and count noted on a creature exiled by Tawnos's Coffin.
    NotedCounter(CounterKind, u16),
    /// Cast for its mutate cost (CR 702.140a), targeting a non-Human creature
    /// its owner owns to merge with on resolution.
    Mutating,
    /// Additional physical card merged into this permanent via Mutate or Meld
    /// (CR 713.8a, CR 731.3), which moves to the same zone when this
    /// permanent leaves the battlefield.
    MergedComponent(ObjectId),
    /// Top component of a merged permanent; the root retains its physical card.
    MergedTop(ObjectId),
    /// A component is inside this permanent, not independently in the command zone.
    MergedInto(ObjectId),
    /// Token status of the top component, independent of the root's physical card.
    MergedToken(bool),
    /// A spell whose buyback cost was paid (CR 702.27a): it goes to its
    /// owner's hand instead of the graveyard as it resolves. Written by the
    /// cast, read by `Engine::finalize_spell` alone, and gone the moment the
    /// object leaves the stack, by whatever door (CR 400.7).
    Buyback,
    /// Exact incarnation of the permanent whose continuous effect granted
    /// this activated ability, for costs and damage that name the grantor.
    /// Appended to preserve the derived replay identity of existing riders.
    GrantedSource(baylee_core::ids::DamageSourceRef),
    /// Bitmask of which `FaceDef::additional_costs[i]` kicker costs were paid
    /// for this spell (bit `i`), carried onto the permanent it becomes
    /// (CR 702.33f, CR 400.7d). Stored only when a face has more than one
    /// kicker cost and at least one was paid, keeping single-kicker objects
    /// unchanged. Appended to preserve derived replay identities.
    KickedMask(u8),
    /// Intervening-`if` condition carried on a synthetic triggered ability on
    /// the stack (reflexive or delayed triggers, CR 603.4, CR 603.7, CR 603.12).
    SyntheticCondition(&'static baylee_cards_dsl::Condition),
    /// Cast bestowed (CR 702.103b): makes this spell on the stack and the
    /// permanent it becomes an Aura enchantment with enchant creature (not a
    /// creature) in layer 4 until its target is illegal on resolution
    /// (CR 702.103e) or it becomes unattached on the battlefield (CR 702.103f–g).
    Bestowed,
    /// Encore token requirement (CR 702.141a): attacks this opponent this turn if able.
    MustAttackPlayerThisTurn(PlayerId),
    /// Per-combat player attack requirement (`CR 508.1d`: *Ruhan of the Fomori*,
    /// *Knight Rampager*, *Raving Dead*): attacks this player this combat if able.
    MustAttackPlayerThisCombat(PlayerId),
    /// Creature spell cast via suspend (CR 702.62a): gains haste until this
    /// caster loses control of the spell or the permanent it becomes.
    SuspendHaste(PlayerId),
    /// Cast for its blitz cost (CR 702.152a): the permanent it becomes has
    /// haste, draws a card when it dies, and is sacrificed at the next end step.
    Blitzed,
    /// Bargained as an additional cost when cast (CR 702.166b): tracked on the
    /// spell and on the permanent it becomes until leaving the battlefield.
    Bargained,
    /// Defender (and optional planeswalker/battle incarnation) the creature
    /// returned to pay `CostPart::ReturnUnblockedAttacker` was attacking
    /// (ninjutsu, CR 702.49c). Appended to preserve replay identities.
    NinjutsuDefender(baylee_core::ids::Defender, Option<u32>),
    /// Player this Aura is attached to ("enchant player" / Curses, CR 303.4b).
    /// Stored sparsely in `riders` so `GameObject` stays within 296B.
    AttachedToPlayer(PlayerId),
    /// Enchanted player captured on waiting stack abilities when a player-attached
    /// Aura leaves the battlefield or phases out (CR 113.7a, CR 608.2h).
    SourceAttachmentPlayerLki(PlayerId),
    /// Squad payments made when casting this spell (CR 702.157a): creates this
    /// many token copies when the permanent enters the battlefield.
    SquadPaid(u8),
    /// Offspring paid when casting this spell (CR 702.175a): creates a 1/1
    /// token copy when the permanent enters the battlefield.
    OffspringPaid,
    /// Split spell cast fused from hand (CR 702.102a–d): carries combined
    /// characteristics on the stack and resolves left half then right half.
    Fused,
    /// Face-down permanent manifested onto the battlefield (CR 701.40a–g):
    /// has no Ward and may be turned face up for its front creature mana cost.
    Manifested,
    /// Turn number on which this exiled incarnation became plotted (CR 702.170a,
    /// CR 702.170d): castable without paying its mana cost only on a later turn.
    PlottedOnTurn(u32),
    /// Casualty additional cost was paid when casting this spell (CR 702.153a):
    /// triggers the cast trigger copying this spell once.
    CasualtyPaid,
    /// Permanent has the renowned designation until it leaves the battlefield
    /// (CR 702.112b; neither an ability nor a copiable value). Appended to
    /// preserve replay identities.
    Renowned,
    /// Soulbond pairing partner and its battlefield incarnation version (CR 702.95b).
    /// Stored reciprocally on both paired creatures while both remain creatures
    /// on the battlefield under the same player's control (CR 702.95e).
    PairedWith(ObjectId, u32),
    /// Impending alternative cost was paid when casting this spell (CR 702.176a):
    /// enters with N time counters, is not a creature while it has a time
    /// counter, and removes one time counter at each of your end steps.
    ImpendingPaid,
    /// Gift additional cost was promised to this opponent when casting this
    /// spell (CR 702.174a, CR 702.174k).
    GiftPromisedTo(PlayerId),
    /// Face index (`0` front, `1` back) shown by a double-faced token when
    /// this activated or triggered ability was put on the stack (`CR 701.27g`).
    /// Appended to preserve replay identities.
    AbilitySourceFace(u8),
    /// Exiled material card reference paid for a craft activation
    /// (`CostPart::CraftMaterials`, `CR 702.167a–c`), linked to the returned
    /// transformed permanent by `Effect::ReturnCraftedTransformed`. Appended to
    /// preserve replay identities.
    CraftMaterial(baylee_core::ids::DamageSourceRef),
    /// Spell cast for its warp cost (CR 702.185a), carried onto the permanent
    /// it becomes on resolving from the stack. Appended to preserve replay
    /// identities.
    WarpedSpell,
    /// Card exiled by a warp delayed trigger on `turn` (CR 702.185a–b): its
    /// owner may cast it from exile on any turn after `turn` for as long as it
    /// remains exiled. Appended to preserve replay identities.
    WarpedInExile(u32),
    /// Units of snow mana (mana produced by snow sources, CR 107.4h) spent to
    /// cast the spell that became this permanent or triggered this ability
    /// (CR 400.7d, CR 608.2h). Appended to preserve replay identities.
    SnowManaSpent(u32),
    /// Permanent has the monstrous designation until it leaves the battlefield
    /// (CR 701.37b; neither an ability nor a copiable value).
    Monstrous,
    /// Permanent has the suspected designation until it leaves the battlefield
    /// or becomes unsuspected (CR 701.60a–b; neither an ability nor a copiable
    /// value).
    Suspected,
    /// Permanent gained haste indefinitely from declining Riot's +1/+1 counter
    /// as it entered the battlefield (CR 702.136a).
    RiotHaste,
    /// Revealed from its owner's opening hand for a pre-game action until the
    /// first turn begins (`CR 103.6b`, *Chancellor* cycle / *Sphinx of Foresight*).
    RevealedFromOpeningHand,
    /// Spell cast for its sneak cost (CR 702.190a–b), entering tapped and
    /// attacking the defender stored in [`Self::NinjutsuDefender`] when it
    /// resolves as a permanent spell. Appended to preserve replay identities.
    Sneaked,
    /// Card face spliced onto this spell in chosen splice order (CR 702.47a–e).
    /// Appended to preserve replay identities.
    Spliced {
        /// Catalog index of the revealed splice card.
        card: baylee_core::ids::CardIndex,
        /// Face index on `card`.
        face: u8,
    },
    /// Spell cast for its awaken cost with `N` +1/+1 counters (CR 702.113a).
    /// Appended to preserve replay identities.
    Awakened(u16),
    /// Number of conspire instances paid when casting this spell (CR 702.78a–b).
    /// Appended to preserve replay identities.
    ConspirePaid(u8),
    /// Exiled instant or sorcery card encoded via cipher onto exact permanent
    /// incarnation `(host, version)` (CR 702.99b–c). Appended to preserve
    /// replay identities.
    CipherEncodedOn {
        /// Encoded permanent handle on the battlefield.
        host: ObjectId,
        /// Exact battlefield version of `host` when encoded.
        version: u32,
    },
    /// Exiled permanent card championed by exact permanent incarnation
    /// `(host, version)` (CR 702.72a–b). Appended to preserve replay identities.
    ChampionedBy {
        /// Championing permanent handle.
        host: ObjectId,
        /// Exact battlefield version of `host`.
        version: u32,
    },
    /// Tribute was paid by the chosen opponent as this permanent entered the
    /// battlefield (CR 702.104a–b). Appended to preserve replay identities.
    TributePaid,
    /// Class level designation above the default of one (CR 717.2b, 717.2d).
    ClassLevel(u8),
    /// Packed per-mode multiplicities (`4` bits per mode `0..8`) for a modal
    /// spell cast with `can_repeat_modes: true` (`CR 700.2d`). Appended to
    /// preserve replay identities.
    RepeatedModes(u32),
    /// Exact object incarnation bound into `SubjectContext::found` when a
    /// triggered ability resolves (e.g. all matching attackers toward an
    /// attacked defender for `Trigger::AttackersDeclaredAtTarget`). Appended
    /// to preserve replay identities.
    EventFoundObject(baylee_core::ids::DamageSourceRef),
    /// Non-kicker [`baylee_cards_dsl::FaceRare::optional_cost`] paid as an
    /// additional cost when cast (`CR 118.8b`), preserved onto the permanent it
    /// becomes (`CR 400.7d`) and onto spell copies (`CR 707.10`). Appended to
    /// preserve replay identities.
    OptionalCostPaid,
    /// Per-incarnation bitmask of `ActivationLimit::OncePerPermanent` abilities
    /// already activated (`word * 64 + bit` = ability index, `CR 400.7`;
    /// Power-up & non-Exhaust once-per-permanent activations). Cleared on every
    /// zone change. Appended to preserve replay identities.
    OncePerPermanentUsedMask {
        /// 64-bit word index (`ability_index / 64`).
        word: u16,
        /// Bitmask of activated abilities in this 64-ability block.
        mask: u64,
    },
    /// Units of mana of each [`baylee_core::mana::ManaColor`] (`ManaColor::index()`)
    /// spent to cast the spell that became this permanent or triggered this
    /// ability (`CR 601.2h`, `CR 400.7d`). Appended to preserve replay identities.
    ManaTypesSpent([u16; 6]),
    /// Number of creatures tapped to pay this spell's cost via convoke
    /// (`CR 702.51a`, `CR 400.7d`). Appended to preserve replay identities.
    ConvokedCount(u16),
    /// Total mana spent to cast the spell that caused this triggered ability
    /// (`CR 601.2h`, `CR 608.2h`). Appended to preserve replay identities.
    EventManaSpent(u32),
    /// Card exiled while paying a spell's cost (`CR 607.2a`, `CR 400.7d`),
    /// re-linked to the permanent incarnation when a permanent spell resolves
    /// (*Fear of Abduction*, *Gorex, the Tombshell*, *Redemptor Dreadnought*).
    /// Appended to preserve replay identities.
    SpellCostExile(baylee_core::ids::DamageSourceRef),
    /// Cast-time snapshot recording that the caster controlled a permanent with
    /// this subtype as the spell was cast (`Condition::ControlledSubtypeOnCast`,
    /// `CR 601.2h`, `CR 400.7d`, `CR 707.10`; Tarkir Dragon presence spells).
    /// Appended to preserve replay identities.
    ControlledSubtypeOnCast(baylee_core::ids::SubtypeId),
    /// Power, mana value, and optional battlefield permanent identity of the
    /// card revealed from hand or permanent beheld to pay a cost
    /// (`Amount::BeheldOrRevealedPower`, `Amount::BeheldOrRevealedManaValue`,
    /// `CR 608.2h`, `CR 707.10`; *Dragon's Fire*, *Disaster Radius*). Appended
    /// to preserve replay identities.
    BeheldCostPower(Option<baylee_core::ids::DamageSourceRef>, i32, u32),
    /// Marks a granted stack ability whose resolution runs Encore (`CR 702.141a`;
    /// *Araumi of the Dead Tide*). Appended to preserve replay identities.
    EncoreAbility,
    /// Non-hand, non-graveyard origin zone (`Exile`, `Library`, `Command`) from
    /// which this spell or permanent incarnation was cast (`Filter::CastFromZone`,
    /// `Condition::SourceCastFromZone`, `CR 601.2`, `CR 400.7d`). Recorded only
    /// when `PerTurn::track_cast_origin_zone` is active so replay hashes are
    /// untouched on games without a reader. Appended to preserve replay
    /// identities.
    CastOriginZone(Zone),
    /// Marks a spell cast via [`crate::choice::CastModeKind::Mayhem`] and the
    /// permanent it becomes on resolving from the stack (`CR 702.187a–b`;
    /// *Sandman's Quicksand*). Appended to preserve replay identities.
    MayhemPaid,
    /// Marks a granted stack ability whose resolution runs Unearth (`CR 702.84a`;
    /// *Sedris*, *Dregscape Sliver*, *Mishra, Tamer of Mak Fawa*).
    UnearthAbility,
    /// Permanent entered with mode `u8` chosen (`EnterModifier::ChooseMode`).
    ChosenMode(u8),
    /// Player `PlayerId` chose entry mode `u8` as this permanent entered (`EnterModifier::EachPlayerChooseMode`).
    PlayerChosenMode(PlayerId, u8),
    /// Card exiled to pay for this spell via delve, until the spell leaves
    /// the stack (CR 607.2q). Appended to preserve replay identities.
    DelvedCard(baylee_core::ids::DamageSourceRef),
    /// Foretold via a static grant (`Modifier::GrantForetell`); stores the generic
    /// mana reduction off the card's printed mana cost (`CR 702.143a`).
    GrantedForetellReduce(u32),
    /// Discarded into exile via a static madness grant (`Modifier::GrantMadnessManaCost`, `CR 702.35a`).
    GrantedMadness,
    /// Player who exiled this exact exile incarnation (`Filter::ExiledByYou`).
    ExiledBy(PlayerId),
    /// Cast via a static evoke grant (`Modifier::GrantEvoke`, `CR 702.74a`).
    EvokedGrant,
    /// Played via `ZonePlayCastRider::GrantDeathExileAndGainLife` (*Serra Paragon*).
    GrantDeathExileAndGainLife(u32),
    /// Played via `ZonePlayCastRider::GrantLeaveExileReplacement` (exile instead of leaving BF).
    GrantLeaveExileReplacement,
    /// Permanent was turned face down by an effect (`CR 708.2`) rather than
    /// cast with disguise or cloaked, so it does not receive Disguise Ward {2}.
    TurnedFaceDown,
    /// Units of mana produced by Treasures spent to cast the spell that became
    /// this permanent or triggered this ability (`Amount::TreasureManaSpent`,
    /// `Condition::TreasureManaWasSpent`, `CR 106.12`, `CR 400.7d`).
    TreasureManaSpent(u32),
    /// Second player chosen as this permanent entered (`EnterModifier::ChooseTwoPlayers`, *Bitter Feud*, *Sower of Discord*).
    SecondChosenPlayer(PlayerId),
    /// Player secretly chosen as this permanent entered (`EnterModifier::SecretlyChooseOpponent`, *Guardian Archon*, *Stalking Leonin*).
    SecretChosenPlayer {
        /// The secretly chosen player.
        player: PlayerId,
        /// Whether the choice has been revealed (`CostPart::RevealChosenPlayer`).
        revealed: bool,
    },
    /// Number secretly chosen as this permanent entered (`EnterModifier::SecretlyChooseNumber`, *Ominous Lockbox*).
    SecretChosenNumber {
        /// The secretly chosen number.
        number: u8,
        /// Whether the number has been revealed.
        revealed: bool,
    },
    /// Bitmask of numbers (`0..32`) already chosen on this permanent incarnation (*The Toymaker's Trap*).
    UsedChosenNumbers(u32),
    /// Permanent has the solved designation until it leaves the battlefield
    /// (`CR 720.3b`; noncopiable).
    Solved,
    /// A synthetic miracle trigger or its copy (CR 702.94b).
    MiracleTrigger,
    // Lane filters.
    /// The additional cost paid as this spell was cast was a teamwork cost
    /// (`CostPart::Teamwork`), beside [`Self::OptionalCostPaid`]: "a spell
    /// using teamwork" asks which cost it was, and the spell's own text does
    /// not. A copy is not cast and has none.
    CastUsingTeamwork,
    /// This exiled card haunts that permanent (CR 702.55b).
    Haunting(baylee_core::ids::DamageSourceRef),
    /// How many Phyrexian mana symbols of a compleated spell's cost were paid
    /// with life (CR 702.150a). A copy of the spell has it too (CR 707.10).
    CompleatedWithLife(u8),
    /// On the object that keeps a paradigm ability for the rest of the game
    /// (CR 702.192a): the card and face it makes a copy of.
    Paradigm(CardRef, u8),
    // --- lane hand (22.12.2026) ---
    /// The spell was cast for its emerge cost (CR 702.119a), and the
    /// permanent it becomes emerged ([`baylee_cards_dsl::Filter::Emerged`]).
    /// Written only while `PerTurn::track_emerged` says a card in the game
    /// asks, so every other game hashes as before.
    Emerged,
    /// The permanent has dealt damage
    /// ([`baylee_cards_dsl::Filter::HasDealtDamage`]). Written only while
    /// `PerTurn::track_has_dealt_damage` says a card in the game asks.
    HasDealtDamage,
    /// [`Self::ExileInsteadOfGraveyard`] with the bottom of its owner's
    /// library (Kylox's Voltstrider).
    BottomInsteadOfGraveyard,
    /// Permanent has been harnessed, until it leaves the battlefield; no copy
    /// of it is (CR 701.64b).
    Harnessed,
    // --- lane zones (23.12.2026) ---
    /// The permanent is linked to this source by an ability of it
    /// (`Effect::LinkPermanent`): "assimilated with" it (CR 701.72c). It ends
    /// as the permanent leaves the battlefield.
    LinkedPermanent(baylee_core::ids::DamageSourceRef),
    /// So many counters of a kind are what the event of the triggered ability
    /// on the stack put (`PendingTrigger::event_counters`).
    CounterJustPut(baylee_cards_dsl::CounterKind, u16),
    // Lane codegen-061.
    /// The permanent this spell becomes enters with so many counters of a
    /// kind more (`Effect::EventSpellEntersWith`).
    EntryCounters(baylee_cards_dsl::CounterKind, u16),
    /// This spell's card is exiled as the spell resolves, and not put into the
    /// graveyard of the player who owns it
    /// (`Effect::ExileEventSpellAsItResolves`).
    ExiledAsItResolves {
        /// Whose ability said so.
        by: PlayerId,
        /// Its source, for what the ability does later.
        source: baylee_core::ids::DamageSourceRef,
        /// What the card is in exile.
        what: baylee_cards_dsl::ExiledSpell,
    },
}

/// What ends an "exile … until …" (CR 610.3), as [`Rider::Linked`] carries
/// it: `baylee_cards_dsl::ExileUntil` with the player the sentence is about
/// written down at the moment of the exile.
///
/// Two bytes. The host leaving is
/// caught as it happens ([`crate::state::GameState::move_object`]) rather
/// than recognised later by a stored version of the host.
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum LinkUntil {
    /// "until this creature leaves the battlefield": the host.
    HostLeaves,
    /// The same event, for a card exiled from a hand: it goes back there.
    HostLeavesToHand,
    /// The same event, for a card exiled from a graveyard.
    HostLeavesToGraveyard,
    /// "until an opponent becomes the monarch": an opponent of `of`, the
    /// player who controlled the exiling ability.
    OpponentBecomesMonarch {
        /// The exiling ability's controller.
        of: PlayerId,
    },
}

impl Rider {
    /// An object's version as [`Rider::ExiledWith`] keeps it. A version past
    /// `u16::MAX` is a permanent that changed zones sixty-five thousand
    /// times; they all read as the last one.
    #[must_use]
    pub fn version_of(object: &GameObject) -> u16 {
        u16::try_from(object.version).unwrap_or(u16::MAX)
    }

    /// Whether this says what the card is *in exile*, and so ends as the
    /// card leaves exile ([`crate::state::GameState::move_object`]).
    ///
    /// A card that leaves exile is a new object with no relation to the
    /// exile it left (CR 400.7). Exiled with a host, on an adventure
    /// (CR 716.3d: "for as long as that card remains exiled"), castable from
    /// exile by a player, suspended (CR 702.62b), rebounding, foretold,
    /// plotted: each is read only while the card is in exile, and a card
    /// exiled again later by something else is none of them. The readers ask
    /// "in exile, with this rider", which that card passed: Twining Twins
    /// cast off its adventure and hit by Swords to Plowshares was castable
    /// from exile again, and a suspended card that resolved and was exiled
    /// from the graveyard was cast for free at the next upkeep.
    ///
    /// Every variant is named, so a new rider has to answer.
    #[must_use]
    #[allow(clippy::too_many_lines)] // exhaustive Rider arm list; new riders must answer explicitly
    pub const fn ends_as_it_leaves_exile(self) -> bool {
        match self {
            Self::Linked { .. }
            | Self::ExiledWith { .. }
            | Self::LinkedExile { .. }
            | Self::ExileVisibility { .. }
            | Self::Adventure(_)
            | Self::PlayableFromExileFor(_)
            | Self::Suspend
            | Self::Rebound
            | Self::Foretold { .. }
            | Self::Plotted
            | Self::PlottedOnTurn(_)
            | Self::WarpedInExile(_)
            | Self::CipherEncodedOn { .. }
            | Self::Haunting(_)
            | Self::ChampionedBy { .. }
            | Self::NotedCounter(_, _)
            | Self::ActivationManaNote { .. }
            | Self::GrantedForetellReduce(_)
            | Self::GrantedMadness
            | Self::ExiledBy(_) => true,
            // About the stack or the battlefield, not exile.
            Self::DelayedReturnObject(_)
            | Self::EventFoundObject(_)
            | Self::GrantedSource(_)
            | Self::DelvedCard(_)
            | Self::PhasedOutUntilHostLeaves { .. }
            | Self::CreatedBy(_)
            | Self::LinkedPermanent(_)
            | Self::RevealedInHandCantPlayUntilTurn
            | Self::EventSubject(_)
            | Self::GrantedActivated
            | Self::CompleatedWithLife(_)
            | Self::Paradigm(..)
            | Self::ExhaustedAbility(_)
            | Self::EntrySacrifices(_)
            | Self::SecondChosenSubtype(_)
            | Self::ChosenCardType(_)
            | Self::ChosenNumber { .. }
            | Self::ChosenName { .. }
            | Self::RulesAcquisition(_)
            | Self::HideawayHost(_)
            | Self::EntryTappingApplied
            | Self::EntryCopyApplied
            | Self::EventManaValue(_)
            | Self::ReanimatedCreature { .. }
            | Self::EventAbility(_)
            | Self::EventObjectIdentity(..)
            | Self::AbilitySourceVersion(_)
            | Self::SourceAuraSuccessor(_)
            | Self::SourceAttachmentLki(..)
            | Self::SourceAttachmentVersion(_)
            | Self::AttachmentHostLeft
            | Self::TriggerSourceVersion(_)
            | Self::CounterSourceVersion(_)
            | Self::ChosenMode(_)
            | Self::PlayerChosenMode(_, _)
            | Self::Flashback
            | Self::ExileInsteadOfGraveyard
            | Self::BottomInsteadOfGraveyard
            | Self::Buyback
            | Self::Uncounterable
            | Self::Saddled
            | Self::Prepared
            | Self::Harnessed
            | Self::PrepareSpellFace(_)
            | Self::ChosenOpponent(_)
            | Self::BattleProtector(_)
            | Self::SpellCopy
            | Self::AbilityCopy
            | Self::MiracleTrigger
            | Self::CounterJustPut(..)
            // How the spell was cast, written before it moves to the stack:
            // a dashed spell cast out of exile (an impulse's permission)
            // carries its dash to the stack and the battlefield, and
            // `move_object` ends these where the spell's object ends.
            | Self::EntryP1P1(_)
            | Self::EntryCounters(..)
            | Self::ExiledAsItResolves { .. }
            | Self::EntryFinality
            | Self::Dashed
            | Self::Mutating
            | Self::MergedComponent(_)
            | Self::MergedTop(_)
            | Self::MergedInto(_)
            | Self::MergedToken(_)
            | Self::Escaped
            | Self::KickedMask(_)
            | Self::Masked
            // "That player" of a triggered ability on the stack, which is
            // never in exile.
            | Self::EventDeparture(..)
            | Self::EventAmount(_)
            | Self::Bestowed
            | Self::MustAttackPlayerThisTurn(_)
            | Self::MustAttackPlayerThisCombat(_)
            | Self::SuspendHaste(_)
            | Self::Blitzed
            | Self::Bargained
            | Self::AttachedToPlayer(_)
            | Self::SourceAttachmentPlayerLki(_)
            | Self::SquadPaid(_)
            | Self::OffspringPaid
            | Self::Fused
            | Self::Manifested
            | Self::CasualtyPaid
            | Self::Renowned
            | Self::PairedWith(..)
            | Self::ImpendingPaid
            | Self::GiftPromisedTo(_)
            | Self::Monstrous
            | Self::ClassLevel(_)
            | Self::Suspected
            | Self::Solved
            | Self::RiotHaste
            | Self::EventPlayer(_)
            | Self::NinjutsuDefender(_, _)
            | Self::SyntheticCondition(_)
            | Self::AbilitySourceFace(_)
            | Self::CraftMaterial(_)
            | Self::WarpedSpell
            | Self::SnowManaSpent(_)
            | Self::RevealedFromOpeningHand
            | Self::Sneaked
            | Self::Spliced { .. }
            | Self::Awakened(_)
            | Self::ConspirePaid(_)
            | Self::TributePaid
            | Self::RepeatedModes(_)
            | Self::OptionalCostPaid
            | Self::CastUsingTeamwork
            | Self::OncePerPermanentUsedMask { .. }
            | Self::ManaTypesSpent(_)
            | Self::ConvokedCount(_)
            | Self::EventManaSpent(_)
            | Self::SpellCostExile(_)
            | Self::ControlledSubtypeOnCast(_)
            | Self::BeheldCostPower(_, _, _)
            | Self::EncoreAbility
            | Self::CastOriginZone(_)
            | Self::MayhemPaid
            | Self::Emerged
            | Self::HasDealtDamage
            | Self::UnearthAbility
            | Self::EvokedGrant
            | Self::GrantDeathExileAndGainLife(_)
            | Self::GrantLeaveExileReplacement
            | Self::TurnedFaceDown
            | Self::TreasureManaSpent(_)
            | Self::SecondChosenPlayer(_)
            | Self::SecretChosenPlayer { .. }
            | Self::SecretChosenNumber { .. }
            | Self::UsedChosenNumbers(_) => false,
        }
    }
}

/// Sparse riders attached to an object. Linked choices carry full-width
/// acquisition stamps, so two inline riders would add 32 bytes to *every*
/// object. A vector allocates only for objects that actually have riders and
/// keeps the ordinary object within its 296-byte budget (`tests/footprint.rs`).
pub type RiderSet = Vec<Rider>;

/// The targets chosen for a **second** instance of the word "target"
/// (CR 115.3) — `second_targets` on the ability that is on the stack — and
/// the requirement they were chosen under.
///
/// Beside `targets` and never inside it, for the reason the DSL field gives:
/// every reader of `targets` takes it to be one instance, and CR 608.2b's
/// narrowing drops an illegal target from a list, which would slide a fight's
/// second creature into the first one's place. Read by
/// [`baylee_cards_dsl::TargetSlot::Second`] and nothing else.
/// Additional target instances (`3rd`, `4th`, …) chosen across modes of a
/// multi-mode spell (Spree, CR 700.2c–d, CR 702.172a).
#[derive(Clone, Debug, Default, PartialEq, Eq, Hash)]
pub struct ExtraTargetInstance {
    /// Players chosen for this target instance.
    pub players: SeatSet,
    /// Objects chosen for this target instance.
    pub targets: SmallVec<[ObjectId; 2]>,
    /// Requirement under which this target instance was chosen (for CR 608.2b).
    pub req: Option<baylee_cards_dsl::TargetReq>,
}

/// The second target instance (and any 3rd+ modal target instances) carried by
/// a stack object.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct SecondInstance {
    /// Players chosen for this instance, independent of the first instance.
    pub players: SeatSet,
    /// What was chosen for it.
    pub targets: SmallVec<[ObjectId; 1]>,
    /// The spell's requirement for it, written by the cast wizard for the
    /// reason `target_req` is: CR 608.2b re-checks it at resolution, by which
    /// time the face and the copy status are settled on the object and not
    /// in the card. An activated ability's is read off its definition.
    pub req: Option<baylee_cards_dsl::TargetReq>,
    /// Target instances `2..` (3rd and subsequent target clauses) of a
    /// multi-mode spell, kept inside `SecondInstance` so `GameObject` stays
    /// 296 B and 0/1/2-target replay hashes are untouched.
    pub extra: Vec<ExtraTargetInstance>,
}

impl std::hash::Hash for SecondInstance {
    fn hash<H: std::hash::Hasher>(&self, h: &mut H) {
        self.players.hash(h);
        self.targets.hash(h);
        self.req.hash(h);
        if !self.extra.is_empty() {
            0x6578_7472_u32.hash(h);
            self.extra.hash(h);
        }
    }
}

/// What a cost's sacrificed permanent was as it last existed on the
/// battlefield (CR 608.2h), read before it went.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub struct SacrificedLki {
    /// Its mana value.
    pub mana_value: u32,
    /// Its power, 0 for a noncreature.
    pub power: i32,
    /// Its toughness, 0 for a noncreature.
    pub toughness: i32,
}

impl SacrificedLki {
    /// `object` as it is now, about to be sacrificed.
    #[must_use]
    pub fn of(object: &GameObject) -> Self {
        let c = object.characteristics();
        Self {
            mana_value: c.mana_value(),
            power: i32::from(c.power.unwrap_or(0)),
            toughness: i32::from(c.toughness.unwrap_or(0)),
        }
    }
}

/// What was paid to cast a spell or activate an ability, as far as an effect
/// of it may ask (CR 601.2h, CR 602.2b).
///
/// Written by the payment — the cast wizard's `finish_cast` and an
/// activation's `pay_cost` — after the object is on the stack, and given up
/// by `GameState::move_object` at every zone change (CR 400.7). A permanent
/// spell gives it up as it resolves as well: nothing on the battlefield
/// reads it yet (adamant would be the first), and a record held there would
/// be an allocation in every AI ply's clone.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct PaidRecord {
    /// Exact pre-discard cards paid for this ability, including replaced discards.
    pub discarded: Vec<baylee_core::ids::DamageSourceRef>,
    /// Source found after this cost actually moved it to a public zone (CR 400.7j).
    pub source_after_cost: Option<baylee_core::ids::DamageSourceRef>,
    /// Characteristics of the object sacrificed or exiled for the cost,
    /// captured before it moved (CR 608.2h).
    pub sacrificed_lki: Option<SacrificedLki>,
    /// Exact incarnation sacrificed or exiled to pay this object's cost.
    pub sacrificed: Option<(ObjectId, u32)>,
    /// Every permanent a `CostPart::SacrificeX` sacrificed, each as the card
    /// it became in its owner's graveyard (id and version) with the power it
    /// had as it last existed on the battlefield (Sword of the Ages).
    pub sacrificed_many: Vec<(ObjectId, u32, i32)>,
    /// How much mana was spent on the cost (CR 601.2h) — "the amount of mana
    /// spent to cast this spell" (Memory Deluge).
    pub mana_spent: u32,
    /// The colors of the mana spent on the cost — "the number of colors of
    /// mana spent to cast this spell" (converge). Colorless mana is a type
    /// and not a color (CR 106.1a, CR 106.1b), and a creature tapped for
    /// convoke is tapped rather than paying mana (CR 702.51a).
    pub colors_spent: baylee_core::color::ColorSet,
    /// Actual quantities spent, in `ManaColor::ALL` order, including colorless.
    /// Spending permissions do not change the types of the mana actually paid.
    pub mana_types_spent: [u32; 6],
    /// Actual types assigned to the restricted X component, excluding fixed pips.
    pub mana_types_spent_on_x: [u32; 6],
    /// Exact paid units, retaining snow quality and any restriction/rider IDs.
    pub mana_paid: baylee_core::mana::ManaPool,
    /// Matching riders frozen before another cost can move the activation's source.
    pub spend_riders: Vec<(
        baylee_core::mana::RestrictedMana,
        ObjectId,
        baylee_cards_dsl::SpendRider,
    )>,
    /// The fixed part of an activation's mana cost, excluding its announced X.
    pub fixed_mana_cost: baylee_core::mana::ManaCost,
    /// Spending permissions that applied when this payment was made.
    pub mana_spending: baylee_core::mana::ManaSpending,
    /// The permanent a `CostPart::TapOther` tapped, as the object it was
    /// then (id and version) — "the tapped creature" station counts the
    /// power of (CR 702.184a). `None` when the cost tapped nothing else.
    pub tapped: Option<(ObjectId, u32)>,
    /// Defender (and optional planeswalker/battle incarnation) captured when
    /// `CostPart::ReturnUnblockedAttacker` bounced an unblocked attacker
    /// (ninjutsu, CR 702.49c), moved onto `Rider::NinjutsuDefender` as the
    /// ability goes on the stack.
    pub ninjutsu_defender: Option<(baylee_core::ids::Defender, Option<u32>)>,
    /// Exiled material card incarnations paid for `CostPart::CraftMaterials`
    /// (`CR 702.167a–c`), moved onto `Rider::CraftMaterial` as the ability goes
    /// on the stack.
    pub crafted_materials: Vec<baylee_core::ids::DamageSourceRef>,
    /// The cards a `CostPart::ExileForSymbols` exiled, as they are in exile.
    pub exiled: Vec<baylee_core::ids::DamageSourceRef>,
    /// Another player who spent mana on this spell (assist, CR 702.132a), kept
    /// only while a card asks for them (`Trigger::SpellCastWithHelp`).
    pub helped_by: Option<PlayerId>,
}

impl PaidRecord {
    /// Units of snow-produced mana consumed by this payment (`CR 107.4h`).
    #[must_use]
    pub fn snow_mana_spent(&self) -> u32 {
        u32::try_from(self.mana_paid.snow_total()).unwrap_or(u32::MAX)
    }
}

impl std::hash::Hash for PaidRecord {
    fn hash<H: std::hash::Hasher>(&self, h: &mut H) {
        let Self {
            discarded,
            source_after_cost,
            sacrificed_lki,
            sacrificed,
            sacrificed_many,
            mana_spent,
            colors_spent,
            mana_types_spent,
            mana_types_spent_on_x,
            mana_paid,
            spend_riders,
            fixed_mana_cost,
            mana_spending,
            tapped,
            ninjutsu_defender,
            crafted_materials,
            exiled,
            helped_by,
        } = self;
        discarded.hash(h);
        source_after_cost.hash(h);
        sacrificed_lki.hash(h);
        sacrificed.hash(h);
        sacrificed_many.hash(h);
        mana_spent.hash(h);
        colors_spent.hash(h);
        mana_types_spent.hash(h);
        mana_types_spent_on_x.hash(h);
        mana_paid.hash(h);
        spend_riders.hash(h);
        fixed_mana_cost.hash(h);
        mana_spending.hash(h);
        tapped.hash(h);
        // Folded in only when set (ninjutsu, CR 702.49c), preserving recorded
        // hashes on spells and activations that never bounced an attacker.
        if let Some(defender) = ninjutsu_defender {
            defender.hash(h);
        }
        if !crafted_materials.is_empty() {
            crafted_materials.hash(h);
        }
        if !exiled.is_empty() {
            (989_u16, exiled).hash(h);
        }
        if let Some(helper) = helped_by {
            (690_u16, helper).hash(h);
        }
    }
}

/// A game object.
///
/// The independent flags (`kicked`, `alt_cast`, `cast_history`,
/// `deathtouched`) genuinely are unrelated one-bit facts about one object,
/// not a state machine waiting to be an enum.
#[allow(clippy::struct_excessive_bools)]
#[derive(Clone, Debug)]
pub struct GameObject {
    /// Arena handle (stable for the object's lifetime).
    pub id: ObjectId,
    /// Owning player.
    pub owner: PlayerId,
    /// Controlling player *right now*, layer 2 included (CR 613.1b).
    ///
    /// Read this everywhere; it is the answer to "who controls this?".
    /// The layer refresh writes it, so a "gain control until end of turn"
    /// effect is visible to every rule that asks — combat, targeting,
    /// priority, "creatures you control" — without any of them knowing
    /// that layers exist.
    pub controller: PlayerId,
    /// Controller before any layer-2 effect: who this permanent goes back
    /// to when the control effect ends.
    ///
    /// Only a *permanent* control change writes it (a permanent entering,
    /// a resolved Gilded Drake exchange, Homeward Path); use
    /// [`GameObject::set_controller`] so the two can never drift apart.
    pub base_controller: PlayerId,
    /// Current zone.
    pub zone: Zone,
    /// Which player's zone list contains this object (`None` on
    /// battlefield/stack).
    pub zone_owner: Option<PlayerId>,
    /// Object kind.
    pub kind: ObjectKind,
    /// Backing card, if any (tokens/emblems have none).
    pub card: Option<CardRef>,
    /// Validated facts of the physical printing; copy effects do not change them.
    pub physical_rules: Option<Arc<baylee_core::card_metadata::RulePrint>>,
    /// Choices written on this physical copy during deck construction.
    pub deck_choices: baylee_core::card_metadata::DeckChoices,
    /// Copiable base characteristics.
    ///
    /// Shared rather than owned, for two reasons that pull the same way.
    /// Inline it is 256 bytes — half of a `GameObject` — so every object in
    /// the arena paid for a full characteristic set whether or not anything
    /// ever looked at it. And `GameState::clone` is the AI's lookahead
    /// primitive: with the set inline, every ply deep-copied all of them;
    /// behind a handle a clone is a refcount bump.
    ///
    /// Nothing here is copy-on-write by accident — the three places that
    /// rewrite a base (a clone effect, Cursed Mirror, its cleanup) go
    /// through [`GameObject::base_mut`], which is `Arc::make_mut` and so
    /// splits the sharing exactly when someone writes.
    pub base: Arc<Characteristics>,
    /// Layered projection cache (M2).
    pub cache: CachedChar,
    /// Counters.
    pub counters: Counters,
    /// Marked damage this turn.
    pub damage: u16,
    /// Dealt damage by a source with deathtouch since the last
    /// state-based-action check (CR 704.5h).
    ///
    /// Deathtouch is not "lethal damage" — a 1/1 deathtoucher marks one
    /// damage on a 6/6 and the 6/6 dies with five toughness to spare, so
    /// the marked total can never carry this. The SBA pass that reads the
    /// flag also clears it, which is exactly the "since the last time
    /// state-based actions were checked" window the rule is written in:
    /// a creature that survived because it was indestructible does not
    /// die later in the turn when the indestructibility wears off.
    pub deathtouched: bool,
    /// Regeneration shields standing on this permanent (CR 701.19a).
    ///
    /// A count and not a bit: each resolution of "regenerate" creates its
    /// own shield, so a creature regenerated twice survives being destroyed
    /// twice. [`crate::sba::destroy`] is the one door that spends one, which
    /// is why lethal damage and "destroy target creature" are shielded by
    /// the same line — and why the state-based actions that are *not*
    /// destruction (toughness zero, loyalty zero, the legend rule, an Aura
    /// attached to nothing) go past it through
    /// [`crate::sba::put_into_graveyard`] and are not.
    ///
    /// It is cleared in the same two places `deathtouched` is: at the
    /// cleanup step, because the shield lasts only "this turn", and when the
    /// permanent leaves the battlefield, because what comes back is a new
    /// object (CR 400.7).
    pub regeneration_shields: u8,
    /// Status bits.
    pub status: Status,
    /// What this object is attached to (auras/equipment).
    pub attached_to: Option<ObjectId>,
    /// The object's timestamp in the sense of CR 613.7: what orders the
    /// continuous effects of its static abilities against other effects in
    /// the same layer (CR 613.7a). It is taken as the object enters a zone
    /// (CR 613.7d) and again each time the permanent transforms
    /// (CR 613.7g). It says nothing about summoning sickness; that is
    /// [`Self::controlled_since`].
    pub timestamp: u64,
    /// The moment the object's current controller began controlling it
    /// without a break, on the same clock as [`Self::timestamp`]: the
    /// object's arrival in its zone, and again at every change of control.
    /// This is what CR 302.6 asks about (read by
    /// [`crate::combat::summoning_sick`] against
    /// [`crate::state::Player::turn_start_timestamp`]). A transform does not
    /// move it, because the permanent stays the same object under the same
    /// controller (CR 712.15); the two fields used to be one, which is why a
    /// transform could not take the timestamp CR 613.7g gives it.
    pub controlled_since: u64,
    /// Identity version; bumped on every zone change (CR 400.7).
    pub version: u32,
    /// Exile riders.
    pub riders: RiderSet,
    /// Chosen targets (spells/abilities on the stack).
    pub targets: SmallVec<[ObjectId; 2]>,
    /// What this spell is allowed to target, kept so a copy can be retargeted
    /// without a card lookup (CR 707.10c). `None` for anything that does not
    /// target, and for objects that never went through the cast wizard.
    /// Boxed like the second instance below, and for the same reason: only
    /// what is on the stack has one. Read through [`Self::target_req`].
    pub(crate) target_req: Option<Box<baylee_cards_dsl::TargetReq>>,
    /// The **second** instance of the word "target" (CR 115.3), when the
    /// ability on the stack says it twice — see [`SecondInstance`].
    ///
    /// Boxed because almost no object has one, and `GameState::clone` — the
    /// AI's per-ply primitive — copies every object there is: inline, the two
    /// fields cost 32 bytes on every card in every library, against 8 for a
    /// pointer that is null everywhere but a fight on the stack
    /// (`tests/footprint.rs`).
    pub second: Option<Box<SecondInstance>>,
    /// What this object's base was before it became a copy; restored when it
    /// changes zones (CR 400.7), because the new object is not a copy. A
    /// Room keeps its printed front here while its doors decide what it is
    /// (CR 709.5), for the same move to restore.
    pub original_base: Option<Arc<Characteristics>>,
    /// Which ability this is (`AbilityOnStack` objects only).
    pub ability: Option<AbilityLoc>,
    /// Source power frozen when it leaves the battlefield while this ability waits.
    /// Once frozen it survives a blink: the returning object is a new source.
    pub source_power_lki: Option<i16>,
    /// What was paid to put this spell or ability on the stack, where an
    /// effect reads it back ("the sacrificed creature's mana value", "the
    /// amount of mana spent to cast this spell") — see [`PaidRecord`].
    ///
    /// Boxed for `second`'s reason: `None` on every object that is not a
    /// paid-for spell or ability on the stack, and `GameState::clone`
    /// copies every object in every AI ply.
    pub paid: Option<Box<PaidRecord>>,
    /// The value of X chosen at cast time (spells).
    pub x_value: u32,
    /// How many times it was kicked (CR 702.33d): a multikicker's count, 1
    /// for a plain kicker, 0 for neither. [`Self::kicked`] derives the boolean
    /// from this count, so the two answers cannot drift apart and no second
    /// byte grows every object by a full alignment step.
    ///
    /// It stays with the permanent the spell became, which may ask what was
    /// paid to cast it (CR 400.7d), and goes when anything else brings the
    /// object in (`progress::apply_enter_modifiers`).
    pub times_kicked: u8,
    /// How many times its replicate cost was paid (spells, CR 702.56a),
    /// which is how many copies the cast trigger makes. A copy carries the
    /// original's count, as it carries every cost decision (CR 707.10), and
    /// is not cast, so nothing copies it again.
    pub replicated: u8,
    /// Whether this spell was cast for an alternative cost (evoke checks).
    pub alt_cast: bool,
    /// Uses secondary prototype characteristics until leaving stack/battlefield.
    pub prototyped: bool,
    /// A chosen target player (player-targeting spells).
    pub chosen_player: Option<PlayerId>,
    /// Players chosen as targets, beside `targets` ("any target").
    pub target_players: baylee_core::ids::SeatSet,
    /// The chosen spell mode (modal spells / overload).
    pub mode_index: Option<u8>,
    /// The modes chosen for a spell that chooses more than one
    /// (`CastModeKind::Modes`, CR 700.2a): bit `i` is mode `i`, and zero on
    /// every other object. A choose-one spell's mode is `mode_index`.
    pub modes: u8,
    /// The creature type chosen as this entered ("the chosen type" —
    /// Roaming Throne, Reflections of Littjara, Cavern of Souls).
    pub chosen_subtype: Option<baylee_core::ids::SubtypeId>,
    /// The color chosen as this entered ("the chosen color" — Uncharted
    /// Haven, the Thriving cycle, the Gates).
    ///
    /// On the object and not on the card, because that is where the answer
    /// differs: two Thriving Moors on one battlefield are two colours, and
    /// the card they share can say neither.
    pub chosen_color: Option<baylee_core::mana::ManaColor>,
    /// The card name chosen as this entered (Pithing Needle, CR 201.4): the
    /// card and face it is the name of, packed as a [`PrintedFace`] so the
    /// `Option` is four bytes. What `Modifier::ChosenNameCantActivate`
    /// reads, and what a client shows beside the permanent.
    pub chosen_name: Option<PrintedFace>,
    /// A Room's unlocked halves (CR 709.5c), [`Doors::NONE`] for anything
    /// else. Set as it enters and as a door is unlocked, and cleared as it
    /// leaves the battlefield: the designations are the permanent's, and
    /// the next object has none (CR 400.7). While it is a Room, its face
    /// and its base are what the doors leave it (`GameState::set_doors`).
    pub doors: Doors,
    /// Which face of the card is active (MDFC/split; 0 = front).
    pub face_index: u8,
    /// Abilities this object carries itself, instead of reading them off a
    /// card face.
    ///
    /// Three kinds of object need it and they need the same thing. An
    /// **emblem** is not card-backed at all (CR 114.2), so its abilities have
    /// nowhere else to live. A **copy** has a card underneath it and must not
    /// answer with it: abilities are copiable values (CR 707.2), `base`
    /// carries only characteristics, and a clone that replaced its base alone
    /// arrived with the right name, types and power and no rules text.
    /// Glasspool Mimic copying Earth King's Lieutenant is the case that found
    /// it — the board saw an Ally enter and the Lieutenant beside it grew,
    /// while the copy's own enters-trigger never fired. An **ability on the
    /// stack** captures its source's list as it is put there, because it
    /// exists independently of that source afterwards (CR 113.7a) and the
    /// source may already have stopped being a copy by the time it resolves.
    ///
    /// Stored rather than derived because the copiable values are fixed as
    /// the copy is made (CR 707.2b) and the original may leave; one field
    /// rather than two because an emblem is never a copy. A shared bundle
    /// composes independent printed sentences and costs one pointer per object.
    ///
    /// A card-backed object gives it up at the next zone change, with
    /// [`GameObject::original_base`] and for the same reason — and at the
    /// cleanup step as well when [`GameObject::own_abilities_until_eot`]
    /// says the copy that wrote it was a temporary one.
    pub own_abilities: Option<Arc<AbilityBundle>>,
    /// Whether [`GameObject::own_abilities`] was written by a copy that
    /// ends with the turn (Cursed Mirror), and so has to be given back at
    /// the cleanup step.
    ///
    /// A flag rather than a second list because there is exactly one
    /// question — does this object stop being a copy tonight — and the
    /// characteristics half of the same copy is already answered that way:
    /// it is a `Layer::Copy` effect with `Duration::UntilEndOfTurn`, and
    /// expiring is the whole of its revert. Abilities are not layer-
    /// projected (`Characteristics` has no field for them), so the ability
    /// half cannot expire with it and needs somewhere to say when it ends.
    ///
    /// It is not a sweep over every object with an `own_abilities` at
    /// cleanup, for the reason recorded in
    /// [`Engine::cleanup_ends_the_turns_effects`]: a permanent copy has
    /// written that field too, and reverting one of those would turn a
    /// Glasspool Mimic back into a 0/0 on the turn it was cast.
    ///
    /// [`Engine::cleanup_ends_the_turns_effects`]: crate::engine::Engine
    pub own_abilities_until_eot: bool,
    /// Provenance of `own_abilities`, carried through copies and stack entries.
    /// A card face or token identity in four bytes; never changes token status.
    pub own_origin: Option<AbilityOrigin>,
    /// What this object could do as it *left* the battlefield is not here but
    /// on the state, in [`GameState::ltb_abilities`], for the reason the
    /// paragraph above gives about a second `Option<&[_]>`: it is `Some` for
    /// the handful of copies that have died and would cost sixteen bytes on
    /// every object in every ply of the AI's search.
    ///
    /// [`GameState::ltb_abilities`]: crate::state::GameState::ltb_abilities
    /// The definition this object was created from, if a token created it.
    ///
    /// The only thing that says *which* token a card-less permanent is, and
    /// the engine needs it for one reason: a token's abilities live here, so
    /// a Treasure can be cracked at all. The definition is a `'static` from
    /// the registry — the same shape [`GameObject::own_abilities`]
    /// already had — because the rules kernel does not depend on the card
    /// registry and cannot resolve an index into it. The client's art key is
    /// the token's position in that registry, which the view builder derives
    /// from this on the way out.
    pub token: Option<&'static baylee_cards_dsl::TokenDef>,
    /// A face switch queued by a resolution (transform); the engine
    /// applies it after the resolution completes.
    pub pending_face_change: Option<u8>,
    /// The object a triggering event was about (event-driven triggers).
    pub event_object: Option<ObjectId>,
    /// Casting origin and actual caster, independent of its current controller.
    pub cast_history: CastHistory,
}

impl GameObject {
    /// A permanent with no explicit class level is treated as level one (CR 717.2d).
    #[must_use]
    pub fn class_level(&self) -> u8 {
        self.riders
            .iter()
            .find_map(|rider| match rider {
                Rider::ClassLevel(level) => Some(*level),
                _ => None,
            })
            .unwrap_or(1)
    }

    /// Whether this is an owner-private native inventory source. Its activated
    /// effect is public, but its remaining stock is not. No card can set this bit.
    #[must_use]
    pub fn private_inventory(&self) -> bool {
        self.kind == ObjectKind::Emblem
            && self.zone == Zone::Command
            && self.status.contains(Status::PRIVATE_INVENTORY)
    }

    /// Creates a card-backed object.
    #[must_use]
    pub fn new_card(
        id: ObjectId,
        owner: PlayerId,
        card: CardRef,
        base: impl Into<Arc<Characteristics>>,
    ) -> Self {
        Self {
            id,
            owner,
            controller: owner,
            base_controller: owner,
            zone: Zone::Library,
            zone_owner: None,
            kind: ObjectKind::Card,
            card: Some(card),
            physical_rules: None,
            deck_choices: baylee_core::card_metadata::DeckChoices::default(),
            cache: CachedChar::default(),
            base: base.into(),
            counters: Counters::default(),
            damage: 0,
            deathtouched: false,
            regeneration_shields: 0,
            status: Status::NONE,
            attached_to: None,
            timestamp: 0,
            controlled_since: 0,
            version: 0,
            riders: RiderSet::new(),
            targets: SmallVec::new(),
            target_req: None,
            second: None,
            original_base: None,
            event_object: None,
            ability: None,
            source_power_lki: None,
            paid: None,
            x_value: 0,
            times_kicked: 0,
            replicated: 0,
            alt_cast: false,
            prototyped: false,
            chosen_player: None,
            target_players: baylee_core::ids::SeatSet::new(),
            mode_index: None,
            modes: 0,
            chosen_subtype: None,
            chosen_color: None,
            chosen_name: None,
            doors: Doors::NONE,
            face_index: 0,
            own_abilities: None,
            own_abilities_until_eot: false,
            own_origin: None,
            token: None,
            pending_face_change: None,
            cast_history: CastHistory::default(),
        }
    }

    /// Creates an ability object on the stack.
    ///
    /// `base` is the blank face from [`GameState::bare_base`], not one built
    /// here: an Ally deck puts six figures of these on the stack, and a face
    /// of its own for each would be six figures of allocations for a name.
    ///
    /// [`GameState::bare_base`]: crate::state::GameState::bare_base
    #[must_use]
    pub fn new_ability_on_stack(
        id: ObjectId,
        controller: PlayerId,
        ability: AbilityLoc,
        targets: SmallVec<[ObjectId; 2]>,
        base: Arc<Characteristics>,
    ) -> Self {
        let mut obj = Self::new_bare(id, controller, ObjectKind::AbilityOnStack, base);
        obj.ability = Some(ability);
        obj.targets = targets;
        obj.zone = Zone::Stack;
        obj
    }

    /// Whether this spell was kicked. Multikicker makes this true whenever
    /// its count is positive (CR 702.33d), so the count is the only stored fact.
    #[must_use]
    pub const fn kicked(&self) -> bool {
        self.times_kicked > 0
    }

    /// Set the kicker decision where a cost projection has no count of its own.
    /// A positive existing count remains positive; clearing the decision resets it.
    pub fn set_kicked(&mut self, kicked: bool) {
        self.times_kicked = if kicked { self.times_kicked.max(1) } else { 0 };
    }

    /// Bitmask of specific kicker costs paid on a multi-kicker face, if stored.
    #[must_use]
    pub fn kicked_mask(&self) -> Option<u8> {
        self.riders.iter().find_map(|rider| match rider {
            Rider::KickedMask(mask) => Some(*mask),
            _ => None,
        })
    }

    /// Soulbond partner and its version as stored in `riders` (CR 702.95b).
    /// Call [`crate::state::GameState::paired_partner`] to verify the reciprocal
    /// battlefield creature relationship.
    #[must_use]
    pub fn paired_with_raw(&self) -> Option<(ObjectId, u32)> {
        self.riders.iter().find_map(|rider| match *rider {
            Rider::PairedWith(partner, version) => Some((partner, version)),
            _ => None,
        })
    }

    /// Whether `face.additional_costs[index]` was paid as a kicker cost for
    /// this spell or the spell that became this permanent (CR 702.33f, CR 400.7d).
    #[must_use]
    pub fn kicked_with(&self, index: u8) -> bool {
        if let Some(mask) = self.kicked_mask() {
            index < 8 && (mask & (1_u8 << index)) != 0
        } else {
            index == 0 && self.kicked()
        }
    }

    /// Publicly visible opponent or player chosen as this permanent entered, if any.
    ///
    /// Unrevealed [`Rider::SecretChosenPlayer`] choices return `None` so public
    /// board views (`PublicObject`) never leak hidden choices; rules-internal
    /// evaluation uses [`Self::chosen_opponent_for_rules`].
    #[must_use]
    pub fn chosen_opponent(&self) -> Option<PlayerId> {
        self.riders.iter().find_map(|rider| match rider {
            Rider::ChosenOpponent(player)
            | Rider::SecretChosenPlayer {
                player,
                revealed: true,
            } => Some(*player),
            _ => None,
        })
    }

    /// Opponent or player chosen as this permanent entered for rules evaluation,
    /// including unrevealed [`Rider::SecretChosenPlayer`] choices.
    #[must_use]
    pub fn chosen_opponent_for_rules(&self) -> Option<PlayerId> {
        self.riders.iter().find_map(|rider| match rider {
            Rider::ChosenOpponent(player) | Rider::SecretChosenPlayer { player, .. } => {
                Some(*player)
            }
            _ => None,
        })
    }

    /// Second player chosen as this permanent entered (`EnterModifier::ChooseTwoPlayers`).
    #[must_use]
    pub fn second_chosen_player(&self) -> Option<PlayerId> {
        self.riders.iter().find_map(|rider| match rider {
            Rider::SecondChosenPlayer(player) => Some(*player),
            _ => None,
        })
    }

    /// Replaces or clears the second chosen player.
    pub fn set_second_chosen_player(&mut self, player: Option<PlayerId>) {
        self.riders
            .retain(|rider| !matches!(rider, Rider::SecondChosenPlayer(_)));
        if let Some(p) = player {
            self.riders.push(Rider::SecondChosenPlayer(p));
        }
    }

    /// Records a secret chosen player (`revealed = false`).
    pub fn set_secret_chosen_player(&mut self, player: PlayerId) {
        self.riders.retain(|rider| {
            !matches!(
                rider,
                Rider::ChosenOpponent(_) | Rider::SecretChosenPlayer { .. }
            )
        });
        self.riders.push(Rider::SecretChosenPlayer {
            player,
            revealed: false,
        });
    }

    /// Whether this permanent currently has an unrevealed secret chosen player.
    #[must_use]
    pub fn has_unrevealed_secret_chosen_player(&self) -> bool {
        self.riders.iter().any(|rider| {
            matches!(
                rider,
                Rider::SecretChosenPlayer {
                    revealed: false,
                    ..
                }
            )
        })
    }

    /// Reveals the secret chosen player if still unrevealed, returning who it was.
    pub fn reveal_secret_chosen_player(&mut self) -> Option<PlayerId> {
        for rider in &mut self.riders {
            if let Rider::SecretChosenPlayer { player, revealed } = rider
                && !*revealed
            {
                *revealed = true;
                return Some(*player);
            }
        }
        None
    }

    /// Records a secret chosen number (`revealed = false`).
    pub fn set_secret_chosen_number(&mut self, number: u8) {
        self.riders
            .retain(|rider| !matches!(rider, Rider::SecretChosenNumber { .. }));
        self.riders.push(Rider::SecretChosenNumber {
            number,
            revealed: false,
        });
    }

    /// Bitmask of numbers already chosen on this permanent (*The Toymaker's Trap*).
    #[must_use]
    pub fn used_chosen_numbers(&self) -> u32 {
        self.riders
            .iter()
            .find_map(|rider| match *rider {
                Rider::UsedChosenNumbers(mask) => Some(mask),
                _ => None,
            })
            .unwrap_or(0)
    }

    /// Marks `n` (`< 32`) as used on this permanent incarnation.
    pub fn mark_used_chosen_number(&mut self, n: u8) {
        if n >= 32 {
            return;
        }
        let bit = 1_u32 << n;
        for rider in &mut self.riders {
            if let Rider::UsedChosenNumbers(mask) = rider {
                *mask |= bit;
                return;
            }
        }
        self.riders.push(Rider::UsedChosenNumbers(bit));
    }

    /// Units of mana from Treasures carried on this permanent or trigger rider.
    #[must_use]
    pub fn treasure_mana_spent_count(&self) -> u32 {
        self.riders
            .iter()
            .find_map(|r| match r {
                Rider::TreasureManaSpent(n) => Some(*n),
                _ => None,
            })
            .unwrap_or(0)
    }

    /// Whether mana from a Treasure was spent to cast this spell/permanent.
    #[must_use]
    pub fn treasure_mana_spent(&self) -> bool {
        self.treasure_mana_spent_count() > 0
    }

    /// Packed per-mode multiplicities (`4` bits per mode `0..8`) for a modal
    /// spell cast with `can_repeat_modes: true` (`CR 700.2d`), if any.
    #[must_use]
    pub fn repeated_modes(&self) -> Option<u32> {
        self.riders.iter().find_map(|rider| match *rider {
            Rider::RepeatedModes(packed) => Some(packed),
            _ => None,
        })
    }

    /// Bitmask of distinct modes chosen inside [`Self::repeated_modes`], or `0`.
    #[must_use]
    pub fn repeated_modes_mask(&self) -> u8 {
        let Some(packed) = self.repeated_modes() else {
            return 0;
        };
        let mut mask = 0_u8;
        for i in 0..8 {
            if ((packed >> (4 * i)) & 0xF) != 0 {
                mask |= 1 << i;
            }
        }
        mask
    }

    /// "That much": damage captured when this triggered ability was put
    /// on the stack, without narrowing the event's unsigned amount.
    #[must_use]
    pub fn event_amount(&self) -> u32 {
        self.riders
            .iter()
            .find_map(|rider| match rider {
                Rider::EventAmount(amount) => Some(*amount),
                _ => None,
            })
            .unwrap_or(0)
    }

    /// Replaces the entry choice, or clears it when the permanent leaves.
    pub fn set_chosen_opponent(&mut self, opponent: Option<PlayerId>) {
        self.riders.retain(|rider| {
            !matches!(
                rider,
                Rider::ChosenOpponent(_) | Rider::SecretChosenPlayer { .. }
            )
        });
        if let Some(player) = opponent {
            self.riders.push(Rider::ChosenOpponent(player));
        }
    }

    /// Player this Aura is attached to ("enchant player" / Curses, CR 303.4b).
    #[must_use]
    pub fn attached_player(&self) -> Option<PlayerId> {
        self.riders.iter().find_map(|rider| match rider {
            Rider::AttachedToPlayer(player) => Some(*player),
            _ => None,
        })
    }

    /// Sets or clears player attachment, enforcing CR 303.4d (an Aura cannot be
    /// attached to both an object and a player).
    pub fn set_attached_player(&mut self, player: Option<PlayerId>) {
        self.riders
            .retain(|rider| !matches!(rider, Rider::AttachedToPlayer(_)));
        if let Some(p) = player {
            self.attached_to = None;
            self.riders.push(Rider::AttachedToPlayer(p));
        }
    }

    /// Whether this object is attached to an object or a player (CR 303.4b, CR 301.5b).
    #[must_use]
    pub fn is_attached(&self) -> bool {
        self.attached_to.is_some() || self.attached_player().is_some()
    }

    /// What was chosen of a modal ability on the stack, as
    /// [`ability_target_req`] reads it: the index of its one mode, or the
    /// set of an ability that chooses several (`crate::trigger_modes`).
    #[must_use]
    pub fn announced_modes(&self) -> Option<u8> {
        self.mode_index.or((self.modes != 0).then_some(self.modes))
    }

    /// Whether this spell or ability targets `id` through **either**
    /// instance of the word "target".
    ///
    /// The question "does it target this" has two lists to read since an
    /// ability could say the word twice, and a reader that asked `targets`
    /// alone would miss the second creature of a fight: ward (CR 702.21a)
    /// and "becomes the target" both trigger on *any* instance.
    #[must_use]
    pub fn targets_object(&self, id: ObjectId) -> bool {
        self.targets.contains(&id)
            || self.second_targets().contains(&id)
            || self
                .extra_target_instances()
                .iter()
                .any(|inst| inst.targets.contains(&id))
    }

    /// Additional target instances (`3rd`, `4th`, …) chosen on this object.
    #[must_use]
    pub fn extra_target_instances(&self) -> &[ExtraTargetInstance] {
        self.second.as_ref().map_or(&[], |s| s.extra.as_slice())
    }

    /// Writes the additional target instances (`3rd`, `4th`, …) on this object.
    pub fn set_extra_targets(&mut self, extra: Vec<ExtraTargetInstance>) {
        if !extra.is_empty() {
            self.second.get_or_insert_with(Default::default).extra = extra;
        } else if let Some(second) = &mut self.second {
            second.extra.clear();
            if second.targets.is_empty() && second.players.is_empty() && second.req.is_none() {
                self.second = None;
            }
        }
    }

    /// What the second instance of "target" named — empty when the ability
    /// has no second instance, and when an "up to one" was answered with none.
    #[must_use]
    pub fn second_targets(&self) -> &[ObjectId] {
        self.second.as_ref().map_or(&[], |s| s.targets.as_slice())
    }

    /// Players chosen for the second instance of the word target.
    #[must_use]
    pub fn second_target_players(&self) -> SeatSet {
        self.second
            .as_ref()
            .map_or_else(SeatSet::new, |s| s.players)
    }

    /// Sets the second instance's player targets without changing its objects.
    pub fn set_second_players(&mut self, players: SeatSet) {
        if !players.is_empty() || self.second.is_some() {
            self.second.get_or_insert_with(Default::default).players = players;
        }
    }

    /// What this spell or ability may target, if it says "target" at all.
    #[must_use]
    pub fn target_req(&self) -> Option<baylee_cards_dsl::TargetReq> {
        self.target_req.as_deref().copied()
    }

    /// Writes what this spell or ability may target.
    pub fn set_target_req(&mut self, req: Option<baylee_cards_dsl::TargetReq>) {
        self.target_req = req.map(Box::new);
    }

    /// The requirement the second instance was chosen under, if the cast
    /// wizard wrote one.
    #[must_use]
    pub fn second_target_req(&self) -> Option<baylee_cards_dsl::TargetReq> {
        self.second.as_ref().and_then(|s| s.req)
    }

    /// Writes the second instance, allocating only when there is one.
    pub fn set_second(
        &mut self,
        targets: SmallVec<[ObjectId; 1]>,
        req: Option<baylee_cards_dsl::TargetReq>,
    ) {
        let players = self.second_target_players();
        let extra = self
            .second
            .as_mut()
            .map_or_else(Vec::new, |s| std::mem::take(&mut s.extra));
        self.second =
            (!targets.is_empty() || !players.is_empty() || req.is_some() || !extra.is_empty())
                .then(|| {
                    Box::new(SecondInstance {
                        players,
                        targets,
                        req,
                        extra,
                    })
                });
    }

    /// Objects chosen for the third instance of "target" (`extra[0]`).
    #[must_use]
    pub fn third_targets(&self) -> &[ObjectId] {
        self.extra_target_instances()
            .first()
            .map_or(&[], |e| e.targets.as_slice())
    }

    /// Players chosen for the third instance of "target" (`extra[0]`).
    #[must_use]
    pub fn third_target_players(&self) -> SeatSet {
        self.extra_target_instances()
            .first()
            .map_or_else(SeatSet::new, |e| e.players)
    }

    /// Requirement recorded for the third instance of "target" (`extra[0]`).
    #[must_use]
    pub fn third_target_req(&self) -> Option<baylee_cards_dsl::TargetReq> {
        self.extra_target_instances().first().and_then(|e| e.req)
    }

    /// Sets the third instance's player targets (`extra[0]`) without changing
    /// its object targets.
    pub fn set_third_players(&mut self, players: SeatSet) {
        if !players.is_empty() || !self.extra_target_instances().is_empty() {
            let second = self.second.get_or_insert_with(Default::default);
            if second.extra.is_empty() {
                second.extra.push(ExtraTargetInstance::default());
            }
            second.extra[0].players = players;
            if second.extra.len() == 1
                && second.extra[0].targets.is_empty()
                && second.extra[0].players.is_empty()
                && second.extra[0].req.is_none()
            {
                second.extra.clear();
                if second.targets.is_empty() && second.players.is_empty() && second.req.is_none() {
                    self.second = None;
                }
            }
        }
    }

    /// Writes the third instance (`extra[0]`), allocating only when non-empty.
    pub fn set_third(
        &mut self,
        targets: SmallVec<[ObjectId; 2]>,
        req: Option<baylee_cards_dsl::TargetReq>,
    ) {
        let players = self.third_target_players();
        if !targets.is_empty() || !players.is_empty() || req.is_some() {
            let second = self.second.get_or_insert_with(Default::default);
            if second.extra.is_empty() {
                second.extra.push(ExtraTargetInstance {
                    players,
                    targets,
                    req,
                });
            } else {
                second.extra[0] = ExtraTargetInstance {
                    players,
                    targets,
                    req,
                };
            }
        } else if let Some(second) = &mut self.second {
            if second.extra.len() <= 1 {
                second.extra.clear();
            } else {
                second.extra[0] = ExtraTargetInstance::default();
            }
            if second.extra.is_empty()
                && second.targets.is_empty()
                && second.players.is_empty()
                && second.req.is_none()
            {
                self.second = None;
            }
        }
    }

    /// Creates a card-less object (token, emblem).
    #[must_use]
    pub fn new_bare(
        id: ObjectId,
        owner: PlayerId,
        kind: ObjectKind,
        base: impl Into<Arc<Characteristics>>,
    ) -> Self {
        let mut obj = Self::new_card(
            id,
            owner,
            CardRef {
                index: baylee_core::ids::CardIndex::new(0),
                print: baylee_core::ids::PrintRef::new(0),
            },
            base,
        );
        obj.card = None;
        obj.kind = kind;
        obj
    }

    /// The card and face whose printed list [`Self::abilities`] answers
    /// with, when a card prints it.
    ///
    /// The same three arms in the same order, so the two cannot disagree
    /// about which list they mean: a list of the object's own names its
    /// face beside it, a card answers with its active face, and a token or
    /// an emblem answers `None`.
    #[must_use]
    pub fn printed_face(&self) -> Option<PrintedFace> {
        if self.status.contains(Status::FACE_DOWN) {
            return None;
        }
        if self.own_abilities.is_some() {
            return self.own_origin.and_then(AbilityOrigin::printed);
        }
        // A Room with both doors locked has no rules text (CR 709.5), so it
        // names no face to read any from.
        if self.doors.is_room() && self.doors.unlocked() == 0 {
            return None;
        }
        self.card
            .and_then(|card| PrintedFace::new(card.index, self.face_index))
    }

    /// [`Self::abilities`] and [`Self::printed_face`] together — what an
    /// ability put on the stack, or a trigger, takes.
    #[must_use]
    pub fn ability_list(&self, lookup: &impl crate::state::CardLookup) -> AbilityList {
        AbilityList {
            abilities: self.abilities(lookup),
            acquisition: self.rules_acquisition(),
            printed: self.printed_face(),
            token: self.ability_token(lookup),
        }
        .with_circled_colors(
            if self.own_abilities.is_none() && !self.status.contains(Status::FACE_DOWN) {
                self.deck_choices.colors()
            } else {
                baylee_core::color::ColorSet::EMPTY
            },
        )
    }

    /// [`Self::printed_abilities`] and [`Self::printed_face`] together —
    /// what a copy made of this object takes. A copy takes copiable values
    /// (CR 707.2), and an effect that took the abilities away is not one of
    /// them.
    #[must_use]
    pub fn printed_ability_list(&self, lookup: &impl crate::state::CardLookup) -> AbilityList {
        AbilityList {
            abilities: self.printed_abilities(lookup),
            acquisition: self.rules_acquisition(),
            printed: self.printed_face(),
            token: self.ability_token(lookup),
        }
        .with_circled_colors(
            if self.own_abilities.is_none() && !self.status.contains(Status::FACE_DOWN) {
                self.deck_choices.colors()
            } else {
                baylee_core::color::ColorSet::EMPTY
            },
        )
    }

    /// Active face of this token (`TokenDef::face(self.face_index)`, CR 701.27a,
    /// CR 712.7).
    #[must_use]
    pub fn active_token(&self) -> Option<&'static baylee_cards_dsl::TokenDef> {
        self.token.map(|t| t.face(self.face_index))
    }

    /// Token whose rules this list carries, including through copies.
    #[must_use]
    pub fn ability_token(
        &self,
        lookup: &impl crate::state::CardLookup,
    ) -> Option<std::num::NonZeroU16> {
        if self.status.contains(Status::FACE_DOWN) {
            return None;
        }
        if self.own_abilities.is_some() && self.own_origin.is_some() {
            return self.own_origin.and_then(AbilityOrigin::token);
        }
        let id = lookup.token_id(self.active_token()?)?;
        id.checked_add(1).and_then(std::num::NonZeroU16::new)
    }

    /// Watermark of this physical printing's current face. It is not a copiable characteristic.
    #[must_use]
    pub fn watermark(&self) -> Option<baylee_core::ids::WatermarkId> {
        if self.status.contains(Status::FACE_DOWN) {
            return None;
        }
        self.physical_rules
            .as_ref()?
            .watermarks
            .get(usize::from(self.face_index))
            .copied()
            .flatten()
    }

    /// Whether the actual card is silver-bordered or acorn-stamped.
    #[must_use]
    pub fn is_un_card(&self) -> bool {
        self.physical_rules
            .as_ref()
            .is_some_and(|rules| rules.is_un)
    }

    /// Makes `list` this object's own abilities, and its face with it.
    pub fn take_abilities(&mut self, list: AbilityList) {
        self.riders
            .retain(|rider| !matches!(rider, Rider::RulesAcquisition(_)));
        if list.acquisition != 0 {
            self.riders.push(Rider::RulesAcquisition(list.acquisition));
        }
        self.own_origin = AbilityOrigin::new(list.printed, list.token);
        self.own_abilities = Some(list.into_bundle());
        self.refresh_chosen_name();
    }

    /// Gives up a list of the object's own, so the card underneath answers
    /// again.
    pub fn drop_own_abilities(&mut self) {
        self.own_abilities = None;
        self.own_origin = None;
        self.riders
            .retain(|rider| !matches!(rider, Rider::RulesAcquisition(_)));
        self.refresh_chosen_name();
    }

    /// Identity of the currently acquired rules, retained on stacked abilities.
    #[must_use]
    pub fn rules_acquisition(&self) -> u64 {
        self.riders
            .iter()
            .find_map(|rider| match rider {
                Rider::RulesAcquisition(acquisition) => Some(*acquisition),
                _ => None,
            })
            .unwrap_or(0)
    }

    /// The mana note owned by one acquisition of this object's linked abilities.
    #[must_use]
    pub fn activation_mana_note(
        &self,
        acquisition: u64,
    ) -> Option<([u32; 6], Option<baylee_core::ids::DamageSourceRef>)> {
        self.riders.iter().find_map(|rider| match rider {
            Rider::ActivationManaNote {
                acquisition: linked,
                mana_types,
                last_exile,
            } if *linked == acquisition => Some((*mana_types, *last_exile)),
            _ => None,
        })
    }

    /// Replace only this acquisition's mana mixture; declining a later exile
    /// deliberately leaves its previous last-exile reference untouched.
    pub(crate) fn note_activation_mana(&mut self, acquisition: u64, mana_types: [u32; 6]) {
        let last_exile = self
            .activation_mana_note(acquisition)
            .and_then(|(_, exile)| exile);
        self.riders.retain(|rider| {
            !matches!(rider, Rider::ActivationManaNote { acquisition: linked, .. } if *linked == acquisition)
        });
        self.riders.push(Rider::ActivationManaNote {
            acquisition,
            mana_types,
            last_exile,
        });
    }

    /// Update the last-exile half of an existing activation note.
    pub(crate) fn note_last_linked_exile(
        &mut self,
        acquisition: u64,
        exile: baylee_core::ids::DamageSourceRef,
    ) {
        for rider in &mut self.riders {
            if let Rider::ActivationManaNote {
                acquisition: linked,
                last_exile,
                ..
            } = rider
                && *linked == acquisition
            {
                *last_exile = Some(exile);
            }
        }
    }

    /// Store a linked choice without overwriting one an older copy still owns.
    pub(crate) fn remember_name(
        &mut self,
        acquisition: u64,
        printed: PrintedFace,
        name: baylee_core::ids::NameRef,
    ) {
        self.riders.retain(|rider| !matches!(rider, Rider::ChosenName { acquisition: previous, .. } if *previous == acquisition));
        self.riders.push(Rider::ChosenName {
            acquisition,
            printed,
            name,
        });
        self.refresh_chosen_name();
    }

    pub(crate) fn refresh_chosen_name(&mut self) {
        let current = self.rules_acquisition();
        self.chosen_name = self.riders.iter().find_map(|rider| match rider {
            Rider::ChosenName {
                acquisition,
                printed,
                ..
            } if *acquisition == current => Some(*printed),
            _ => None,
        });
    }

    /// The abilities this object actually has, whatever it is.
    ///
    /// Three sources answer to the same question and used to be asked
    /// separately at two dozen call sites: a card's active face, an emblem's
    /// stored list, and — since tokens gained rules of their own — the
    /// central token definition. Anything that wants to know what a permanent
    /// can do goes through here, so a new kind of card-less object is one
    /// arm of this match rather than a sweep through the engine.
    #[must_use]
    pub fn abilities(&self, lookup: &impl crate::state::CardLookup) -> AbilityDefs {
        // "Loses all abilities" (CR 613.1f): nothing to activate, nothing to
        // trigger, nothing to register. What already left the object — an
        // ability on the stack (CR 113.7a) — reads `printed_abilities`.
        let c = self.characteristics();
        // A land set to a basic land type (CR 305.7) loses what its own text
        // gives it too; what it makes is its new type's, through CR 305.6.
        if c.abilities_lost.is_some() || c.rules_text_lost {
            return AbilityDefs::EMPTY;
        }
        self.printed_abilities(lookup)
    }

    /// The abilities this object has before any layer-6 effect takes them
    /// away: its card's (for its face), a token's definition's, or the list a
    /// copy took (`own_abilities`).
    ///
    /// For every reader that is not asking what the object can do *now*: an
    /// ability already on the stack resolving by its index (CR 113.7a), a
    /// copy taking copiable values (CR 707.2), and a static ability's effects
    /// in the layers before 6, which apply even once the ability is gone
    /// (CR 613.6; `Engine::sync_static_effects` keeps those).
    #[must_use]
    pub fn printed_abilities(&self, lookup: &impl crate::state::CardLookup) -> AbilityDefs {
        if self.status.contains(Status::FACE_DOWN) {
            let is_morph = self
                .card
                .and_then(|c| lookup.card(c.index))
                .and_then(|d| d.faces.get(usize::from(self.face_index)))
                .is_some_and(|f| {
                    (f.morph.is_some() || f.megamorph.is_some()) && f.disguise.is_none()
                });
            return if self.zone == Zone::Exile
                || self.riders.contains(&Rider::Masked)
                || self.riders.contains(&Rider::Manifested)
                || self.riders.contains(&Rider::TurnedFaceDown)
                || is_morph
            {
                AbilityDefs::EMPTY
            } else {
                AbilityDefs::Static(crate::engine::disguise::WARD)
            };
        }
        // An emblem has no card, and a copy has one it must not answer with.
        if let Some(abilities) = &self.own_abilities {
            return AbilityDefs::Shared(abilities.clone());
        }
        if let Some(card) = self.card {
            return AbilityDefs::Static(lookup.card(card.index).map_or(&[], |def| {
                if self.doors.is_room() {
                    // A locked half has no rules text (CR 709.5).
                    def.door_abilities(self.doors.unlocked())
                } else {
                    def.abilities_for_face(self.face_index as usize)
                }
            }));
        }
        AbilityDefs::Static(self.active_token().map_or(&[], |token| token.abilities))
    }

    /// Mutable access to the base, splitting the sharing if anyone else
    /// holds it.
    ///
    /// The only way to write a base. Going through `Arc::make_mut` is what
    /// makes sharing safe: a clone of the game state, or a token that took
    /// its base from the permanent it copies, keeps reading the old values
    /// while the writer gets its own copy.
    pub fn base_mut(&mut self) -> &mut Characteristics {
        Arc::make_mut(&mut self.base)
    }

    /// Permission to inspect a face-down card in exile (CR 406.3).
    #[must_use]
    pub fn may_look_at_exile(&self, player: PlayerId) -> bool {
        self.riders.iter().any(
            |rider| matches!(rider, Rider::ExileVisibility { seen, .. } if seen.contains(player)),
        )
    }

    /// The card a face-down object is on its other side, as its own object.
    pub(crate) fn turned_up(&self) -> Option<Self> {
        let mut card = self.clone();
        card.base = card.original_base.take()?;
        card.status.remove(Status::FACE_DOWN);
        card.cache.clear();
        Some(card)
    }

    /// Physical component stored under another permanent, not a separate rules object.
    #[must_use]
    pub fn is_merged_component(&self) -> bool {
        self.riders
            .iter()
            .any(|r| matches!(r, Rider::MergedInto(_)))
    }

    /// Whether this object is a card: "a Magic card or an object
    /// represented by a Magic card" (CR 108.2), which is what text means by
    /// "card".
    ///
    /// A token is not one (CR 108.2b), nor is an emblem or an ability on the
    /// stack, and none of them has a card behind it. A copy of a card or of
    /// a spell is not one either (CR 109.1 names "a card" and "a copy of a
    /// card" as different objects), and it does carry the copied card, so
    /// its [`Rider::SpellCopy`] is what tells it apart. Both kinds cease to
    /// exist outside the battlefield and the stack (CR 704.5d, 704.5e), but
    /// not before a projection or a trigger may have looked at them there.
    #[must_use]
    pub fn is_card(&self) -> bool {
        if let Some(token) = self.riders.iter().find_map(|r| match r {
            Rider::MergedToken(token) => Some(*token),
            _ => None,
        }) {
            return !token;
        }
        self.card.is_some() && !self.riders.contains(&Rider::SpellCopy)
    }

    /// Current characteristics.
    ///
    /// Returns the layer-projected cache when it has been computed (the
    /// engine refreshes caches after every effect-set change), otherwise
    /// the copiable base.
    #[must_use]
    pub fn characteristics(&self) -> &Characteristics {
        self.cache.value().unwrap_or(&self.base)
    }

    /// Whether a counter effect would counter this spell (CR 701.6a).
    ///
    /// Two things say it can't be countered: the printed keyword, read off
    /// the projection so a spell granted it is covered too, and the rider
    /// that mana spent on it can attach (Cavern of Souls). The engine used to
    /// read each in one place only — the keyword at targeting, the rider at
    /// resolution — so a spell with the keyword was countered by ward and
    /// could not be copied, and neither was ever the rule (#243).
    ///
    /// It is asked only when the counter resolves. Being uncounterable never
    /// narrows what may target the spell. The Gatherer ruling on Abrupt Decay
    /// (2021-03-19) says a counterspell may still target it, and anything
    /// else the counterspell does still happens.
    #[must_use]
    pub fn can_be_countered(&self) -> bool {
        !self
            .characteristics()
            .keywords
            .contains(baylee_cards_dsl::KeywordSet::UNCOUNTERABLE)
            && !self.riders.contains(&Rider::Uncounterable)
    }

    /// Sets the controller permanently: both the value everyone reads and
    /// the one a layer-2 effect falls back to when it ends.
    ///
    /// The one way to hand a permanent over for good. Assigning
    /// [`GameObject::controller`] directly would be undone by the next
    /// layer refresh.
    pub const fn set_controller(&mut self, player: PlayerId) {
        self.controller = player;
        self.base_controller = player;
    }

    /// The card type this permanent chose as it entered
    /// ([`Rider::ChosenCardType`]), if it chose one.
    #[must_use]
    pub fn chosen_card_type(&self) -> Option<baylee_core::types::TypeSet> {
        self.riders.iter().find_map(|rider| match rider {
            Rider::ChosenCardType(card_type) => Some(*card_type),
            _ => None,
        })
    }

    /// Record the card type chosen as this permanent entered, replacing any
    /// earlier answer of this incarnation.
    pub fn set_chosen_card_type(&mut self, card_type: baylee_core::types::TypeSet) {
        self.riders
            .retain(|rider| !matches!(rider, Rider::ChosenCardType(_)));
        self.riders.push(Rider::ChosenCardType(card_type));
    }

    /// The second basic land type chosen as this permanent entered
    /// ([`Rider::SecondChosenSubtype`]), if it chose one.
    #[must_use]
    pub fn second_chosen_subtype(&self) -> Option<baylee_core::ids::SubtypeId> {
        self.riders.iter().find_map(|rider| match rider {
            Rider::SecondChosenSubtype(subtype) => Some(*subtype),
            _ => None,
        })
    }

    /// Publicly visible bounded integer last chosen for this permanent's active
    /// rules acquisition ([`Rider::ChosenNumber`] or a revealed
    /// [`Rider::SecretChosenNumber`]).
    ///
    /// Unrevealed secret choices return `None` so public board views
    /// (`PublicObject`) never leak hidden choices; rules-internal evaluation
    /// uses [`Self::chosen_number_for_rules`].
    #[must_use]
    pub fn chosen_number(&self) -> Option<u8> {
        let acquisition = self.rules_acquisition();
        self.riders.iter().find_map(|rider| match rider {
            Rider::ChosenNumber {
                acquisition: linked,
                number,
            } if *linked == acquisition => Some(*number),
            Rider::SecretChosenNumber {
                number,
                revealed: true,
            } => Some(*number),
            _ => None,
        })
    }

    /// The bounded integer chosen for this permanent for rules evaluation,
    /// including unrevealed [`Rider::SecretChosenNumber`] choices.
    #[must_use]
    pub fn chosen_number_for_rules(&self) -> Option<u8> {
        let acquisition = self.rules_acquisition();
        self.riders.iter().find_map(|rider| match rider {
            Rider::ChosenNumber {
                acquisition: linked,
                number,
            } if *linked == acquisition => Some(*number),
            Rider::SecretChosenNumber { number, .. } => Some(*number),
            _ => None,
        })
    }
}

#[cfg(test)]
mod object_tests {
    use super::{CounterKind, Counters, Status};

    // ---- counters ------------------------------------------------------

    #[test]
    fn a_counter_nobody_put_there_reads_as_none_of_it() {
        let counters = Counters::default();
        assert!(counters.is_empty());
        assert_eq!(counters.get(CounterKind::Time), 0);
        assert_eq!(counters.iter().count(), 0);
    }

    #[test]
    fn adding_returns_the_new_total_and_accumulates() {
        let mut counters = Counters::default();
        assert_eq!(counters.add(CounterKind::Time, 2), 2);
        assert_eq!(counters.add(CounterKind::Time, 3), 5);
        assert_eq!(counters.get(CounterKind::Time), 5);
        assert_eq!(counters.iter().count(), 1, "one kind is one entry");
    }

    #[test]
    fn adding_saturates_rather_than_wrapping() {
        // A wrap here is the worst kind of rules bug: a pile of counters
        // large enough to matter would read as none at all, and every
        // check against it would pass for the wrong reason.
        let mut counters = Counters::default();
        counters.set(CounterKind::Time, u16::MAX);
        assert_eq!(counters.add(CounterKind::Time, 1), u16::MAX);
        assert_eq!(counters.get(CounterKind::Time), u16::MAX);
    }

    #[test]
    fn setting_a_kind_to_zero_removes_it_instead_of_storing_a_zero() {
        // A stored zero would make `is_empty` lie and hand `iter` a pair
        // that a client would draw as a counter nobody has.
        let mut counters = Counters::default();
        counters.add(CounterKind::Time, 4);
        counters.set(CounterKind::Time, 0);
        assert!(counters.is_empty());
        assert_eq!(counters.get(CounterKind::Time), 0);
        assert_eq!(counters.iter().count(), 0);
    }

    #[test]
    fn setting_zero_on_a_kind_that_was_never_there_stores_nothing() {
        let mut counters = Counters::default();
        counters.set(CounterKind::Lore, 0);
        assert!(counters.is_empty());
    }

    #[test]
    fn set_overwrites_where_add_accumulates() {
        let mut counters = Counters::default();
        counters.add(CounterKind::Lore, 2);
        counters.set(CounterKind::Lore, 1);
        assert_eq!(counters.get(CounterKind::Lore), 1);
    }

    #[test]
    fn two_kinds_of_counter_are_kept_apart() {
        let mut counters = Counters::default();
        counters.add(CounterKind::Time, 1);
        counters.add(CounterKind::Lore, 3);
        assert_eq!(counters.get(CounterKind::Time), 1);
        assert_eq!(counters.get(CounterKind::Lore), 3);
        assert_eq!(counters.iter().count(), 2);
        counters.set(CounterKind::Time, 0);
        assert_eq!(
            counters.get(CounterKind::Lore),
            3,
            "removing one kept the other"
        );
        assert!(!counters.is_empty());
    }

    // ---- status flags --------------------------------------------------

    /// The five flags a permanent can wear, so a test can say "each" and a
    /// sixth one added to `Status` is one line away from being covered.
    const FLAGS: [(&str, Status); 5] = [
        ("tapped", Status::TAPPED),
        ("face down", Status::FACE_DOWN),
        ("phased out", Status::PHASED_OUT),
        ("flipped", Status::FLIPPED),
        ("phased out indirectly", Status::PHASED_OUT_INDIRECTLY),
    ];

    #[test]
    fn each_flag_is_a_bit_of_its_own() {
        // If two of these shared a bit, tapping a permanent would phase it
        // out, and every test that only ever set one flag would pass.
        for (name, flag) in FLAGS {
            assert_eq!(flag.bits().count_ones(), 1, "{name} is not a single bit");
            for (other_name, other) in FLAGS {
                if name != other_name {
                    assert_eq!(
                        flag.bits() & other.bits(),
                        0,
                        "{name} and {other_name} overlap"
                    );
                }
            }
        }
    }

    #[test]
    fn nothing_is_set_on_a_fresh_status_and_everything_contains_nothing() {
        assert_eq!(Status::NONE.bits(), 0);
        for (name, flag) in FLAGS {
            assert!(!Status::NONE.contains(flag), "a fresh status is {name}");
            assert!(flag.contains(Status::NONE), "{name} should contain nothing");
        }
    }

    #[test]
    fn contains_asks_for_all_the_bits_and_not_for_any_of_them() {
        // The distinction that decides whether "is this tapped *and* face
        // down" can be asked in one call. An `any` reading would say yes
        // to a permanent that is merely tapped.
        let mut tapped = Status::NONE;
        tapped.insert(Status::TAPPED);

        let mut both = Status::NONE;
        both.insert(Status::TAPPED);
        both.insert(Status::FACE_DOWN);

        assert!(tapped.contains(Status::TAPPED));
        assert!(!tapped.contains(Status::FACE_DOWN));
        assert!(!tapped.contains(both), "one of two bits is not both");
        assert!(both.contains(tapped), "both bits include either");
        assert!(both.contains(Status::FACE_DOWN));
    }

    #[test]
    fn inserting_a_flag_twice_is_inserting_it_once() {
        let mut once = Status::NONE;
        once.insert(Status::PHASED_OUT);
        let mut twice = Status::NONE;
        twice.insert(Status::PHASED_OUT);
        twice.insert(Status::PHASED_OUT);
        assert_eq!(once.bits(), twice.bits());
    }

    #[test]
    fn removing_one_flag_leaves_the_others_standing() {
        let mut status = Status::NONE;
        for (_, flag) in FLAGS {
            status.insert(flag);
        }
        status.remove(Status::FACE_DOWN);
        assert!(!status.contains(Status::FACE_DOWN));
        assert!(status.contains(Status::TAPPED));
        assert!(status.contains(Status::PHASED_OUT));
        assert!(status.contains(Status::FLIPPED));
    }

    #[test]
    fn removing_a_flag_that_was_not_set_changes_nothing() {
        let mut status = Status::NONE;
        status.insert(Status::TAPPED);
        let before = status.bits();
        status.remove(Status::FLIPPED);
        assert_eq!(status.bits(), before);
    }

    #[test]
    fn removing_everything_returns_to_nothing() {
        let mut status = Status::NONE;
        for (_, flag) in FLAGS {
            status.insert(flag);
        }
        for (_, flag) in FLAGS {
            status.remove(flag);
        }
        assert_eq!(status.bits(), Status::NONE.bits());
    }

    #[test]
    fn a_player_is_shown_the_four_statuses_and_not_how_it_phased_out() {
        for (name, flag) in FLAGS {
            let mut status = Status::NONE;
            status.insert(flag);
            let shown = flag != Status::PHASED_OUT_INDIRECTLY;
            assert_eq!(
                status.public().contains(flag),
                shown,
                "{name}: shown is {shown}"
            );
        }
        let mut indirect = Status::NONE;
        indirect.insert(Status::PHASED_OUT);
        indirect.insert(Status::PHASED_OUT_INDIRECTLY);
        assert_eq!(
            indirect.public().bits(),
            Status::PHASED_OUT.bits(),
            "an Aura phased out with its creature shows as phased out"
        );
    }
}

#[cfg(test)]
mod provenance_tests {
    use super::*;
    #[test]
    fn card_and_token_origins_are_compact_and_never_alias() {
        assert_eq!(size_of::<Option<AbilityOrigin>>(), 4);
        for index in [0, 1, 4096, 65534] {
            let token = std::num::NonZeroU16::new(index + 1).unwrap();
            let origin = AbilityOrigin::new(None, Some(token)).unwrap();
            assert_eq!(origin.token(), Some(token));
            assert_eq!(origin.printed(), None);
            let face = PrintedFace::new(CardIndex::new(u32::from(index)), 1).unwrap();
            let card = AbilityOrigin::new(Some(face), None).unwrap();
            assert_eq!(card.printed(), Some(face));
            assert_eq!(card.token(), None);
        }
        assert_eq!(AbilityOrigin::new(None, None), None);
    }
}

#[cfg(test)]
mod counter_zero_tests {
    use super::{CounterKind, Counters};
    #[test]
    fn adding_zero_preserves_the_canonical_counter_set() {
        let mut counters = Counters::default();
        assert_eq!(counters.add(CounterKind::Charge, 0), 0);
        assert!(counters.is_empty());
        assert_eq!(counters.add(CounterKind::Charge, 3), 3);
        assert_eq!(counters.add(CounterKind::Charge, 0), 3);
        assert_eq!(counters.iter().count(), 1);
        counters.set(CounterKind::Charge, 0);
        assert!(counters.is_empty());
    }
}
