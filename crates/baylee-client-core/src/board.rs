//! The render model: a [`PlayerView`] turned into something a renderer can
//! draw without making any rules decisions of its own.
//!
//! # Grouping, and when it is not allowed
//!
//! A token deck can put sixty identical creatures on the table. Drawing sixty
//! cards is unreadable and slow; drawing one card with a `×60` badge is both
//! readable and cheap. The whole risk of that trade is *hiding a difference
//! that mattered*, so grouping here is conservative in three independent
//! ways:
//!
//! - Face-down cards never share a pile. Other identical permanents pile
//!   from two, on every lane. [`PermanentFan`] temporarily opens one such
//!   pile for individual inspection, keeping large token armies bounded.
//! - Objects only merge when every visible property matches — the same name,
//!   power, toughness, damage, counters, tap state, and controller
//!   ([`baylee_view::PublicObject::summary_key`]).
//! - Objects that carry individual identity never merge at all, however
//!   identical they look: anything attacking, blocking, enchanted, equipped,
//!   or targeted by something on the stack stays its own card. Those are
//!   exactly the permanents a player is about to make a decision about.
//!
//! The result is that collapsing can shorten the board but can never change
//! what a player would conclude from it.

use crate::cardplate::BadgePlace;
use crate::images::{ArtSize, Face, ImageKey};
use crate::interaction::CombatFocus;
use crate::layout::{Gap, LaneKind, LanePacking, PileKind, SeatSlot, pack_gaps, pile_reach};
use crate::suspended::time_of;
use baylee_core::ids::{CardIndex, ObjectId, PlayerId};
use baylee_core::types::{SupertypeSet, TypeSet};
use baylee_view::{CounterEntry, ObjectStatus, PlayerView, PublicObject, RulesFace, TargetRef};
use std::collections::{HashMap, HashSet};

mod lookup;
mod permanent_fan;
pub use lookup::Lookup;
pub use permanent_fan::PermanentFan;

/// Keyword bits the client renders as icons.
///
/// Mirrors `baylee_cards_dsl::KeywordSet`; a test pins the two together so a
/// renumbering in the DSL cannot silently change which icon is drawn.
pub mod keyword_bits {
    /// Flying.
    pub const FLYING: u128 = 1 << 0;
    /// First strike.
    pub const FIRST_STRIKE: u128 = 1 << 1;
    /// Double strike.
    pub const DOUBLE_STRIKE: u128 = 1 << 2;
    /// Deathtouch.
    pub const DEATHTOUCH: u128 = baylee_view::DEATHTOUCH_BIT;
    /// Haste.
    pub const HASTE: u128 = 1 << 4;
    /// Hexproof.
    pub const HEXPROOF: u128 = 1 << 5;
    /// Indestructible.
    pub const INDESTRUCTIBLE: u128 = 1 << 6;
    /// Lifelink.
    pub const LIFELINK: u128 = 1 << 7;
    /// Menace.
    pub const MENACE: u128 = 1 << 8;
    /// Reach.
    pub const REACH: u128 = 1 << 9;
    /// Trample.
    pub const TRAMPLE: u128 = 1 << 10;
    /// Vigilance.
    pub const VIGILANCE: u128 = 1 << 11;
    /// Defender.
    pub const DEFENDER: u128 = 1 << 12;
    /// Shroud (CR 702.18): no player may target it, its controller included.
    pub const SHROUD: u128 = 1 << 14;
    /// Prowess.
    ///
    /// The one mark on the strip that is not a combat keyword. It is here
    /// because it is a keyword a creature *is* — a printed word on the card
    /// that changes what it does — and because a player who casts a spell
    /// wants to see which of their creatures just grew.
    pub const PROWESS: u128 = 1 << 23;
}

/// A keyword worth an icon on a card face, in display order.
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum KeywordBadge {
    /// Flying.
    Flying,
    /// First strike.
    FirstStrike,
    /// Double strike.
    DoubleStrike,
    /// Deathtouch.
    Deathtouch,
    /// Haste.
    Haste,
    /// Hexproof.
    Hexproof,
    /// Shroud.
    Shroud,
    /// Indestructible.
    Indestructible,
    /// Lifelink.
    Lifelink,
    /// Menace.
    Menace,
    /// Reach.
    Reach,
    /// Trample.
    Trample,
    /// Vigilance.
    Vigilance,
    /// Defender.
    Defender,
    /// Prowess.
    Prowess,
}

impl KeywordBadge {
    /// A one- or two-letter glyph for the badge row.
    #[must_use]
    pub const fn glyph(self) -> &'static str {
        match self {
            Self::Flying => "F",
            Self::FirstStrike => "FS",
            Self::DoubleStrike => "DS",
            Self::Deathtouch => "DT",
            Self::Haste => "H",
            Self::Hexproof => "HX",
            Self::Shroud => "SH",
            Self::Indestructible => "IN",
            Self::Lifelink => "LL",
            Self::Menace => "MN",
            Self::Reach => "R",
            Self::Trample => "T",
            Self::Vigilance => "V",
            Self::Defender => "D",
            Self::Prowess => "PW",
        }
    }

    /// Every badge, in display order.
    pub const ALL: [Self; 15] = [
        Self::Flying,
        Self::FirstStrike,
        Self::DoubleStrike,
        Self::Deathtouch,
        Self::Haste,
        Self::Hexproof,
        Self::Shroud,
        Self::Indestructible,
        Self::Lifelink,
        Self::Menace,
        Self::Reach,
        Self::Trample,
        Self::Vigilance,
        Self::Defender,
        Self::Prowess,
    ];

    /// The engine's keyword bit this badge stands for.
    ///
    /// The one direction that was missing: the card surface has to go the
    /// other way — "which bit is the mark in slot three" — and a second table
    /// spelling that out would be a second place for the numbering to be
    /// wrong in.
    #[must_use]
    pub const fn bit(self) -> u128 {
        use keyword_bits as k;
        match self {
            Self::Flying => k::FLYING,
            Self::FirstStrike => k::FIRST_STRIKE,
            Self::DoubleStrike => k::DOUBLE_STRIKE,
            Self::Deathtouch => k::DEATHTOUCH,
            Self::Haste => k::HASTE,
            Self::Hexproof => k::HEXPROOF,
            Self::Shroud => k::SHROUD,
            Self::Indestructible => k::INDESTRUCTIBLE,
            Self::Lifelink => k::LIFELINK,
            Self::Menace => k::MENACE,
            Self::Reach => k::REACH,
            Self::Trample => k::TRAMPLE,
            Self::Vigilance => k::VIGILANCE,
            Self::Defender => k::DEFENDER,
            Self::Prowess => k::PROWESS,
        }
    }

    /// Decodes the badges present in a keyword bitset, in display order.
    #[must_use]
    pub fn from_bits(bits: u128) -> Vec<Self> {
        Self::ALL
            .into_iter()
            .filter(|badge| bits & badge.bit() != 0)
            .collect()
    }
}

/// Which lane a permanent belongs to.
///
/// A permanent can be several types at once (an artifact creature, a creature
/// land). It is placed where the player will look for it: combat first, then
/// the mana base, then everything else.
#[must_use]
pub fn lane_of(types: TypeSet) -> LaneKind {
    if types.contains(TypeSet::CREATURE) {
        LaneKind::Creatures
    } else if types.contains(TypeSet::LAND) {
        LaneKind::Lands
    } else {
        LaneKind::Support
    }
}

/// Which part of its row a card stands in (#263).
///
/// The owner asked for cards grouped with thought: "first in the centre,
/// then two, then three columns: left, centre, right". A row lays its
/// sections out in that order, a section without cards takes no room, and
/// the row stays centred as a whole, so one kind of card sits in the middle
/// and each further kind opens a column beside it. Every row reads the same
/// way: the many on the left, the ordinary in the centre, the singular and
/// the used on the right.
///
/// Decided by what a card *is*, never by what it is doing: tapping,
/// attacking, summoning sickness or a pump moves no card between sections,
/// or a row would reshuffle every turn. Left and right are the seat's own,
/// as in paper, because a chair at a ring's side has no "viewer's right".
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Debug)]
pub enum Section {
    /// Tokens; on the land row, the basic lands.
    Left,
    /// Everything ordinary; on the land row, the lands that only make mana.
    Centre,
    /// Legends, planeswalkers and battles, a commander outermost; on the
    /// land row, the lands a player uses for more than mana.
    Right,
}

/// Where `obj` stands in its row `kind`, and its rank inside that section:
/// the basics in WUBRG order, a commander after every other legend. Cards of
/// one rank stand by name, then id.
///
/// A token land is a land here: what a land is for decides its place.
fn section_of(obj: &PublicObject, kind: LaneKind, reg: Registry<'_>) -> (Section, u8) {
    if kind == LaneKind::Lands {
        if obj.supertypes.contains(SupertypeSet::BASIC) {
            return (Section::Left, basic_rank(obj));
        }
        let utility = obj.rules.is_some_and(|face| (reg.utility_land)(face));
        return (
            if utility {
                Section::Right
            } else {
                Section::Centre
            },
            0,
        );
    }
    if provenance_of(obj, reg) == Provenance::Token {
        (Section::Left, 0)
    } else if obj.commander {
        (Section::Right, 1)
    } else if obj.supertypes.contains(SupertypeSet::LEGENDARY)
        || obj
            .types
            .intersects(TypeSet::PLANESWALKER.union(TypeSet::BATTLE))
    {
        (Section::Right, 0)
    } else {
        (Section::Centre, 0)
    }
}

/// A basic land's place in WUBRG by its basic land type, and one without
/// one (Wastes) after the five.
fn basic_rank(obj: &PublicObject) -> u8 {
    use baylee_core::generated::subtypes::land;
    [
        land::PLAINS,
        land::ISLAND,
        land::SWAMP,
        land::MOUNTAIN,
        land::FOREST,
    ]
    .iter()
    .zip(0u8..)
    .find_map(|(&kind, rank)| obj.subtypes.contains(kind).then_some(rank))
    .unwrap_or(5)
}

/// Why an object may not be merged into a group.
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum Individual {
    /// It is attacking.
    Attacking,
    /// It is blocking.
    Blocking,
    /// It is being attacked into and is blocked.
    Blocked,
    /// It has an aura, equipment, or fortification attached.
    HasAttachments,
    /// It is itself attached to something.
    Attached,
    /// Something on the stack targets it.
    Targeted,
    /// Chosen in an in-progress simultaneous APNAP sequence (CR 101.4b).
    Chosen,
    /// It bears its controller's Ring (CR 701.54a), which its identical twin
    /// does not.
    RingBearer,
}

/// What the answer being built says about one permanent, before it is sent.
///
/// A proposal splits a group the way a sent declaration does, so the card a
/// player clicked shows exactly what has been declared: three of twelve
/// Soldiers sent at a seat are a `×3` stepping forward beside a `×9`, not
/// one card standing for twelve that looks as if all of them attack.
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum Proposal {
    /// Paired in a combat declaration: an attacker with what it is sent at,
    /// a blocker with the attacker it stands in front of.
    Combat(CombatFocus),
    /// One of the objects a choice is being answered with.
    Picked,
    /// A permanent the mana plan on offer would tap (#263): with lands
    /// piling on any row, five Forests paying `{G}` are a lit `×1` beside a
    /// dark `×4`, not one lit card that says all five are being spent.
    Spent,
    /// A permanent staged to pay an open payment window (`paystage`): not
    /// tapped yet — nothing is sent before Go — and drawn as if it were, so
    /// the board shows what the payment will leave. Taken back with a click
    /// or `Esc` until the payment is sent.
    Staged,
}

/// One drawable card, which may stand for several identical permanents.
//
// Four independent facts about one card, not a state machine: a token can be
// summoning-sick, a commander can be activatable, and every combination of the
// four occurs. The same reasoning as [`SeatPod`] below — a bitfield would
// obscure them at every use site, and there is no state a card is *in* here.
#[allow(clippy::struct_excessive_bools)]
#[derive(Clone, PartialEq, Debug)]
pub struct CardGroup {
    /// The object actually drawn and interacted with.
    pub representative: ObjectId,
    /// Every object in the group, including the representative, in id order.
    pub members: Vec<ObjectId>,
    /// Display name.
    pub name: String,
    /// Projected power, for creatures.
    pub power: Option<i16>,
    /// Projected toughness, for creatures.
    pub toughness: Option<i16>,
    /// The power and toughness the print the card is drawn on says, before
    /// any continuous effect — what the corner plate is standing on top of.
    ///
    /// The registry's box of the face [`art_of`] draws ([`printed_of`]),
    /// else the view's base: a copy's base is the copied card's (CR 706.2),
    /// and a copy changed by its own rules is drawn on a print whose box says
    /// another body (an eternalized Fanatic of Rhonas, 4/4 on a 1/4 print).
    /// In `ObjectSummaryKey` too, for loyalty's reason: it is drawn, so a
    /// printed 3/3 and a 2/2 under an anthem must not pile up.
    pub base_power: Option<i16>,
    /// The toughness half of it.
    pub base_toughness: Option<i16>,
    /// Marked damage.
    pub damage: u16,
    /// A planeswalker's loyalty, which is its life total rather than a counter.
    ///
    /// In the grouping key too (`ObjectSummaryKey`), because it is drawn: two
    /// walkers of one name on one board differ by exactly this, and a stack of
    /// them would otherwise wear one of the two numbers and lie about the other.
    pub loyalty: Option<u16>,
    /// Status bits.
    pub status: ObjectStatus,
    /// Counters on the representative — identical for every member by
    /// construction.
    pub counters: Vec<CounterEntry>,
    /// Keyword icons.
    pub badges: Vec<KeywordBadge>,
    /// Card art, when the seat may know what the card is.
    pub art: Option<ImageKey>,
    /// What is under the card, when it is not the card being drawn.
    ///
    /// This was `is_token: bool`, computed as `card.is_none()` and read by
    /// nothing, which is the only reason it was never wrong out loud: `card`
    /// is also `None` for a face-down permanent a seat may not look at, so
    /// every opponent's morph was a token in the model.
    /// [`provenance_of`] is where that is decided now, and it says which of
    /// the two noes this is.
    pub provenance: Provenance,
    /// The card *under* a copy, when the card being drawn is not it.
    ///
    /// Constant across a group without any help: `ObjectSummaryKey` already
    /// carries the physical card, so a Spark Double and a Clone both wearing
    /// Llanowar Elves are two groups and not one, and every member of a group
    /// is the same piece of cardboard.
    pub original: Option<ImageKey>,
    /// Whether this creature came under its controller's control too
    /// recently to attack or to tap: [`asleep`], the strip's moon.
    pub summoning_sick: bool,
    /// Whether *every* permanent in the group has an ability the engine
    /// listed as activatable right now.
    ///
    /// All, not any, and deliberately: the card drawn is one card standing
    /// for several, so a cue that meant "at least one of these could do
    /// something" would light up a card that cannot. Merged permanents are
    /// identical by construction, so in practice the two agree — this is
    /// what keeps them agreeing when they stop being identical.
    pub activatable: bool,
    /// Whether this is one of its owner's commanders (CR 903.3).
    ///
    /// Not an `all`/`any` question like [`Self::activatable`] above it:
    /// `ObjectSummaryKey` carries the same bit, so a commander never shares a
    /// group with an ordinary copy of itself in the first place, and every
    /// member of a group answers this the same way.
    pub commander: bool,
    /// Whether it is a player's Ring-bearer (CR 701.54a). The view says so on
    /// the seat, so a bearer never merges ([`Individual::RingBearer`]) and
    /// the card group is told once the view is at hand.
    pub ring_bearer: bool,
    /// Why this card was kept separate, if it was.
    pub individual: Option<Individual>,
    /// What the answer being built says about every member, if anything.
    ///
    /// The same for all of them by construction: it is part of what a group
    /// is merged on (`group_objects`).
    pub proposed: Option<Proposal>,
    /// Which part of its row the card stands in. The same for every member:
    /// it is read off characteristics `ObjectSummaryKey` merges on.
    pub section: Section,
    /// The auras, equipment and fortifications lying tucked under this card
    /// (#305), in the order they hang off it: what is attached to it first,
    /// then what is attached to those. Each is a card of its own
    /// ([`Individual::Attached`]) standing in this card's section, and none
    /// of them stands in a row: they move with this card between sections
    /// and rows because they are drawn from it. A card with anything here is
    /// never merged ([`Individual::HasAttachments`]), so this is only ever
    /// filled on a group of one.
    pub attached: Vec<CardGroup>,
}

impl CardGroup {
    /// How many permanents this card stands for.
    #[must_use]
    pub fn count(&self) -> usize {
        self.members.len()
    }

    /// Whether the card needs a count badge.
    #[must_use]
    pub fn is_stack(&self) -> bool {
        self.members.len() > 1
    }

    /// Total power the group contributes, used for threat arithmetic.
    #[must_use]
    pub fn total_power(&self) -> i32 {
        i32::from(self.power.unwrap_or(0)) * self.members.len() as i32
    }

    /// This card and the cards tucked under it, this one first: every card
    /// drawn for this place in the row.
    pub fn with_attached(&self) -> impl Iterator<Item = &Self> {
        std::iter::once(self).chain(self.attached.iter())
    }
}

/// One row of a seat's board.
#[derive(Clone, PartialEq, Debug)]
pub struct Lane {
    /// Which row.
    pub kind: LaneKind,
    /// Cards, already grouped and deterministically ordered.
    pub groups: Vec<CardGroup>,
}

impl Lane {
    /// How the row packs into its lane at `slot`: its sections apart, the
    /// gap after every merged card whose count badge stands beside it held
    /// at a whole cell ([`crate::layout::HELD_PITCH`]), room left of every
    /// pile for the cards under it ([`pile_reach`]), and a row that does not
    /// fit that way scrolls ([`LanePacking::overflowing`]). Packed in the
    /// pod's own units ([`SeatSlot::reach`]): on a scaled pod (a Turntable's
    /// side mat) its offsets are drawn at [`SeatSlot::scale`] by the caller.
    #[must_use]
    pub fn pack(&self, slot: &SeatSlot) -> LanePacking {
        self.pack_at(
            slot.lane_width() / (slot.scale.max(1e-3) * slot.battlefield_card_scale()),
            slot.badge_place(),
        )
    }

    /// [`Self::pack`] into a lane `width` wide whose badges stand at
    /// `place`.
    #[must_use]
    pub fn pack_at(&self, width: f32, place: BadgePlace) -> LanePacking {
        let reach: Vec<f32> = self.groups.iter().map(|g| pile_reach(g.count())).collect();
        pack_gaps(&self.gaps(place), &reach, width)
    }

    /// What lies after each of the row's cards: the air between sections
    /// where the next card stands in another one, else a held cell after a
    /// card that may wear a badge — a merged card's count, or the mark of a
    /// host whose row folds what is under it out of sight (#305) — where
    /// the badge stands beside it, and nothing where the badges stand over
    /// their cards, unless the next card has cards tucked under it, whose
    /// names peek out over the row's top edge where that badge stands.
    #[must_use]
    pub fn gaps(&self, place: BadgePlace) -> Vec<Gap> {
        self.groups
            .iter()
            .enumerate()
            .map(|(i, group)| {
                let next = self.groups.get(i + 1);
                let badged = group.is_stack() || !group.attached.is_empty();
                if next.is_some_and(|next| next.section != group.section) {
                    Gap::Section
                } else if badged
                    && (place == BadgePlace::Beside
                        || next.is_some_and(|next| !next.attached.is_empty()))
                {
                    Gap::Held
                } else {
                    Gap::Free
                }
            })
            .collect()
    }

    /// Total number of permanents represented, counting group members.
    #[must_use]
    pub fn permanent_count(&self) -> usize {
        self.groups
            .iter()
            .flat_map(CardGroup::with_attached)
            .map(CardGroup::count)
            .sum()
    }
}

/// A one-line reading of what a seat can do to you.
///
/// This is the answer to "eight opponents, forty permanents each, and I have
/// thirty seconds": the numbers a player would otherwise compute by hand, kept
/// next to the seat so an unfocused pod is still informative.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub struct ThreatSummary {
    /// Combined power of untapped creatures — what could attack you.
    pub attack_power: i32,
    /// Untapped creatures without defender — potential attackers.
    pub potential_attackers: u32,
    /// Creatures able to block, ignoring evasion.
    pub potential_blockers: u32,
    /// Untapped lands — a rough read on open interaction.
    pub open_mana: u32,
    /// Cards in hand.
    pub cards_in_hand: u32,
    /// Creatures with flying or reach, which decides whether your fliers get
    /// through.
    pub air_defence: u32,
}

/// One card of a pile's hover fan.
///
/// Not a [`CardGroup`], for the reason a [`ZonePile`] is not one: a card
/// lying in a graveyard has no interaction state at all. What a fan wants of
/// it is a face, a name for a reader, and the id the ordinary hover preview
/// is addressed by.
#[derive(Clone, PartialEq, Eq, Debug)]
pub struct FannedCard {
    /// The object, so hovering one card of the fan previews *that* card
    /// through the machinery the battlefield already uses.
    pub object: ObjectId,
    /// Its picture, or `None` for a token — which has no printing to draw.
    /// The slot is still a card of the fan: a token in a graveyard is really
    /// there until a state-based action removes it (CR 111.7), and a fan that
    /// skipped it would say the pile is shallower than it is.
    pub art: Option<ImageKey>,
    /// Its projected name, for the badge and for a reader.
    pub name: String,
    /// The time counters on it, where it is a suspended card
    /// ([`crate::suspended::time_of`]): the numbers standing beside the
    /// waiting place, the top card's first.
    pub time: Option<u16>,
}

/// One of the piles beside a seat's ground, as it is to be drawn.
///
/// Deliberately **not** a [`CardGroup`]: a pile has no interaction state, is
/// never selected, never attacks and is not a permanent. What it has is a
/// count, a place, and — for every pile but the library — a face that may be
/// looked at.
#[derive(Clone, PartialEq, Eq, Debug)]
pub struct ZonePile {
    /// Which pile this is, which is also where it stands.
    pub kind: PileKind,
    /// How many cards are in it.
    pub count: u32,
    /// The top card's picture, where there is one to show.
    ///
    /// Always `None` for a library — a library is face down to everyone,
    /// its owner included (CR 401.2) — and `None` for a pile whose top
    /// object is a token, which has no printing to draw.
    pub art: Option<ImageKey>,
    /// The top card's projected name, for the badge and for a reader.
    pub name: Option<String>,
    /// The object the top card is, so hovering the pile previews that card
    /// through the machinery the battlefield already uses.
    pub top: Option<ObjectId>,
    /// The cards a hover lifts off the pile, **top of the pile first**,
    /// at most [`Self::FAN_MAX`] of them.
    ///
    /// Empty for command slots, which never fan, and for a library. CR 401.2
    /// in this model: not a rule the renderer is asked to obey but a list
    /// that cannot be filled, because `PlayerView` carries a library as a
    /// count and has no cards in it to put here. A library fanned blank
    /// backs until 12.11.2026, which said nothing (the owner); the number
    /// standing beside the pile says what they tried to.
    ///
    /// Top first rather than bottom first so that a fan drawn shorter than
    /// the model offers keeps the cards that matter: the last card to die is
    /// the one a player is looking for.
    pub fan: Vec<FannedCard>,
    /// The card the fan uncovers: the one lying under the cards a hover
    /// lifts off, which is what the pile shows while they are held over it.
    /// `None` where the fan is the whole pile.
    pub rest: Option<FannedCard>,
    /// What the commander this slot is for costs more than printed when
    /// cast from the command zone, in generic mana: CR 903.8's tax, `{2}`
    /// for each time it has been cast from there
    /// ([`baylee_view::CommanderView::casts`]). `None` for every pile that
    /// is not a commander's slot.
    ///
    /// It is the slot's and not the card's: it stands while the commander
    /// is on the battlefield or anywhere else, because it is what the next
    /// cast from here will cost, and each partner's is its own.
    pub tax: Option<u32>,
}

impl ZonePile {
    /// How many cards a hover spreads out of a pile at most — the fan's own
    /// [`crate::layout::FAN_MAX`], which is where the rest of its shape is.
    pub const FAN_MAX: usize = crate::layout::FAN_MAX;

    /// A pile of this kind with nothing in it — a place, and no cards.
    #[must_use]
    pub const fn empty(kind: PileKind) -> Self {
        Self {
            kind,
            count: 0,
            art: None,
            name: None,
            top: None,
            fan: Vec::new(),
            rest: None,
            tax: None,
        }
    }

    /// Whether the table draws this card here: on top of the pile, in the hand
    /// a hover lifts off it or under that hand. Any other card of it is
    /// covered, and only the zone browser shows it.
    #[must_use]
    pub fn draws(&self, card: ObjectId) -> bool {
        self.top == Some(card)
            || self
                .fan
                .iter()
                .chain(&self.rest)
                .any(|drawn| drawn.object == card)
    }

    /// Whether clicking this pile can open anything.
    ///
    /// An empty pile cannot: there is nothing to look at. Neither can a
    /// library, ever — nobody may look through one, and a pile that opened
    /// an empty panel would be claiming otherwise.
    #[must_use]
    pub const fn is_browsable(&self) -> bool {
        !matches!(self.kind, PileKind::Library) && self.count > 0
    }
}

/// Who is answering for a chair.
///
/// Three states and **not two bools**, although two bools is what the roster
/// carries. `SeatIdentity` keeps `is_ai` and `away` apart on the wire on
/// purpose — a chair the house is holding for thirty seconds must not rename
/// itself to the house, or it would still be saying so after the player came
/// back — and its own rule is that the two are never both set. A pair of
/// bools here would be a shape with a fourth state nothing can produce and
/// every reader has to decide what to do about; an enum makes it
/// unrepresentable and leaves one `match` per drawing.
///
/// It is a fact about the **chair**, not about the game, so it is read off
/// the roster rather than the view: a held chair still has its player's life
/// total, its player's hand and its player's name.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub enum SeatRole {
    /// Somebody is sitting there and answering for themselves.
    #[default]
    Present,
    /// The house plays this chair and always has: that is how the table was
    /// arranged, and nothing about it is going to change during the game.
    House,
    /// A player's chair that the house is holding because nobody is on the
    /// other end of it right now.
    ///
    /// Temporary by construction — `HouseRules::reconnect_window_secs` is the
    /// clock it runs on — and the player takes it straight back. Nothing
    /// remembers it afterwards, which is the point: a thirty-second hiccup
    /// should not become a story.
    Away,
}

impl SeatRole {
    /// What the roster says about one chair.
    ///
    /// Asked as an ordered pair of questions rather than as a match on both,
    /// so that a roster which broke its own "never both" rule produces one of
    /// these three answers instead of a fourth. `away` is asked first because
    /// it is the more urgent of the two facts and the only one that can stop
    /// being true.
    #[must_use]
    pub const fn of(identity: &baylee_view::SeatIdentity) -> Self {
        if identity.away {
            Self::Away
        } else if identity.is_ai {
            Self::House
        } else {
            Self::Present
        }
    }

    /// What this chair's seat can be told to expect.
    ///
    /// True where the next question put to this chair is answered by the
    /// house rather than by a person — the one thing [`Self::House`] and
    /// [`Self::Away`] genuinely share, and the reason they are two states of
    /// one enum rather than two unrelated flags.
    #[must_use]
    pub const fn answered_by_the_house(self) -> bool {
        matches!(self, Self::House | Self::Away)
    }
}

/// One seat's board.
// The flags are independent facts about a seat that a renderer reads one at a
// time (is it me, is it their turn, do they hold priority, have they lost).
// Packing them into a bitfield would obscure them at every use site.
#[allow(clippy::struct_excessive_bools)]
#[derive(Clone, PartialEq, Debug)]
pub struct SeatPod {
    /// Which seat.
    pub player: PlayerId,
    /// Life total.
    pub life: i32,
    /// Poison counters.
    pub poison: u16,
    /// Energy counters.
    pub energy: u16,
    /// Cards in hand.
    pub hand_count: u32,
    /// Cards in library.
    pub library_count: u32,
    /// Cards in graveyard.
    pub graveyard_count: u32,
    /// Whether the seat has lost.
    pub has_lost: bool,
    /// Whether this is the viewing seat.
    pub is_local: bool,
    /// Whether it is this seat's turn.
    pub is_active: bool,
    /// Whether this is a seat the engine is waiting on an answer from:
    /// [`is_awaited`], which says why there can be several.
    ///
    /// It carries [`baylee_view::PlayerView::awaiting`]'s word deliberately.
    /// It was `has_priority` off a `priority` that the host fed from the
    /// *priority holder*, so a seat asked to declare blockers or to discard —
    /// neither of which is a priority pass — read as waited-for by nobody,
    /// and every surface below went quiet on exactly the questions a player
    /// most needs pointing at.
    pub is_awaited: bool,
    /// Who is answering for this chair.
    ///
    /// On the pod and not looked up at each drawing, because three surfaces
    /// ask it — the mat's rim, the bar's name and (next) the seat sheet — and
    /// the roster is a payload that arrives once per socket while a pod is
    /// rebuilt from a view. A lookup per surface is three chances to ask a
    /// different question.
    pub role: SeatRole,
    /// Board rows.
    pub lanes: Vec<Lane>,
    /// The piles standing beside this seat's ground, in [`PileKind::ALL`]
    /// order.
    ///
    /// Present even when empty, because a pile is a *place* — a graveyard
    /// that appeared the first time something died and moved the exile pile
    /// along would make the table rearrange itself mid-game. An empty one
    /// draws as the bare recess it is and answers no clicks.
    ///
    /// The two command slots are the exception, and they do not break that
    /// rule: a seat's commanders are fixed before the first turn (CR 903.3),
    /// so a seat that shows one slot, two, or none shows the same number for
    /// the whole game. Nothing reflows around a missing one either — every
    /// pile stands where its own kind stands, so a deck with no commander
    /// simply leaves bare table on that side.
    pub piles: Vec<ZonePile>,
    /// Grouped tokens across the whole board, for the compact chip row.
    pub tokens: Vec<TokenChip>,
    /// Threat arithmetic.
    pub threat: ThreatSummary,
}

impl SeatPod {
    /// A lane by kind.
    #[must_use]
    pub fn lane(&self, kind: LaneKind) -> Option<&Lane> {
        self.lanes.iter().find(|l| l.kind == kind)
    }

    /// Total permanents drawn on this seat's board: the ones in its rows and
    /// the ones tucked under them (#305), whoever controls those.
    #[must_use]
    pub fn permanent_count(&self) -> usize {
        self.lanes.iter().map(Lane::permanent_count).sum()
    }
}

/// How a token shape is keyed while chips are being counted: name plus the
/// printed power and toughness, which is exactly what distinguishes one token
/// population from another.
type TokenShape = (String, Option<i16>, Option<i16>);

/// A counted token entry in a seat's summary row.
///
/// Distinct from a [`CardGroup`] because it summarises across the whole board
/// rather than one lane, and because it is drawn as text: `12× 1/1 Soldier` is
/// faster to read than twelve pictures, and it is what a player actually needs
/// when scanning seven opponents.
#[derive(Clone, PartialEq, Eq, Debug)]
pub struct TokenChip {
    /// Token name.
    pub name: String,
    /// How many.
    pub count: u32,
    /// Power, for creature tokens.
    pub power: Option<i16>,
    /// Toughness, for creature tokens.
    pub toughness: Option<i16>,
    /// How many of them are tapped.
    pub tapped: u32,
}

impl TokenChip {
    /// The chip's label, e.g. `12× 1/1 Soldier` or `3× Treasure`.
    #[must_use]
    pub fn label(&self) -> String {
        match (self.power, self.toughness) {
            (Some(p), Some(t)) => format!("{}× {p}/{t} {}", self.count, self.name),
            _ => format!("{}× {}", self.count, self.name),
        }
    }
}

/// What a stack entry is: a spell, or an ability and where it came from.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum StackKind {
    /// A spell — the card on the stack is the thing itself.
    Spell,
    /// An activated or triggered ability.
    Ability {
        /// The permanent, spell or emblem it came from.
        ///
        /// It may already have left the battlefield (CR 113.7a), which is
        /// why the entry carries its own name and art rather than a promise
        /// that this object can still be found.
        source: ObjectId,
        /// Where the ability's printed sentence is, when the host knows.
        ///
        /// Carried through rather than resolved here: the text itself is
        /// the printing and language this player chose, which lives in the
        /// shell beside the catalog and not in the board model. What this
        /// layer owes the renderer is the *handle*, which it had been
        /// dropping on the floor.
        text: Option<baylee_view::StackText>,
        /// The card `text` indexes, which for a copy's ability is the card it
        /// copied and not the source's, and for a granted trigger its
        /// grantor's (#17).
        rules: Option<baylee_view::RulesFace>,
        /// Which ability of `rules`' card it is, when the source has a card;
        /// for a granted trigger the holder's synthetic handle, which names
        /// another card than `rules` (`AbilityRef::SYNTHETIC`).
        ///
        /// `text` is the host's coordinate, counted in the host's build of the
        /// card text; this is the handle the client's own line table places
        /// the ability by when the two builds disagree.
        ability: Option<baylee_core::ids::AbilityRef>,
        /// Token provenance captured on the stack entry, even after sacrifice.
        token: Option<baylee_view::TokenAbility>,
    },
}

/// One thing a stack entry points at, resolved for drawing.
///
/// A [`TargetRef`] on its own is a handle. Anything that wants to *show* what
/// is being targeted needs the name and the face too, and only the view can
/// supply them — so the lookup happens here, once, in the one place that has
/// the view and can be tested without a renderer.
#[derive(Clone, PartialEq, Debug)]
pub struct StackTarget {
    /// The handle the engine named.
    pub what: TargetRef,
    /// Only this exact incarnation may point at a card currently on the table.
    pub is_current: bool,
    /// The object's display name, or `None` when the target is a player:
    /// seat names live in `GameStatic`, which this model does not carry.
    pub name: Option<String>,
    /// The target's own art, when this seat may see its face.
    pub art: Option<ImageKey>,
    /// The share of the spell's damage this target is dealt, as the division
    /// was announced on casting (CR 601.2d, `PlayerView::divided`); `None`
    /// for a spell that divides nothing.
    pub share: Option<u32>,
}

impl StackTarget {
    /// The player this points at, if it points at one.
    #[must_use]
    pub fn player(&self) -> Option<PlayerId> {
        match self.what {
            TargetRef::Player(p) => Some(p),
            TargetRef::Object(_) => None,
        }
    }

    /// The object this points at, if it points at one.
    #[must_use]
    pub fn object(&self) -> Option<ObjectId> {
        match self.what {
            TargetRef::Object(source) if self.is_current => Some(source.object),
            TargetRef::Object(_) | TargetRef::Player(_) => None,
        }
    }
}

/// One item on the stack.
#[derive(Clone, PartialEq, Debug)]
#[allow(clippy::struct_excessive_bools)] // independent stack cast facts
pub struct StackItem {
    /// Object handle.
    pub id: ObjectId,
    /// Display name.
    pub name: String,
    /// Whether this is a spell or an ability, and whose ability it is.
    pub kind: StackKind,
    /// Who controls it.
    pub controller: PlayerId,
    /// What it points at, already resolved to names and faces.
    pub targets: Vec<StackTarget>,
    /// Art at focus resolution — the stack is small and always readable.
    ///
    /// For an ability this is the *source's* art. An ability has no card of
    /// its own, and "which permanent is doing this" is read faster from the
    /// picture than from the name.
    pub art: Option<ImageKey>,
    /// Distance from the top: 0 resolves next.
    pub depth: usize,
    /// The modes chosen for it (CR 601.2b, 603.3c), as the game log
    /// announced them ([`BoardModel::take_modes`]): the card they are
    /// printed on, and bit `i` for mode `i`. `None` for a spell or ability
    /// with no modes, and until the log has said.
    pub modes: Option<(baylee_view::RulesFace, u8)>,
    /// How many times this spell was kicked, 0 for none (CR 702.33d).
    pub times_kicked: u8,
    /// Whether its buyback cost was paid (CR 702.27a).
    pub bought_back: bool,
    /// Whether this spell was cast via flashback (CR 702.34).
    pub flashed_back: bool,
    /// Creature or land subtype chosen for this spell on cast or entry.
    pub chosen_subtype: Option<baylee_core::ids::SubtypeId>,
    /// Second subtype chosen for this spell on cast or entry.
    pub second_chosen_subtype: Option<baylee_core::ids::SubtypeId>,
    /// Card type chosen for this spell on cast or entry (CR 205.2a).
    pub chosen_card_type: Option<baylee_core::types::TypeSet>,
    /// Bounded number chosen for this spell on cast or entry.
    pub chosen_number: Option<u8>,
    /// Card name chosen for this spell on cast or entry.
    pub chosen_name: Option<baylee_view::NamedFace>,
    ///Opponent or player chosen for this spell on cast or entry.
    pub chosen_opponent: Option<PlayerId>,
    /// Color chosen for this spell on cast or entry.
    pub chosen_color: Option<baylee_core::mana::ManaColor>,
    /// Value of X announced for this spell or ability on the stack (CR 601.2b).
    pub chosen_x: Option<u32>,
    /// Whether this spell is face-down on the stack (Morph / Disguise, CR 708.2).
    pub face_down: bool,
    /// Protector chosen for a Battle spell on the stack.
    pub battle_protector: Option<PlayerId>,
    /// When a copy/Clone spell on the stack already wears the copied object's
    /// face in `art` and `name`, the art of the copier's own printed card.
    pub copy_original: Option<ImageKey>,
}

impl StackItem {
    /// What was announced for this spell that its card cannot say, one line
    /// each: every player was told it as it was cast (CR 601.2b), and nothing
    /// on the table shows it afterwards.
    #[must_use]
    pub fn announced_costs(&self, lang: crate::Lang) -> Vec<String> {
        let kicked = (self.times_kicked > 0).then(|| {
            crate::Phrase::StackKicked.fill_count(lang, usize::from(self.times_kicked), &[])
        });
        let bought = self
            .bought_back
            .then(|| crate::Phrase::StackBoughtBack.text(lang).to_string());
        kicked.into_iter().chain(bought).collect()
    }

    /// Whether two stack entries represent the same effect (same controller,
    /// card/source, ability sentence, targets, and choices) and may be grouped
    /// together when consecutive on the stack.
    #[must_use]
    pub fn same_effect(&self, other: &Self) -> bool {
        let same_kind = match (self.kind, other.kind) {
            (StackKind::Spell, StackKind::Spell) => true,
            (
                StackKind::Ability {
                    source: s1,
                    text: t1,
                    rules: r1,
                    ability: a1,
                    token: tok1,
                },
                StackKind::Ability {
                    source: s2,
                    text: t2,
                    rules: r2,
                    ability: a2,
                    token: tok2,
                },
            ) => {
                (t1, r1, a1, tok1) == (t2, r2, a2, tok2)
                    && (s1 == s2 || t1.is_some() || r1.is_some() || a1.is_some() || tok1.is_some())
            }
            _ => false,
        };
        same_kind
            && self.controller == other.controller
            && self.name == other.name
            && self.art == other.art
            && self.targets == other.targets
            && self.modes == other.modes
            && self.times_kicked == other.times_kicked
            && self.bought_back == other.bought_back
            && self.flashed_back == other.flashed_back
            && self.chosen_subtype == other.chosen_subtype
            && self.second_chosen_subtype == other.second_chosen_subtype
            && self.chosen_card_type == other.chosen_card_type
            && self.chosen_number == other.chosen_number
            && self.chosen_name == other.chosen_name
            && self.chosen_opponent == other.chosen_opponent
            && self.chosen_color == other.chosen_color
            && self.chosen_x == other.chosen_x
            && self.face_down == other.face_down
            && self.battle_protector == other.battle_protector
            && self.copy_original == other.copy_original
    }
}

/// A card in the local seat's hand.
#[derive(Clone, PartialEq, Debug)]
pub struct HandCard {
    /// Object handle.
    pub id: ObjectId,
    /// Display name.
    pub name: String,
    /// Mana value, used for the default hand ordering.
    pub mana_value: u32,
    /// Art.
    pub art: ImageKey,
    /// Whether the card can be played right now, from the engine's own legal
    /// action list — never recomputed here.
    pub playable: bool,
    /// Whether the client could make it playable by tapping lands first.
    ///
    /// A weaker claim than [`Self::playable`], and drawn as a weaker one: the
    /// engine has not offered this card, the client is offering to fix that.
    pub reachable: bool,
    /// Whether this is one of the seat's commanders (CR 903.3).
    ///
    /// The one thing a card in hand is marked for that is not about what can
    /// be done with it. A commander reaches a hand by declining CR 903.9b's
    /// replacement, and it is then the single card in the hand whose price
    /// goes up if it is played and dies — worth telling apart from the
    /// legend beside it that merely shares its art.
    pub commander: bool,
}

/// What can be done with the cards in hand, from two different authorities.
///
/// Two sets rather than one flag per card, because they are two different
/// claims and collapsing them would lose the distinction exactly where it
/// matters: `playable` is the engine's own `LegalActions`, and `reachable` is
/// this client offering to tap lands first. One is a fact about the game; the
/// other is an offer this client is making.
#[derive(Clone, Copy)]
pub struct Openings<'a> {
    /// Cards the engine listed as legal to play right now.
    pub playable: &'a HashSet<ObjectId>,
    /// Cards that would become castable after a tap or two.
    pub reachable: &'a HashSet<ObjectId>,
    /// Permanents with at least one ability the engine listed as activatable.
    ///
    /// The third authority, and the one the board — not the hand — is drawn
    /// from: a Forest, a mana dork and a planeswalker all have something to
    /// do, and until this existed the table gave a player no way to tell
    /// them apart from a vanilla bear.
    pub activatable: &'a HashSet<ObjectId>,
    /// What the answer being built says about each permanent it names.
    ///
    /// The fourth, and the only one that is the player's rather than the
    /// engine's: nothing here has been sent. It is on the model because it
    /// decides what is merged with what — see [`Proposal`].
    pub proposed: &'a HashMap<ObjectId, Proposal>,
}

impl Openings<'_> {
    /// Nothing offered — a spectator's model, and every test that is not
    /// about the hand.
    #[must_use]
    pub fn none() -> Self {
        static EMPTY: std::sync::LazyLock<HashSet<ObjectId>> =
            std::sync::LazyLock::new(HashSet::new);
        static UNPROPOSED: std::sync::LazyLock<HashMap<ObjectId, Proposal>> =
            std::sync::LazyLock::new(HashMap::new);
        Self {
            playable: &EMPTY,
            reachable: &EMPTY,
            activatable: &EMPTY,
            proposed: &UNPROPOSED,
        }
    }
}

/// The complete render model for one frame.
#[derive(Clone, PartialEq, Debug)]
pub struct BoardModel {
    /// Sequence number of the view this was built from.
    pub seq: u64,
    /// The viewing seat.
    pub local: PlayerId,
    /// Turn number.
    pub turn: u32,
    /// Current step.
    pub step: baylee_view::Step,
    /// Seat pods, local first then clockwise in turn order.
    pub pods: Vec<SeatPod>,
    /// The stack, index 0 resolves next.
    pub stack: Vec<StackItem>,
    /// The local hand, in the order the cards arrived.
    pub hand: Vec<HandCard>,
}

/// The hand row's cards for `cards`, lit by what is offered.
fn hand_cards(cards: &[baylee_view::HandObject], openings: &Openings<'_>) -> Vec<HandCard> {
    cards
        .iter()
        .map(|h| HandCard {
            id: h.id,
            name: h.name.clone(),
            mana_value: h.mana_value,
            art: ImageKey::of(h.card, ArtSize::Small),
            playable: openings.playable.contains(&h.id),
            reachable: openings.reachable.contains(&h.id),
            commander: h.commander,
        })
        .collect()
}

impl BoardModel {
    /// Draws the hand row from `cards` instead of the deciding player's:
    /// the hand of the chair the table is shown from (`perspective`), which
    /// is this seat's own or one it controls, never any other
    /// (`decision::hand_of`).
    pub fn show_hand(&mut self, cards: &[baylee_view::HandObject], openings: &Openings<'_>) {
        self.hand = hand_cards(cards, openings);
    }
}

fn stack_art(
    lookup: &Lookup<'_>,
    object: &PublicObject,
    kind: StackKind,
    reg: Registry<'_>,
) -> Option<ImageKey> {
    // Token abilities carry their captured token identity, so a
    // sacrificed Food still has its picture. Other abilities borrow
    // their source's picture while that object remains visible.
    //
    // `Small`, like every other card on the board, and for two
    // reasons that agree: the stack panel draws a card 66 logical
    // pixels wide, so `Normal` was fetching 488×680 for a
    // thumbnail — and because it was the only board key at that
    // size, a spell cast from a hand the player could already see
    // drew the constructed face while a second copy of the same
    // art was fetched.
    //
    // Which *face* of the source is the host's answer and not the
    // source's current one: a Sheoldred who has turned back over
    // while her chapter ability waits on the stack is showing the
    // wrong side of herself, and the picture beside the sentence
    // has to be the picture that sentence is printed on. It is an
    // override of the key rather than a branch above `art_of`
    // because a `text` at all means a real printed card — the
    // host answers nothing for a token or an emblem — so there is
    // no token key here to put a second face on.
    //
    // Only where the source *is* the card the text is printed on.
    // A copy's ability names the copied card's face, and the
    // picture borrowed here is the copy's own printing: a Spark
    // Double carrying a back face's trigger would otherwise ask
    // for a back face its printing does not have.
    match kind {
        StackKind::Ability {
            source,
            text,
            rules,
            token,
            ..
        } => token
            .map(|t| ImageKey::token(t.token, ArtSize::Small))
            .or_else(|| {
                lookup.object(source).and_then(|s| {
                    let key = art_of(s, ArtSize::Small, reg)?;
                    let own = s.card.zip(rules).is_some_and(|(c, r)| c.index == r.card);
                    Some(
                        text.filter(|_| own)
                            .zip(rules)
                            .map_or(key, |(t, r)| ImageKey {
                                face: Face::of_card(r.card, t.face),
                                ..key
                            }),
                    )
                })
            }),
        StackKind::Spell => art_of(object, ArtSize::Small, reg),
    }
}

impl BoardModel {
    /// Fills each stack entry's chosen modes from the game log, which every
    /// seat is told them by ([`baylee_view::LogEvent::Aimed`], #23): the
    /// latest announcement about the spell, or about an ability of the
    /// entry's source. The log's hidden-information rule is the view's, so
    /// an entry the seat may not know is never given modes.
    pub fn take_modes(&mut self, log: &crate::gamelog::LogBook) {
        for item in &mut self.stack {
            let (id, ability) = match item.kind {
                StackKind::Spell => (item.id, false),
                StackKind::Ability { source, .. } => (source, true),
            };
            item.modes = log.modes_of(id, ability);
        }
    }

    /// Builds the render model from a view.
    ///
    /// `openings` says what the hand can do; the client marks it but never
    /// decides legality itself. How much room a seat's rows have decides
    /// nothing here since identical cards pile on any row (#263): it is the
    /// table's business, where a row fans and scrolls ([`Lane::pack`]).
    ///
    /// `reg` is the compiled registry, asked what a projected name names. It
    /// is handed in for the reason [`crate::images::resolve`] is handed
    /// `token_art`: the registry lives in a crate this one does not link.
    /// Answering `None` to everything is a legal registry — a client with
    /// nothing to ask draws what it drew before.
    /// `roster` is `GameStatic::seats`, and is what says who is *answering*
    /// for each chair. It is a second payload rather than part of the view
    /// because that is how it travels: a roster is sent once per socket and a
    /// view arrives many times a turn, and a chair changing hands marks every
    /// seat's roster stale so the next view carries a fresh one. An empty
    /// slice is a legal roster — a client drawing its first frame has not been
    /// told who anybody is yet — and every chair in one is
    /// [`SeatRole::Present`], which is what a table looked like before any of
    /// this existed.
    #[must_use]
    pub fn from_view(
        view: &PlayerView,
        openings: Openings<'_>,
        roster: &[baylee_view::SeatIdentity],
        reg: Registry<'_>,
    ) -> Self {
        let lookup = Lookup::new(view);
        let individual = individual_objects(view, &lookup);
        let tucked = tucked_under(view);

        let ring = std::iter::once(view.seat)
            .chain(view.opponents_in_turn_order())
            .collect::<Vec<_>>();

        let pods = ring
            .iter()
            .map(|&player| {
                build_pod(
                    view,
                    player,
                    &individual,
                    &tucked,
                    &openings,
                    roster
                        .iter()
                        .find(|identity| identity.player == player)
                        .map_or(SeatRole::Present, SeatRole::of),
                    reg,
                )
            })
            .collect();

        let depth_base = view.stack.len();
        let stack = view
            .stack
            .iter()
            .enumerate()
            .map(|(i, o)| build_stack_item(view, &lookup, reg, o, depth_base - 1 - i))
            .rev()
            .collect();

        // The hand is left in the order the view sends it, which is the order
        // the cards arrived in: a zone is a `Vec<ObjectId>` the engine pushes
        // onto, so a drawn card goes on the end and stays there.
        //
        // It used to be sorted playable → reachable → mana value → name, which
        // re-ordered the whole hand at every priority: a card became playable
        // the moment a land untapped and jumped to the left, so the card under
        // the pointer was not the card that got clicked. Sorting was carrying
        // information that `playable`/`reachable` already carry as light, and
        // it was the one that could move a card out from under a click.
        let hand = hand_cards(crate::decision::hand(view), &openings);

        Self {
            seq: view.seq,
            local: view.seat,
            turn: view.turn,
            step: view.step,
            pods,
            stack,
            hand,
        }
    }

    /// The pod for a seat.
    #[must_use]
    pub fn pod(&self, player: PlayerId) -> Option<&SeatPod> {
        self.pods.iter().find(|p| p.player == player)
    }

    /// The battlefield card drawn as `representative`, with everything it
    /// stands for.
    ///
    /// Asked by the object a pointer or the card cursor is on, which is
    /// always a representative: the other members have no card of their
    /// own. `None` for a hand card, a pile's top and a stack entry.
    #[must_use]
    pub fn group(&self, representative: ObjectId) -> Option<&CardGroup> {
        self.pods
            .iter()
            .flat_map(|pod| pod.lanes.iter())
            .flat_map(|lane| lane.groups.iter())
            .flat_map(CardGroup::with_attached)
            .find(|group| group.representative == representative)
    }

    /// The card drawn for an object named by a target list, including a
    /// non-representative member of a pile of identical permanents.
    #[must_use]
    pub fn drawn_object(&self, object: ObjectId) -> ObjectId {
        self.pods
            .iter()
            .flat_map(|pod| &pod.lanes)
            .flat_map(|lane| &lane.groups)
            .flat_map(CardGroup::with_attached)
            .find(|group| group.members.contains(&object))
            .map_or(object, |group| group.representative)
    }

    /// Which pile a hover has spread open, if any.
    ///
    /// Asked of the **fan** rather than of the pile's top card, and once the
    /// fan is out the two are different questions: the card on top of the
    /// pile is the first card of its own fan, so the pointer that opened it
    /// is still on something this answers for — but the other six are cards
    /// the pile did not have a moment ago, and a reading that knew only the
    /// top one would shut the fan the instant the pointer slid along it.
    ///
    /// The card the fan uncovers ([`ZonePile::rest`]) answers too: it lies
    /// under the fan's first card, and a pointer that slipped onto it would
    /// otherwise shut the fan, which puts the first card back under the
    /// pointer and opens it again.
    ///
    /// A library never opens this way. It has no cards to list, so there is
    /// nothing here to hover.
    #[must_use]
    pub fn fanned_pile(&self, hovered: Option<ObjectId>) -> Option<(PlayerId, PileKind)> {
        let hovered = hovered?;
        self.pods.iter().find_map(|pod| {
            pod.piles
                .iter()
                .find(|pile| {
                    pile.fan
                        .iter()
                        .chain(&pile.rest)
                        .any(|card| card.object == hovered)
                })
                .map(|pile| (pod.player, pile.kind))
        })
    }

    /// Every image key the model wants resident, cheapest first.
    ///
    /// The renderer feeds this straight into the texture budget: everything
    /// listed is touched, everything not listed becomes eviction fodder.
    #[must_use]
    pub fn required_images(&self) -> Vec<ImageKey> {
        let mut keys: Vec<ImageKey> = Vec::new();
        self.required_images_into(&mut keys);
        keys
    }

    /// Writes every image key the model wants resident into `keys`, sorted and
    /// deduplicated, reusing `keys`'s allocation.
    pub fn required_images_into(&self, keys: &mut Vec<ImageKey>) {
        keys.clear();
        for pod in &self.pods {
            for lane in &pod.lanes {
                let cards = || lane.groups.iter().flat_map(CardGroup::with_attached);
                keys.extend(cards().filter_map(|g| g.art));
                // The card under a copy is drawn beside its preview, which is
                // a hover and therefore has no frame to spare for a fetch. It
                // is also the one key on the board that nothing else can be
                // holding: the copy is drawing the card it *wears*, and the
                // cardboard underneath is by definition a different picture.
                keys.extend(cards().filter_map(|g| g.original));
            }
            // A pile's top card is drawn face up on the table beside the mat,
            // and it is very often a card nothing else is drawing — the last
            // creature to die is in no lane by definition.
            keys.extend(pod.piles.iter().filter_map(|p| p.art));
            // And the rest of what a hover spreads out of it, for the same
            // reason and at the same size: a fan is a hover, and a hover has
            // no frame to spare for a fetch. The top card is already in the
            // line above, so what this adds is at most six more per pile —
            // 26 MB of `Small` textures if all eight seats fill a graveyard
            // *and* an exile pile past seven, against a 96 MB budget on the
            // smallest client. A duel, which is what is actually played,
            // costs 6.5 MB, and the least-recently-used budget is what
            // decides the rest.
            keys.extend(
                pod.piles
                    .iter()
                    .flat_map(|p| p.fan.iter().chain(&p.rest).filter_map(|c| c.art)),
            );
        }
        keys.extend(self.hand.iter().map(|h| h.art));
        keys.extend(self.stack.iter().filter_map(|s| s.art));
        keys.extend(self.stack.iter().filter_map(|s| s.copy_original));
        // A target's thumbnail is drawn beside the spell that points at it,
        // so it has to be resident too — a target on the stack may well be a
        // card in a graveyard or an exile zone that nothing else is drawing.
        keys.extend(
            self.stack
                .iter()
                .flat_map(|s| s.targets.iter().filter_map(|t| t.art)),
        );
        keys.sort();
        keys.dedup();
    }
}

/// The piles beside one seat, in [`PileKind::ALL`] order.
///
/// The counts come from two different places, and that is not an
/// inconsistency. A library is a *count* in the view and nothing else —
/// there is no list to take the length of, because sending one would be
/// sending the seat their opponent's next draws — while a graveyard, a
/// public exile and a command zone are lists whose length is the count.
/// Reading a library's size off a list would give nought at every table.
/// What the compiled registry answers to a printed name.
///
/// Two answers rather than one, because a name can name two things that are
/// drawn from two different places: a card in the pool, and one of
/// `baylee_cards::tokens::ALL`. Without the second arm a permanent copying a
/// *token* was unrecognisable — the lookup said `None`, which is what it also
/// says for a permanent copying nothing at all — and a Clone on a Soldier was
/// drawn as a Clone with "Soldier" written under it.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Wears {
    /// A card in the pool, and which of its faces carries the name. A copy of
    /// a transformed permanent takes the name of the face that is *up*
    /// (CR 707.2), so an answer naming only the card would draw the front of
    /// something the table is showing the back of.
    Card(CardIndex, u8),
    /// A token the registry defines, by the id its art is keyed on.
    Token(u16),
    /// A rules emblem (CR 114), keyed by the source card that created it.
    Emblem(CardIndex),
}

impl Wears {
    /// The picture this answer is drawn from.
    #[must_use]
    pub fn art(self, size: ArtSize) -> ImageKey {
        match self {
            Self::Card(index, face) => ImageKey::card(index, face, size),
            Self::Token(id) => ImageKey::token(id, size),
            Self::Emblem(index) => ImageKey::emblem(index, size),
        }
    }
}

/// Whether an object is a rules emblem (CR 114): cardless, not a registry
/// token or Tower run supply, not a commander, not a dungeon, not a stack
/// ability, and not a face-down permanent.
#[must_use]
pub fn is_emblem(object: &PublicObject) -> bool {
    object.card.is_none()
        && object.token.is_none()
        && !object.commander
        && object.types.is_empty()
        && object.stack_item.is_none()
        && !object.status.is_face_down()
}

/// Every rules emblem currently in `player`'s command zone, in creation order.
#[must_use]
pub fn emblems_of(view: &PlayerView, player: PlayerId) -> Vec<&PublicObject> {
    view.command
        .get(player.get() as usize)
        .map_or_default(Vec::as_slice)
        .iter()
        .filter(|object| is_emblem(object))
        .collect()
}

/// A lookup from an object's projected body to what it wears.
pub type BodyLookup = dyn Fn(&PublicObject) -> Option<Wears>;

/// The compiled card registry, as much of it as a board needs.
///
/// The seam a copy is drawn through. A permanent that has become a copy keeps
/// its own cardboard — [`PublicObject::card`] is the Clone in every zone the
/// Clone visits — while `name` is the projection, so the two disagree and
/// only the second says what a player is looking at. Turning that name back
/// into a picture takes the registry, which this crate deliberately does not
/// link, so the lookups arrive as arguments.
///
/// Two of them, and the second is not symmetry for its own sake. A card is
/// known by its name alone, because no two cards in the pool share one and
/// that is a test rather than a hope. Two *tokens* are both named
/// "Shapeshifter", so a token's own name has to be asked for by id — a name
/// answers with the first of the two, and a token compared against that
/// answer would be judged a copy of its own twin.
#[derive(Clone, Copy)]
pub struct Registry<'a> {
    /// Public auxiliary sources drawn in a dedicated mode panel instead of a card pile.
    /// This affects presentation only; the full view remains available for rules actions.
    pub auxiliary: Option<&'a dyn Fn(&PublicObject) -> bool>,
    /// What the registry prints under a name: a card, a token, or nothing.
    pub named: &'a dyn Fn(&str) -> Option<Wears>,
    /// The name a registry token is printed with.
    pub token_name: &'a dyn Fn(u16) -> Option<&'static str>,
    /// Disambiguate token copies using their copiable body, not only a name.
    pub token_face: &'a dyn Fn(&PublicObject) -> Option<u16>,
    /// The card an object wears, judged by its body as well as its name:
    /// where a card and a token share a name (Antiquities' Shapeshifter and
    /// the Shapeshifter tokens), the name alone cannot say which is meant.
    /// `None` reads [`Self::named`]'s card answer, for registries whose names
    /// never collide.
    pub card_face: Option<&'a BodyLookup>,
    /// Whether a land with these rules is one its player uses for more than
    /// mana: the land row's right-hand section ([`Section`]).
    pub utility_land: &'a dyn Fn(RulesFace) -> bool,
    /// What the power and toughness box of a card face or registry token
    /// says ([`printed_of`]): what the plate is set against. `None` where it
    /// prints no body.
    pub printed_body: &'a dyn Fn(Wears) -> Option<(i16, i16)>,
}

#[cfg(test)]
fn nothing_named(_: &str) -> Option<Wears> {
    None
}

#[cfg(test)]
fn no_token_named(_: u16) -> Option<&'static str> {
    None
}

#[cfg(test)]
fn no_utility_land(_: RulesFace) -> bool {
    false
}

impl Registry<'_> {
    /// The registry a test that is not about copies brings: empty.
    ///
    /// A board built against it draws exactly what a board drew before a copy
    /// was noticed at all, which is what keeps every other test in this file
    /// about the thing it is about.
    #[cfg(test)]
    #[must_use]
    pub(crate) fn none() -> Registry<'static> {
        static NAMED: fn(&str) -> Option<Wears> = nothing_named;
        static TOKEN_NAME: fn(u16) -> Option<&'static str> = no_token_named;
        static UTILITY_LAND: fn(RulesFace) -> bool = no_utility_land;
        Registry {
            auxiliary: None,
            named: &NAMED,
            token_name: &TOKEN_NAME,
            token_face: &|_| None,
            card_face: None,
            utility_land: &UTILITY_LAND,
            printed_body: &|_| None,
        }
    }

    /// A registry that only answers about cards, for the tests that are about
    /// copies of cards and want to say so in one line.
    #[cfg(test)]
    #[must_use]
    fn of(named: &dyn Fn(&str) -> Option<Wears>) -> Registry<'_> {
        static TOKEN_NAME: fn(u16) -> Option<&'static str> = no_token_named;
        static UTILITY_LAND: fn(RulesFace) -> bool = no_utility_land;
        Registry {
            auxiliary: None,
            named,
            token_name: &TOKEN_NAME,
            token_face: &|_| None,
            card_face: None,
            utility_land: &UTILITY_LAND,
            printed_body: &|_| None,
        }
    }
}

/// The face an object is *wearing*, when that is not its own.
///
/// The one judgement, made once, that the picture, the mark and the card
/// underneath are all built on. No view field says "this is a copy" —
/// `docs/dev/observed-faults.md` entry 16 is that — so the test is a
/// disagreement: what the registry says the projected name is, against what
/// the object actually is.
///
/// The two arms compare different things, and that is the whole of it. A card
/// is compared by **index**, because a name and an index are the same handle
/// in a pool where no two cards are printed alike. A registry token is
/// compared by **name**, because two of them are printed alike: the 1/1 and
/// the 2/2 Shapeshifter both answer to "Shapeshifter", a name answers with
/// the first of the two, and the second compared against that answer would be
/// judged a copy of its own twin.
///
/// A permanent with neither — a token a copy effect made out of nothing — has
/// no own name to disagree with, so its projected name is taken at face value
/// and is the only thing it was ever going to be drawn from.
#[must_use]
pub fn worn(obj: &PublicObject, reg: Registry<'_>) -> Option<Wears> {
    if is_emblem(obj) {
        return match (reg.named)(&obj.name) {
            Some(Wears::Card(index, _)) => Some(Wears::Emblem(index)),
            _ => None,
        };
    }
    let card = || match reg.card_face {
        Some(card_face) => card_face(obj),
        None => (reg.named)(&obj.name),
    };
    // A real card is never a token: where the registry also prints a token
    // of the card's own name and body (a token "Llanowar Elves"), the body
    // match would draw the card as that token (report 01a2752c).
    if obj.token.is_none()
        && let Some(own) = obj.card
        && matches!(card(), Some(Wears::Card(index, _)) if index == own.index)
    {
        return None;
    }
    let projected = (reg.token_face)(obj)
        .map(Wears::Token)
        .or_else(|| card().filter(|face| matches!(face, Wears::Card(..))));
    match obj.token {
        Some(mine) if (reg.token_name)(mine) == Some(obj.name.as_str()) => None,
        Some(_) => projected,
        None => projected.filter(
            |w| !matches!((w, obj.card), (Wears::Card(index, _), Some(c)) if *index == c.index),
        ),
    }
}

/// What the box of the print an object is drawn with says ([`art_of`]'s
/// print): the registry's printed power and toughness of that face, or of
/// that registry token. Not the view's base, which is the copiable body
/// (CR 707.2) and which a copy changed by its own rules leaves behind: an
/// eternalized Fanatic of Rhonas is a 4/4 with a 4/4 base, drawn on the
/// Fanatic's print, whose box says 1/4 (report 30.10.2026).
#[must_use]
pub fn printed_of(obj: &PublicObject, reg: Registry<'_>) -> Option<(i16, i16)> {
    worn(obj, reg)
        .or_else(|| obj.card.map(|c| Wears::Card(c.index, c.face)))
        .or_else(|| obj.token.map(Wears::Token))
        .and_then(|wears| (reg.printed_body)(wears))
}

/// The picture an object wears.
///
/// One answer in one place because a card, a token and a copy are the same
/// question asked of three different fields, and three arms that each read
/// one of them is how a copy came to be drawn as the card it is not.
#[must_use]
pub fn art_of(obj: &PublicObject, size: ArtSize, reg: Registry<'_>) -> Option<ImageKey> {
    worn(obj, reg)
        .map(|w| w.art(size))
        .or_else(|| obj.card.map(|c| ImageKey::of(c, size)))
        .or_else(|| obj.token.map(|t| ImageKey::token(t, size)))
}

/// [`art_of`] for an object in `view`: a copy of a card wears the printing,
/// and so the finish, of that card where `view` shows it face up (report
/// 02), rather than the registry's reference printing. The battlefield is
/// asked first, where a copy's original nearly always is; then every other
/// place the view shows a card. Only what the seat's own view shows is
/// read, so a copy names no printing the seat was not shown. Its face stays
/// the one the copy wears.
#[must_use]
pub fn art_in(
    obj: &PublicObject,
    size: ArtSize,
    reg: Registry<'_>,
    view: &PlayerView,
) -> Option<ImageKey> {
    if let Some(Wears::Card(index, face)) = worn(obj, reg)
        && let Some(print) = shown_print(view, index, obj.id)
    {
        return Some(ImageKey::of(
            baylee_view::CardIdentity { index, print, face },
            size,
        ));
    }
    art_of(obj, size, reg)
}

/// A printing of `card` the view shows face up on another object than
/// `not`, the battlefield's first.
fn shown_print(
    view: &PlayerView,
    card: CardIndex,
    not: ObjectId,
) -> Option<baylee_core::ids::PrintRef> {
    let mut seen = view
        .identities()
        .filter(|seen| !seen.face_down && seen.card.index == card && seen.object != Some(not));
    let mut found = None;
    for seen in seen.by_ref() {
        if seen.zone == baylee_view::SeenIn::Battlefield {
            return Some(seen.card.print);
        }
        found.get_or_insert(seen.card.print);
    }
    found
}

/// [`original_of`] for an object in `view`, against [`art_in`]'s picture.
#[must_use]
pub fn original_in(
    obj: &PublicObject,
    size: ArtSize,
    reg: Registry<'_>,
    view: &PlayerView,
) -> Option<ImageKey> {
    let own = obj.card.map(|c| ImageKey::of(c, size))?;
    (art_in(obj, size, reg, view)? != own).then_some(own)
}

/// The piece of cardboard actually on the table, when it is not the card
/// being drawn.
///
/// [`art_of`] spends the one thing a player could previously read off a copy:
/// a Spark Double wearing Llanowar Elves *is* a Llanowar Elves on the table
/// now, and the Spark Double is nowhere. The mark in the corner says that it
/// is a copy; this is what says of what. It answers `None` for everything
/// else, including a token — a token has no original to go and look at, which
/// is the same sentence [`Provenance`] tells.
///
/// The question it actually asks is [`art_of`]'s answer, not [`worn`]'s: the
/// card underneath is offered exactly when the picture being drawn is not the
/// object's own. That is the same set for every copy the registry can name,
/// and it is the right answer for the one it cannot — a copy of something no
/// lookup resolves is drawn as its own card, and a second copy of that same
/// picture beside it would explain nothing.
///
/// The size is the caller's because this is drawn small beside a preview and
/// preloaded small by the board; nothing wants it at [`ArtSize::Normal`].
#[must_use]
pub fn original_of(obj: &PublicObject, size: ArtSize, reg: Registry<'_>) -> Option<ImageKey> {
    let own = obj.card.map(|c| ImageKey::of(c, size))?;
    (art_of(obj, size, reg)? != own).then_some(own)
}

/// What is underneath a permanent, when it is not the card its face shows.
///
/// The question a player asks of a board and cannot answer from it: *is that
/// really a Llanowar Elves?* Two different noes — a token has no cardboard at
/// all (CR 111.1), a copy has cardboard belonging to somebody else — and one
/// yes, which is almost every card almost all of the time and wears no mark.
///
/// They are exclusive by construction rather than by care, which is why this
/// is one function returning one value and not two booleans: a token has no
/// card to disagree with the registry, so the first arm settles it. A token
/// that a copy effect made is a **token**, and deliberately — the chit is the
/// whole truth about it, there is no original to go and look at, and marking
/// it as a copy would promise one.
///
/// A face-down permanent (CR 708.2: it has no characteristics but the ones
/// the ability that turned it down lists) is [`Provenance::Printed`] and
/// wears nothing. Its `card` is `None` for a seat
/// not entitled to look, which is the same shape a token has and is not the
/// same fact at all; a token mark on an opponent's morph would be this
/// client's own invention. What it should wear is a card *back*, which
/// nothing in the client draws yet.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum Provenance {
    /// The card on the table is the card the player is looking at.
    #[default]
    Printed,
    /// No card at all: a token (CR 111.1), whether the engine minted it from
    /// the registry or a copy effect made it out of nothing.
    Token,
    /// A permanent whose own card is one thing and whose face is another.
    Copy,
}

/// Whether `obj` is a creature that came under its controller's control too
/// recently to attack or to tap (CR 302.6): what the strip's moon says.
///
/// Asked of creatures only, whatever a host says. The host projects CR 302.6
/// now and so answers this for creatures alone, but the field once meant
/// "did this permanent enter this turn" — a land played this turn came back
/// `true` — and the shape of the view did not change with its meaning, so no
/// `VIEW_VERSION` bump refuses a host from before the fix. The type test is
/// what keeps such a host from putting a whole opening board to sleep.
#[must_use]
pub fn asleep(obj: &PublicObject) -> bool {
    obj.summoning_sick && obj.types.contains(TypeSet::CREATURE)
}

/// Which of the three [`Provenance`] cases one object is.
#[must_use]
pub fn provenance_of(obj: &PublicObject, reg: Registry<'_>) -> Provenance {
    if obj.status.is_face_down() {
        Provenance::Printed
    } else if obj.card.is_none() {
        Provenance::Token
    } else if worn(obj, reg).is_some() {
        Provenance::Copy
    } else {
        Provenance::Printed
    }
}

#[cfg(test)]
fn zone_piles(view: &PlayerView, player: PlayerId) -> Vec<ZonePile> {
    zone_piles_with_registry(view, player, Registry::none())
}

fn zone_piles_with_registry(
    view: &PlayerView,
    player: PlayerId,
    reg: Registry<'_>,
) -> Vec<ZonePile> {
    let i = player.get() as usize;
    let seat = view.seats.get(i);
    // The command zone is one zone drawn as two places, one per commander
    // (CR 903.3 fixes the set at the start of the game, so a seat's slots
    // never appear or vanish mid-game). The second commander is matched by
    // `ObjectId`, which survives the moves that make a card a new object
    // (CR 400.7) — so a partner that dies, goes home and comes back down
    // lands on the same slot it left. Everything else the zone holds —
    // emblems, a companion — belongs to the first slot, which is the one a
    // seat with a single commander has.
    let commanders = seat.map_or(&[][..], |s| s.commanders.as_slice());
    let second = commanders.get(1).map(|c| c.object);
    let command_objects = view.command.get(i).map_or_default(Vec::as_slice);
    PileKind::ALL
        .iter()
        .copied()
        .filter(|kind| match kind {
            // Hidden, and hidden is not the same as empty: an empty pile is a
            // place with nothing on it and is still drawn, because a place
            // that came and went as cards moved through it would make the
            // table rearrange itself mid-game. A seat playing no commander
            // has no command zone to draw at all unless a dungeon or card
            // occupies it, and one playing a single commander has one slot
            // rather than two. Emblems are drawn on their own strip centered
            // above the seat's battlefield rather than on the command pile.
            PileKind::Command => {
                !commanders.is_empty()
                    || command_objects.iter().any(|object| {
                        !is_emblem(object)
                            && !reg.auxiliary.is_some_and(|auxiliary| auxiliary(object))
                    })
            }
            PileKind::Command2 => second.is_some(),
            // And a waiting place only while something waits on it. It
            // stands in a cell nothing else uses, so its coming and going
            // moves nothing.
            PileKind::Waiting => view
                .exile
                .get(i)
                .is_some_and(|exiled| exiled.iter().any(|o| time_of(o).is_some())),
            _ => true,
        })
        .map(|kind| {
            let command: Option<Vec<&PublicObject>> =
                matches!(kind, PileKind::Command | PileKind::Command2).then(|| {
                    view.command
                        .get(i)
                        .map_or_default(Vec::as_slice)
                        .iter()
                        .filter(|object| {
                            !is_emblem(object)
                                && !reg.auxiliary.is_some_and(|auxiliary| auxiliary(object))
                        })
                        .filter(|o| (Some(o.id) == second) == (kind == PileKind::Command2))
                        .collect()
                });
            let exiled = || view.exile.get(i).into_iter().flatten();
            let list: Option<Vec<&PublicObject>> = match kind {
                PileKind::Library | PileKind::Command | PileKind::Command2 => None,
                PileKind::Graveyard => view.graveyards.get(i).map(|pile| pile.iter().collect()),
                // Exile is one zone drawn as two places: a suspended card
                // lies on the waiting place and every other exiled card on
                // the pile. Each card is drawn once; the zone's count is the
                // two together (`ZonePile::count` is what lies *here*).
                PileKind::Exile => Some(exiled().filter(|o| time_of(o).is_none()).collect()),
                // The last listed lies on top, so the fewest counters go
                // last: what comes back next is what is seen. Among equals
                // the order they were exiled in stands (a stable sort).
                PileKind::Waiting => {
                    let mut waiting: Vec<&PublicObject> =
                        exiled().filter(|o| time_of(o).is_some()).collect();
                    waiting.sort_by_key(|o| std::cmp::Reverse(time_of(o)));
                    Some(waiting)
                }
            };
            let list = list.as_deref();
            // `ZonePosition::Top` pushes, so the object listed last is the
            // one lying on top of the pile — which is the one to draw.
            let top = match &command {
                Some(objects) => objects.last().copied(),
                None if kind == PileKind::Library => {
                    view.library_tops.iter().find(|o| o.owner == player)
                }
                None => list.and_then(<[&PublicObject]>::last).copied(),
            };
            let count = match (kind, &command) {
                (PileKind::Library, _) => seat.map_or(0, |s| s.library_count),
                (_, Some(objects)) => u32::try_from(objects.len()).unwrap_or(u32::MAX),
                _ => list.map_or(0, |l| u32::try_from(l.len()).unwrap_or(u32::MAX)),
            };
            // Top of the pile first — which is the end both lists put last —
            // and never more than the fan draws. A library reaches neither
            // arm with anything in it: `list` is `None` there because a view
            // carries a library as a count, so this is empty without being
            // made empty, which is the point.
            let fan: Vec<FannedCard> = match &command {
                Some(_) => Vec::new(),
                None => list
                    .unwrap_or_default()
                    .iter()
                    .rev()
                    .take(ZonePile::FAN_MAX)
                    .map(|o| fanned(o))
                    .collect(),
            };
            // The card under the fan, where the pile holds more than a fan.
            let rest = match &command {
                Some(_) => None,
                None => list
                    .unwrap_or_default()
                    .iter()
                    .rev()
                    .nth(ZonePile::FAN_MAX)
                    .map(|o| fanned(o)),
            };
            ZonePile {
                kind,
                count,
                art: top.and_then(zone_art),
                name: top.map(|o| o.name.to_string()),
                top: top.map(|o| o.id),
                fan,
                rest,
                tax: match kind {
                    PileKind::Command => commanders.first(),
                    PileKind::Command2 => commanders.get(1),
                    _ => None,
                }
                .map(|commander| commander.casts.saturating_mul(2)),
            }
        })
        .collect()
}

/// One card of a pile, as the fan wants it.
///
/// The picture uses the same visible identity as the pile's own top card.
fn fanned(object: &PublicObject) -> FannedCard {
    FannedCard {
        object: object.id,
        art: zone_art(object),
        name: object.name.to_string(),
        time: time_of(object),
    }
}

/// Zone objects keep their own public printing or token identity, not a
/// battlefield copy's derived appearance. This includes emblems, dungeons
/// and Tower consumables, which have no printed card identity.
fn zone_art(object: &PublicObject) -> Option<ImageKey> {
    object
        .card
        .map(|card| ImageKey::of(card, ArtSize::Small))
        .or_else(|| {
            object
                .token
                .filter(|_| !object.status.is_face_down())
                .map(|token| ImageKey::token(token, ArtSize::Small))
        })
}

/// Builds one [`StackItem`] from a stack [`PublicObject`].
fn build_stack_item(
    view: &PlayerView,
    lookup: &Lookup<'_>,
    reg: Registry<'_>,
    o: &PublicObject,
    depth: usize,
) -> StackItem {
    let kind = match o.stack_item {
        Some(baylee_view::StackItem::Ability {
            source,
            text,
            rules,
            ability,
            token,
        }) => StackKind::Ability {
            source,
            text,
            rules,
            ability,
            token,
        },
        _ => StackKind::Spell,
    };
    let art = stack_art(lookup, o, kind, reg);
    let mut targets: Vec<StackTarget> = o
        .targets
        .iter()
        .map(|t| StackTarget {
            share: view
                .division(o.id)
                .iter()
                .find(|(divided, _)| divided == t)
                .map(|(_, share)| *share),
            ..stack_target(lookup, *t)
        })
        .collect();
    if targets.is_empty()
        && let Some(host) = o.attached_to
    {
        let host_obj = lookup.object(host);
        targets.push(StackTarget {
            what: TargetRef::Object(baylee_core::ids::DamageSourceRef {
                object: host,
                version: 0,
            }),
            is_current: host_obj.is_some(),
            name: host_obj.map(|h| h.name.to_string()),
            art: host_obj.and_then(|h| art_of(h, ArtSize::Small, reg)),
            share: None,
        });
    } else if targets.is_empty()
        && let Some(player) = o.attached_player()
    {
        targets.push(StackTarget {
            what: TargetRef::Player(player),
            is_current: true,
            name: None,
            art: None,
            share: None,
        });
    }
    let copy_original = (kind == StackKind::Spell)
        .then(|| original_in(o, ArtSize::Small, reg, view))
        .flatten();
    StackItem {
        id: o.id,
        name: o.name.to_string(),
        kind,
        controller: o.controller,
        targets,
        art,
        depth,
        modes: None,
        times_kicked: o.times_kicked,
        bought_back: o.bought_back,
        flashed_back: o.status.is_flashed_back(),
        chosen_subtype: o.chosen_subtype,
        second_chosen_subtype: o.second_chosen_subtype,
        chosen_card_type: o.chosen_card_type,
        chosen_number: o.chosen_number,
        chosen_name: o.chosen_name,
        chosen_opponent: o.chosen_opponent,
        chosen_color: o.chosen_color,
        chosen_x: o.chosen_x,
        face_down: o.status.contains(baylee_view::ObjectStatus::FACE_DOWN) || o.name == "Face-down",
        battle_protector: o.battle_protector,
        copy_original,
    }
}

/// Resolves a target handle into something drawable.
fn stack_target(lookup: &Lookup<'_>, what: TargetRef) -> StackTarget {
    let object = match what {
        TargetRef::Object(source) => lookup.target(source),
        TargetRef::Player(_) => None,
    };
    StackTarget {
        what,
        is_current: object.is_some_and(|o| o.is_current),
        name: object.map(|o| o.name.clone()),
        art: object.and_then(|o| o.card.map(|c| ImageKey::of(c, ArtSize::Small))),
        share: None,
    }
}

/// Objects that must never be merged into a group.
fn individual_objects(view: &PlayerView, lookup: &Lookup<'_>) -> HashMap<ObjectId, Individual> {
    separate_objects(view, lookup, true)
}

/// A block chooser can present identical incoming attackers in one row.
/// The battlefield still draws their separate arrows and attack destinations.
pub(crate) fn separate_objects(
    view: &PlayerView,
    lookup: &Lookup<'_>,
    separate_attackers: bool,
) -> HashMap<ObjectId, Individual> {
    let mut map = HashMap::new();
    for a in &view.combat.attackers {
        if a.blocked {
            map.insert(a.creature, Individual::Blocked);
        } else if separate_attackers {
            map.insert(a.creature, Individual::Attacking);
        }
    }
    for b in &view.combat.blockers {
        map.insert(b.blocker, Individual::Blocking);
    }
    for o in &view.battlefield {
        if let Some(host) = o.attached_to {
            map.entry(o.id).or_insert(Individual::Attached);
            map.entry(host).or_insert(Individual::HasAttachments);
        } else if o.attached_player().is_some() || o.paired_with().is_some() {
            map.entry(o.id).or_insert(Individual::Attached);
        }
    }
    for item in &view.stack {
        for target in &item.targets {
            if let TargetRef::Object(source) = target
                && lookup
                    .target(*source)
                    .is_some_and(|target| target.is_current)
            {
                map.entry(source.object).or_insert(Individual::Targeted);
            }
        }
    }
    for choice in &view.held_choices {
        if let Some(id) = choice.object {
            map.entry(id).or_insert(Individual::Chosen);
        }
    }
    for bearer in view.seats.iter().filter_map(|seat| seat.ring_bearer) {
        map.entry(bearer).or_insert(Individual::RingBearer);
    }
    map
}

/// Which permanents lie tucked under another (#305): by the host they lie
/// under, in the order they hang off it.
///
/// An aura, equipment or fortification lies under the permanent it is
/// attached to, whoever controls it — an Equipment's controller need not be
/// the equipped creature's (CR 301.5d), and Pacifism lies on the creature it
/// enchants, on that creature's side of the table. One attached to an
/// attachment lies under the same host, after it. Only a host that is drawn
/// takes anything, and one whose host is not on the battlefield stays in its
/// own row, where it can still be seen. A phased-out host is drawn (grey,
/// [`CardGroup::status`]), and what phased out with it (CR 702.26g) lies
/// under it as before.
fn tucked_under(view: &PlayerView) -> HashMap<ObjectId, Vec<ObjectId>> {
    let drawn: HashMap<ObjectId, Option<ObjectId>> = view
        .battlefield
        .iter()
        .map(|o| (o.id, o.attached_to))
        .collect();
    let mut under: HashMap<ObjectId, Vec<(usize, ObjectId)>> = HashMap::new();
    for (&id, &host) in &drawn {
        // Walk up to the last host that is drawn. The rules make no cycle,
        // and the bound is what keeps a malformed view from making one here.
        let (mut root, mut at, mut depth) = (None, host, 0);
        while let Some(next) = at.filter(|h| drawn.contains_key(h) && depth < drawn.len()) {
            root = Some(next);
            depth += 1;
            at = drawn[&next];
        }
        if let Some(root) = root {
            under.entry(root).or_default().push((depth, id));
        }
    }
    under
        .into_iter()
        .map(|(host, mut hanging)| {
            hanging.sort_unstable();
            (host, hanging.into_iter().map(|(_, id)| id).collect())
        })
        .collect()
}

/// Whether the table is waiting on `player` to answer something.
///
/// From turn 1 on that is one seat, [`PlayerView::awaiting`], the same in
/// every view. Before it every seat decides its opening hand at once (#257),
/// and `awaiting` names only this view's own seat, and only until it keeps:
/// the others still deciding are [`PlayerView::deciding`]. Reading
/// `awaiting` alone there lit this seat's rim and caret and nobody else's,
/// so a player who had kept saw a table waiting on no one while it waited
/// on three.
///
/// One predicate for every surface that marks a waited-on seat (the mat's
/// rim through [`SeatPod::is_awaited`], the seat bar's caret), so they cannot
/// disagree about who that is.
#[must_use]
pub fn is_awaited(view: &PlayerView, player: PlayerId) -> bool {
    if view.deciding.is_empty() {
        view.awaiting == Some(player)
    } else {
        view.deciding.contains(player)
    }
}

fn build_pod(
    view: &PlayerView,
    player: PlayerId,
    individual: &HashMap<ObjectId, Individual>,
    tucked: &HashMap<ObjectId, Vec<ObjectId>>,
    openings: &Openings<'_>,
    role: SeatRole,
    reg: Registry<'_>,
) -> SeatPod {
    let seat = view.seat(player);
    // A phased-out permanent is treated as though it does not exist (CR
    // 702.26b), so it counts in no summary; but it is still on the
    // battlefield and comes back, so the rows draw it, grey and faded, where
    // it lies (the owner, 13.10.2026). Its status keeps it out of every pile
    // of phased-in permanents (`ObjectSummaryKey` carries the status).
    let drawn: Vec<&PublicObject> = view.battlefield_of(player).collect();
    let permanents: Vec<&PublicObject> = drawn
        .iter()
        .copied()
        .filter(|o| !o.status.is_phased_out())
        .collect();
    let hanging: HashSet<ObjectId> = tucked.values().flatten().copied().collect();

    let lanes = LaneKind::ALL
        .iter()
        .map(|&kind| {
            let members: Vec<&PublicObject> = drawn
                .iter()
                .copied()
                .filter(|o| lane_of(o.types) == kind && !hanging.contains(&o.id))
                .collect();
            let mut groups = group_objects(
                kind,
                &members,
                individual,
                openings.activatable,
                openings.proposed,
                reg,
            );
            for group in &mut groups {
                let Some(under) = tucked.get(&group.representative) else {
                    continue;
                };
                let section = group.section;
                group.attached = under
                    .iter()
                    .filter_map(|&id| view.object(id))
                    .map(|obj| {
                        card_group(
                            obj,
                            Some(Individual::Attached),
                            openings.activatable.contains(&obj.id),
                            openings.proposed.get(&obj.id).copied(),
                            section,
                            reg,
                        )
                    })
                    .collect();
            }
            // A copy wears its original's printing where this view shows
            // it (report 02), which the grouping above has no view to ask;
            // nor has it the seats, which say who bears the Ring.
            for group in &mut groups {
                wear_shown_prints(group, view, reg);
                group.ring_bearer = view.seat_of_ring_bearer(group.representative).is_some();
            }
            Lane { kind, groups }
        })
        .collect();

    SeatPod {
        player,
        life: seat.map_or(0, |s| s.life),
        poison: seat.map_or(0, |s| s.poison),
        energy: seat.map_or(0, |s| s.energy),
        hand_count: seat.map_or(0, |s| s.hand_count),
        library_count: seat.map_or(0, |s| s.library_count),
        graveyard_count: seat.map_or(0, |s| s.graveyard_count),
        has_lost: seat.is_some_and(baylee_view::SeatView::has_lost),
        is_local: player == view.seat,
        is_active: view.is_active(player),
        is_awaited: is_awaited(view, player),
        role,
        lanes,
        piles: zone_piles_with_registry(view, player, reg),
        tokens: token_chips(&permanents),
        threat: threat_summary(&permanents, seat.map_or(0, |s| s.hand_count)),
    }
}

/// Orders one row's permanents by [`Section`] and piles identical ones,
/// keeping anything individually significant on its own.
///
/// Identical permanents pile on any row, cards as well as tokens (the owner,
/// 25.09: eight Forests and three Llanowar Elves lying singly on a roomy row
/// were not what he asked for). It used to take a row that had to fan:
/// `docs/dev/observed-faults.md` 19 was a second Forest vanishing into a
/// count and coming back out when one of the two tapped, the board
/// rearranging itself every time a land paid for something. That is now what
/// a pile is for, and said out loud: the key splits a pile by every
/// difference a player reads (`ObjectSummaryKey`: tapped, summoning sick,
/// counters, damage, attached, power and toughness, controller and the
/// rest), so a tapped Forest stands as a pile of its own beside the untapped
/// ones, and a Soldier given a +1/+1 counter leaves its pile for one of
/// Soldiers that each carry one.
fn group_objects(
    kind: LaneKind,
    objects: &[&PublicObject],
    individual: &HashMap<ObjectId, Individual>,
    activatable: &HashSet<ObjectId>,
    proposed: &HashMap<ObjectId, Proposal>,
    reg: Registry<'_>,
) -> Vec<CardGroup> {
    let mut groups: Vec<CardGroup> = Vec::new();
    let mut index: HashMap<(baylee_view::ObjectSummaryKey, Option<Proposal>), usize> =
        HashMap::new();

    // Sort first so grouping and ordering are both deterministic: the same
    // board always produces the same scene, which is what lets the renderer
    // diff frames instead of rebuilding them. Section first (#263), then
    // rank, name and id.
    let mut sorted: Vec<(Section, u8, &PublicObject)> = objects
        .iter()
        .map(|&obj| {
            let (section, rank) = section_of(obj, kind, reg);
            (section, rank, obj)
        })
        .collect();
    sorted.sort_by(|a, b| (a.0, a.1, &a.2.name, a.2.id).cmp(&(b.0, b.1, &b.2.name, b.2.id)));

    for (section, _, obj) in sorted {
        let can_act = activatable.contains(&obj.id);
        let reason = individual.get(&obj.id).copied();
        // A card stands alone when something about this particular
        // permanent makes it not interchangeable — an aura on it, a spell
        // pointed at it — and the reason travels with it: it is why the card
        // is drawn on its own. A face-down permanent stands alone too: two
        // of them look alike and need not be alike, and a pile would say
        // they are.
        let proposal = proposed.get(&obj.id).copied();
        if reason.is_some() || obj.status.is_face_down() {
            groups.push(card_group(obj, reason, can_act, proposal, section, reg));
            continue;
        }
        // What is proposed for it is part of what it is merged on: the
        // Soldiers declared at one seat are a card of their own, beside the
        // ones declared at another and the ones not declared at all.
        let key = (obj.summary_key(), proposal);
        if let Some(&i) = index.get(&key) {
            groups[i].members.push(obj.id);
            // "All", not "any" — see `CardGroup::activatable`.
            groups[i].activatable &= can_act;
        } else {
            index.insert(key, groups.len());
            groups.push(card_group(obj, None, can_act, proposal, section, reg));
        }
    }

    for group in &mut groups {
        group.members.sort();
    }
    groups
}

/// Draws `group`, and every card under it, through [`art_in`] and
/// [`original_in`]: the printing a copy wears is the one `view` shows of its
/// original.
fn wear_shown_prints(group: &mut CardGroup, view: &PlayerView, reg: Registry<'_>) {
    if let Some(obj) = view.object(group.representative) {
        group.art = art_in(obj, ArtSize::Small, reg, view);
        group.original = original_in(obj, ArtSize::Small, reg, view);
    }
    for under in &mut group.attached {
        wear_shown_prints(under, view, reg);
    }
}

fn card_group(
    obj: &PublicObject,
    individual: Option<Individual>,
    activatable: bool,
    proposed: Option<Proposal>,
    section: Section,
    reg: Registry<'_>,
) -> CardGroup {
    // What the plate is set against, worked out once with the picture: the
    // drawn print's box, the view's base where the print says none.
    let printed = printed_of(obj, reg);
    CardGroup {
        representative: obj.id,
        members: vec![obj.id],
        name: obj.name.to_string(),
        power: obj.power,
        toughness: obj.toughness,
        base_power: printed.map_or(obj.base_power, |(power, _)| Some(power)),
        base_toughness: printed.map_or(obj.base_toughness, |(_, toughness)| Some(toughness)),
        damage: obj.damage,
        loyalty: obj.loyalty,
        // A staged tap is drawn turned: the preview of the payment the
        // player is about to send, which the view cannot say yet.
        status: if proposed == Some(Proposal::Staged) {
            ObjectStatus::from_bits(obj.status.bits() | ObjectStatus::TAPPED.bits())
        } else {
            obj.status
        },
        counters: obj.counters.clone(),
        badges: KeywordBadge::from_bits(obj.keywords),
        // A token has no printing, so for as long as this read only `card` a
        // token had no picture and the renderer fell back to drawing its
        // face: a flat coloured rectangle with a name across it, which is
        // what forty Soldiers looked like. The engine stamps the token id on
        // the object for exactly this, and `PublicObject::token` says so —
        // and a token some copy effect made carries neither, which is what
        // `art_of` asks the registry about.
        art: art_of(obj, ArtSize::Small, reg),
        provenance: provenance_of(obj, reg),
        original: original_of(obj, ArtSize::Small, reg),
        summoning_sick: asleep(obj),
        activatable,
        commander: obj.commander,
        ring_bearer: false,
        individual,
        proposed,
        section,
        attached: Vec::new(),
    }
}

/// Counted token chips across a whole board.
fn token_chips(permanents: &[&PublicObject]) -> Vec<TokenChip> {
    // Value is (total, tapped).
    let mut by_shape: HashMap<TokenShape, (u32, u32)> = HashMap::new();
    for obj in permanents.iter().filter(|o| o.card.is_none()) {
        let entry = by_shape
            .entry((obj.name.to_string(), obj.power, obj.toughness))
            .or_insert((0, 0));
        entry.0 += 1;
        if obj.status.is_tapped() {
            entry.1 += 1;
        }
    }
    let mut chips: Vec<TokenChip> = by_shape
        .into_iter()
        .map(|((name, power, toughness), (count, tapped))| TokenChip {
            name,
            count,
            power,
            toughness,
            tapped,
        })
        .collect();
    // Biggest group first — that is the one that decides the turn — then by
    // name so the order is stable frame to frame.
    chips.sort_by(|a, b| b.count.cmp(&a.count).then_with(|| a.name.cmp(&b.name)));
    chips
}

fn threat_summary(permanents: &[&PublicObject], cards_in_hand: u32) -> ThreatSummary {
    let mut summary = ThreatSummary {
        cards_in_hand,
        ..ThreatSummary::default()
    };
    for obj in permanents {
        let untapped = !obj.status.is_tapped();
        if obj.types.contains(TypeSet::LAND) && untapped {
            summary.open_mana += 1;
        }
        if !obj.types.contains(TypeSet::CREATURE) {
            continue;
        }
        let defender = obj.keywords & keyword_bits::DEFENDER != 0;
        if untapped {
            summary.potential_blockers += 1;
            if !defender {
                summary.potential_attackers += 1;
                // Summoning-sick creatures still threaten next turn, but the
                // number a player needs *now* is what can swing this turn.
                if !obj.summoning_sick {
                    summary.attack_power += i32::from(obj.power.unwrap_or(0));
                }
            }
            if obj.keywords & (keyword_bits::FLYING | keyword_bits::REACH) != 0 {
                summary.air_defence += 1;
            }
        }
    }
    summary
}

// `badge_counters` used to live here: the counters "worth drawing as a badge",
// which meant everything except `-1/-1` on the grounds that the projected
// numbers already carry it. Nothing ever called it, and by the time something
// did — `cardplate::Corner` — the rule had turned out to be wrong: a 3/3 and a
// 1/1 wearing two `+1/+1` counters plate identically, and so do a 3/3 and a
// 5/5 wearing two `-1/-1`. The chip is the only thing that tells them apart,
// so `Corner::of` reads `counters` whole and silences exactly one counter, the
// saga's, because its plate says the same number.

#[cfg(test)]
mod tests;
