use crate::counters::{CounterEntry, CounterKind};
use crate::log::LogZone;
use crate::player_view::WordChange;
use crate::status::ObjectStatus;
use baylee_core::color::ColorSet;
use baylee_core::ids::{AbilityRef, CardIndex, ObjectId, PlayerId, PrintRef, TargetRef};
use baylee_core::mana::ManaCost;
use baylee_core::types::{SubtypeSet, SupertypeSet, TypeSet};
use serde::{Deserialize, Serialize};

mod ability;
pub use ability::AbilitySource;
mod marks;
pub use marks::{PermanentMark, PermanentMarks};

// ------------------------------------------------------------------- objects

/// An offered damage source, described as the exact rules incarnation that
/// was offered. Names and card identities obey the viewing seat's entitlement.
#[derive(Clone, PartialEq, Eq, Debug, Serialize, Deserialize)]
pub struct DamageSourceView {
    /// Exact object and incarnation selected by the source-choice action.
    pub source: baylee_core::ids::DamageSourceRef,
    /// Projected or historical public name, including copy and token names.
    pub name: String,
    /// Entitled backing card identity; never a later hidden incarnation.
    pub card: Option<CardIdentity>,
    /// Entitled printed rules face, if this source has one.
    pub rules: Option<RulesFace>,
    /// Registry token identity, if applicable.
    pub token: Option<u16>,
    /// Controller of the source in the described incarnation.
    pub controller: PlayerId,
    /// Zone of the described incarnation, not a later card's present zone.
    pub zone: LogZone,
    /// True when this exact incarnation still exists in the game.
    pub is_current: bool,
    /// Stack objects referring to this exact incarnation.
    pub referenced_by: Vec<ObjectId>,
    /// Projected source colors.
    pub colors: ColorSet,
    /// Projected card types.
    pub types: TypeSet,
    /// Projected power, when defined.
    pub power: Option<i16>,
    /// Projected toughness, when defined.
    pub toughness: Option<i16>,
    /// Projected keyword bitset, as on public objects.
    pub keywords: u128,
}

/// Identity of the card backing an object, when the viewing seat may know it.
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug, Serialize, Deserialize)]
pub struct CardIdentity {
    /// Rules identity (index into the compiled card registry).
    pub index: CardIndex,
    /// Print identity (index into [`GameStatic::prints`]).
    ///
    /// [`GameStatic::prints`]: crate::GameStatic::prints
    pub print: PrintRef,
    /// Which face is currently up (MDFC, transform, flip).
    pub face: u8,
}

/// The primary printed rules face of an object.
///
/// For an ordinary card it is the card and the face it shows. It differs from
/// [`PublicObject::card`] exactly where a player would be misled by reading
/// that instead: a copy's abilities are the copied card's (CR 707.2), so a
/// Spark Double that became a Solemn Simulacrum offers Solemn's abilities and
/// its rows are Solemn's sentences — and an index into the Spark Double's own
/// text names nothing, or the wrong thing. A token copy has no card at all
/// and still has a face here.
///
/// A composed copy can retain clauses from other printed faces. For such
/// lists, [`PublicObject::ability_sources`] resolves individual runtime indices;
/// they must not be treated as indices into this primary face's printed list.
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug, Serialize, Deserialize)]
pub struct RulesFace {
    /// The card the abilities are printed on.
    pub card: CardIndex,
    /// Which of its faces.
    pub face: u8,
}

/// A card name chosen for a permanent (CR 201.4): the card and the face whose
/// name it is. A card name, not a card: a client draws the name, and a copy
/// of the named card anywhere at the table answers to it.
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug, Serialize, Deserialize)]
pub struct NamedFace {
    /// The card the name is printed on.
    pub card: CardIndex,
    /// Which of its faces, since a back face's name may be chosen too
    /// (CR 201.4d).
    pub face: u8,
}

impl From<CardIdentity> for RulesFace {
    /// The card itself and the face it shows — which is what a card that is
    /// not a copy has its abilities printed on.
    fn from(card: CardIdentity) -> Self {
        Self {
            card: card.index,
            face: card.face,
        }
    }
}

/// What a stack entry is, beyond the object carrying it.
///
/// A permanent's ability on the stack has no card of its own — it is a
/// separate object whose only identity is "ability *n* of card *c*, put
/// there by permanent *p*". Without this a client can only render an
/// anonymous entry: it knows a trigger is resolving but not whose, and
/// not which of the three abilities on that permanent it is.
///
/// The [`AbilityRef`] is the same handle a player's standing answer is
/// stored under, so "always yes for this" and "this is what is on the
/// stack" name the same thing. It is optional because a token, a token
/// copy and an emblem have no card to name (CR 111.1, CR 114.2): their
/// abilities are addressed by nothing, and a standing answer cannot be
/// filed against one. It used to be card index 0 — a real card, and the
/// same one for every such ability.
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug, Serialize, Deserialize)]
pub enum StackItem {
    /// A spell: the card itself is on the stack, and [`PublicObject::card`]
    /// already identifies it.
    Spell,
    /// An activated or triggered ability.
    Ability {
        /// The permanent, spell or emblem the ability came from. It may
        /// already have left the battlefield — the ability on the stack is
        /// independent of its source (CR 113.7a) — so a client should fall
        /// back to the name below when it can no longer find the object.
        source: ObjectId,
        /// Which ability of which card, stable across games — `None` when
        /// the source has no card and there is no such handle.
        ability: Option<AbilityRef>,
        /// Where this ability's printed sentence is, when it is known.
        ///
        /// A separate field rather than more of [`AbilityRef`], because
        /// that handle is also what a player's standing answer is filed
        /// under: it names an ability across games and printings, and a
        /// sentence index is about one printing's text.
        ///
        /// An index into [`Self::Ability::rules`]'s card, which is not
        /// always the source's: a copy's ability is printed on the card it
        /// copied.
        text: Option<StackText>,
        /// The card this ability is printed on, when a card prints it —
        /// captured with the ability as it was put on the stack, like the
        /// ability itself (CR 113.7a), so it outlives the source and
        /// anything the source becomes. `None` for a token's ability and an
        /// emblem's. For a triggered ability a continuous effect granted
        /// (Sheltered by Ghosts' ward), the **grantor's** face, while
        /// `ability` stays the holder's synthetic handle: the two naming
        /// different cards is what says "granted" (`docs/protocol/views.md`
        /// §"What an ability on the stack says it does (view version 17)").
        rules: Option<RulesFace>,
        /// Token definition and ability captured before its source disappeared.
        #[serde(default, skip_serializing_if = "baylee_core::wire::left_out")]
        token: Option<TokenAbility>,
    },
}

/// A registry token's exact ability, independent of the source's lifetime.
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug, Serialize, Deserialize)]
pub struct TokenAbility {
    /// Stable token registry id.
    pub token: u16,
    /// Index in that token definition's ability list.
    pub index: u32,
}

/// One triggered ability its controller is putting on the stack (CR 603.3b),
/// for the seat being asked ([`crate::PlayerView::trigger_order`]).
///
/// It is no object yet: [`Self::handle`] names it to the question and to
/// nothing else. Everything here is what the seat asked may know of an
/// ability it controls; what its event was about is told only as far as the
/// seat can see it, so a card that went into another player's hand is not
/// named by a trigger about it.
#[derive(Clone, PartialEq, Eq, Debug, Serialize, Deserialize)]
pub struct OrderedTrigger {
    /// The handle `Pending::Arrange` offers it as, and an answer names it by.
    pub handle: ObjectId,
    /// What it will be on the stack: its source, which ability it is, and
    /// where its sentence is. Always [`StackItem::Ability`].
    ///
    /// Its `ability`, else its `token`, is the key a player's preference is
    /// remembered under: stable across games and printings, where
    /// [`Self::handle`] and `source` last one question and one game.
    pub item: StackItem,
    /// What its source is called, as this seat may read it.
    pub name: String,
    /// Triggers with the same number need no order between them: they do the
    /// same thing about the same thing, and swapping two of them leaves a
    /// game nobody could tell apart. A client may draw them as one row with
    /// a count, as long as its answer lists every handle.
    pub twin: u32,
    /// The object its event was about, while this seat can see it.
    #[serde(default, skip_serializing_if = "baylee_core::wire::left_out")]
    pub about_object: Option<ObjectId>,
    /// What that object is called, as this seat may read it.
    #[serde(default, skip_serializing_if = "baylee_core::wire::left_out")]
    pub about_name: Option<String>,
    /// Who controlled that object, else the player its event was about:
    /// "that land's controller", "that player".
    #[serde(default, skip_serializing_if = "baylee_core::wire::left_out")]
    pub about_player: Option<PlayerId>,
    /// The amount its event carried, "that much": damage dealt, life gained.
    #[serde(default, skip_serializing_if = "baylee_core::wire::left_out")]
    pub amount: Option<u32>,
    /// Whether targets are chosen as it goes on the stack (CR 603.3d): after
    /// this question, in the order it gives.
    #[serde(default, skip_serializing_if = "baylee_core::wire::left_out")]
    pub asks_targets: bool,
    /// Whether a mode is chosen as it goes on the stack (CR 603.3c).
    #[serde(default, skip_serializing_if = "baylee_core::wire::left_out")]
    pub modal: bool,
}

/// Where an ability's printed sentence is, so a client can draw a stack
/// entry as what the ability *does*.
///
/// The engine carries no card text and a client's text is whatever
/// printing and language that player chose, so neither end can be handed
/// the sentence itself. What travels is where to find it: which face, and
/// which sentence of that face — computed by `cargo xtask codegen` from
/// the **English** oracle text against the compiled ability list, which is
/// why [`StackText::of`] comes with it.
///
/// It is absent for an ability whose sentence is not known: one belonging
/// to a token, a token copy or an emblem (CR 111.1, CR 114.2), one a
/// continuous effect granted, and the handful of printed ones no sentence
/// fits (a keyword's own trigger has none of its own). A client draws
/// those as it drew every ability before this field existed.
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug, Serialize, Deserialize)]
pub struct StackText {
    /// Which face of the card the ability came from.
    ///
    /// Not the face the source is showing now: an ability on the stack is
    /// independent of its source (CR 113.7a), which may have transformed
    /// or died since. A client splits *this* face's text, and borrows
    /// this face's picture, so the two agree with each other and with the
    /// ability that is actually resolving.
    pub face: u8,
    /// 0-based index into that face's sentences.
    pub line: u8,
    /// How many sentences the **English** text of that face has.
    ///
    /// The index was computed against English; a client resolves it
    /// against a localized printing, which may be pre-errata wording or a
    /// translation that joins two lines into one. An index merely out of
    /// range is caught by anyone — one that is *in* range and points a
    /// sentence off is shown to the player as precise text and is worse
    /// than no text at all. A client whose own split of the text it holds
    /// yields a different number must refuse the whole answer.
    pub of: u8,
}

/// An object a seat can see, with its characteristics already projected
/// through the layer system.
///
/// The projected fields are what a client renders. They are *not* the printed
/// values: a Mountain animated into a 4/4 arrives here as a creature with
/// power 4, and a clone of Serra Angel arrives with Serra Angel's name.
#[derive(Clone, PartialEq, Eq, Debug, Serialize, Deserialize)]
#[allow(clippy::struct_excessive_bools)] // independent public facts, each its own wire field
pub struct PublicObject {
    /// Effective typed word substitutions, separate from the unchanged Oracle.
    #[serde(default, skip_serializing_if = "baylee_core::wire::left_out")]
    pub word_changes: Vec<WordChange>,
    /// Engine object handle; stable while the object stays in its zone.
    pub id: ObjectId,
    /// Backing card, when the viewing seat is entitled to know it. `None` for
    /// tokens, emblems, and face-down permanents the seat may not look at.
    #[serde(default, skip_serializing_if = "baylee_core::wire::left_out")]
    pub card: Option<CardIdentity>,
    /// The card this object's abilities are printed on ([`RulesFace`]).
    ///
    /// Equal to [`Self::card`]'s index and face for every object that is not
    /// a copy, and gated on the same entitlement: a face-down permanent the
    /// seat may not look at names no card here either. `None` for a registry
    /// token (which [`Self::token`] names) and an emblem.
    #[serde(default, skip_serializing_if = "baylee_core::wire::left_out")]
    pub rules: Option<RulesFace>,
    /// The existing exiled prepare copy, frozen even if this permanent changes.
    #[serde(default, skip_serializing_if = "baylee_core::wire::left_out")]
    pub prepared_spell: Option<RulesFace>,
    /// Composed rules provenance. Empty for ordinary printed lists. On an
    /// ability on the stack, contains only the captured selected entry.
    /// Face-down objects expose none, even to a seat allowed to see their card.
    #[serde(default, skip_serializing_if = "baylee_core::wire::left_out")]
    pub ability_sources: Vec<AbilitySource>,
    /// Projected name. Present even when `card` is `None`, so tokens and
    /// face-down permanents still render a label ("Soldier", "Face-down").
    pub name: crate::SharedName,
    /// Controller.
    pub controller: PlayerId,
    /// Owner — differs from the controller under control-changing effects, and
    /// clients mark that difference because it decides where the card returns.
    pub owner: PlayerId,
    /// Designated protector of a live battle, independent of its controller.
    #[serde(default, skip_serializing_if = "baylee_core::wire::left_out")]
    pub battle_protector: Option<PlayerId>,
    /// Whether this object is one of its owner's commanders (CR 903.3).
    ///
    /// Public information wherever the object itself is: a commander is
    /// designated openly at the start of the game, so knowing that *this*
    /// card is one reveals nothing the table did not already share.
    ///
    /// Carried on the object even though [`SeatView::commanders`] already
    /// names the same ids, because every renderer that draws a card has a
    /// `PublicObject` in hand and would otherwise have to carry the seat
    /// list down with it. The host asserts the two agree.
    ///
    /// [`SeatView::commanders`]: crate::SeatView::commanders
    #[serde(default, skip_serializing_if = "baylee_core::wire::left_out")]
    pub commander: bool,
    /// Status bits.
    pub status: ObjectStatus,
    /// Projected types.
    pub types: TypeSet,
    /// Projected supertypes.
    pub supertypes: SupertypeSet,
    /// Projected subtypes.
    ///
    /// Carried for the same reason as [`Self::types`]: a client that builds a
    /// type line cannot derive it from the printed card. An animated land is
    /// genuinely a `Creature — Elemental`, and a card that gained a type keeps
    /// its printed ones — only the projection knows the answer.
    pub subtypes: SubtypeSet,
    /// Creature type named for this permanent (Reflections of Littjara, Cavern of Souls).
    #[serde(default, skip_serializing_if = "baylee_core::wire::left_out")]
    pub chosen_subtype: Option<baylee_core::ids::SubtypeId>,
    /// Second basic land type chosen as this permanent entered.
    #[serde(default, skip_serializing_if = "baylee_core::wire::left_out")]
    pub second_chosen_subtype: Option<baylee_core::ids::SubtypeId>,
    /// Card type chosen as this permanent entered (Serra's Emissary, CR 205.2a).
    #[serde(default, skip_serializing_if = "baylee_core::wire::left_out")]
    pub chosen_card_type: Option<TypeSet>,
    /// Number chosen for this permanent's active rules acquisition.
    #[serde(default, skip_serializing_if = "baylee_core::wire::left_out")]
    pub chosen_number: Option<u8>,
    /// Card name chosen for this permanent as it entered (Pithing Needle).
    /// Public: the choice is announced as it is made.
    #[serde(default, skip_serializing_if = "baylee_core::wire::left_out")]
    pub chosen_name: Option<NamedFace>,
    /// Opponent publicly chosen as this permanent entered (Black Vise).
    #[serde(default, skip_serializing_if = "baylee_core::wire::left_out")]
    pub chosen_opponent: Option<PlayerId>,
    /// Color publicly chosen for this permanent or spell as it entered or was cast.
    #[serde(default, skip_serializing_if = "baylee_core::wire::left_out")]
    pub chosen_color: Option<baylee_core::mana::ManaColor>,
    /// Value of X announced for this spell or ability on the stack (CR 601.2b).
    #[serde(default, skip_serializing_if = "baylee_core::wire::left_out")]
    pub chosen_x: Option<u32>,
    /// Face-up exiled cards linked to this permanent (Extraplanar Lens, CR 607).
    /// Face-down exiled cards (CR 406.3) are never listed here.
    #[serde(default, skip_serializing_if = "baylee_core::wire::left_out")]
    pub linked_exile: Vec<ObjectId>,
    /// A Room's doors (CR 709.5c): `[left, right]`, each `true` while that
    /// half is unlocked; `None` for anything that is not a Room on the
    /// battlefield. Public, as the designations are. A locked half has no
    /// name, mana cost or rules text on the battlefield (CR 709.5), which
    /// the other fields already say; this says which half is which.
    #[serde(default, skip_serializing_if = "baylee_core::wire::left_out")]
    pub unlocked_doors: Option<[bool; 2]>,
    /// Whether this face-up exiled card is suspended. Its time counters are public.
    #[serde(default, skip_serializing_if = "baylee_core::wire::left_out")]
    pub suspended: bool,
    /// Whether this face-up exiled card is plotted (`CR 702.170`).
    #[serde(default, skip_serializing_if = "baylee_core::wire::left_out")]
    pub plotted: bool,
    /// Whether this face-up exiled card was exiled by a warp delayed trigger
    /// and may be cast from exile on a later turn (`CR 702.185a–b`).
    #[serde(default, skip_serializing_if = "baylee_core::wire::left_out")]
    pub warped: bool,
    /// Whether this permanent on the battlefield is suspected (`CR 701.60`).
    #[serde(default, skip_serializing_if = "baylee_core::wire::left_out")]
    pub suspected: bool,
    /// The marks it carries on the battlefield: monstrous, renowned, saddled,
    /// solved, harnessed. None while it is phased out, as for
    /// [`Self::suspected`], which was there first and has its own field.
    ///
    /// Left out of the frozen version-113 layout a Tower worker still sends
    /// (`crate::seats::with_legacy_mana`): there it reads as none.
    #[serde(
        default,
        skip_serializing_if = "marks::left_out",
        deserialize_with = "crate::seats::read_legacy"
    )]
    pub marks: PermanentMarks,
    /// Public Class designation (CR 717). Level 1 is shown for a face-up
    /// Class. An established higher level remains visible through any change
    /// to the permanent's face or types.
    #[serde(default, skip_serializing_if = "baylee_core::wire::left_out")]
    pub class_level: Option<u8>,
    /// Which token this is, for permanents with no card behind them.
    ///
    /// The index into `baylee_cards::tokens::ALL`. A token has no printing
    /// and therefore no [`Self::card`], which left a client with nothing to
    /// draw but a coloured rectangle; this is the handle it keys token art
    /// on, and the one thing that distinguishes a Treasure from a Clue when
    /// both project to "an artifact named something". `None` for cards and
    /// for the tokens a copy effect makes, which are copies of a card rather
    /// than of a registry token.
    #[serde(default, skip_serializing_if = "baylee_core::wire::left_out")]
    pub token: Option<u16>,
    /// Projected colors.
    pub colors: ColorSet,
    /// Projected mana value.
    ///
    /// The stack shows what a spell actually cost to cast rather than what
    /// its card prints, and a graveyard or exile card is often the one whose
    /// cost decides whether it can be played from there.
    pub mana_value: u32,
    /// Projected keyword bitset (`baylee_cards_dsl::KeywordSet` bits).
    pub keywords: u128,
    /// Projected power, for creatures.
    pub power: Option<i16>,
    /// Projected toughness, for creatures.
    pub toughness: Option<i16>,
    /// The power the card itself prints, before any continuous effect.
    ///
    /// Carried beside the projection rather than derived from it, because a
    /// client cannot run the layer system and the two numbers differ for
    /// four unrelated reasons — an anthem, a counter, a pump spell, a copy
    /// effect. Only the engine can say which base a permanent has: a Clone's
    /// base is the *copied* card's printed body (CR 706.2), not the Clone's
    /// own, and a token's is whatever minted it.
    ///
    /// The client draws it under the corner plate, which sits exactly where
    /// a real card prints its power and toughness and therefore hides them.
    /// `None` for anything that is not a creature, and for a creature whose
    /// base the engine has no number for.
    #[serde(default, skip_serializing_if = "baylee_core::wire::left_out")]
    pub base_power: Option<i16>,
    /// The toughness the card itself prints. See [`Self::base_power`].
    #[serde(default, skip_serializing_if = "baylee_core::wire::left_out")]
    pub base_toughness: Option<i16>,
    /// Loyalty, for planeswalkers.
    #[serde(default, skip_serializing_if = "baylee_core::wire::left_out")]
    pub loyalty: Option<u16>,
    /// Damage marked this turn.
    #[serde(default, skip_serializing_if = "baylee_core::wire::left_out")]
    pub damage: u16,
    /// Counters on the object. An ability on the stack has none: there they
    /// are the ones it goes on about ("the same number and kind of
    /// counters"), which whoever answers for it has to know.
    #[serde(default, skip_serializing_if = "baylee_core::wire::left_out")]
    pub counters: Vec<CounterEntry>,
    /// What this is attached to (auras, equipment, fortifications).
    #[serde(default, skip_serializing_if = "baylee_core::wire::left_out")]
    pub attached_to: Option<ObjectId>,
    /// Targets, for objects on the stack (and `[TargetRef::Player(p)]` for
    /// player-attached Auras on the battlefield; see [`Self::attached_player`]).
    #[serde(default, skip_serializing_if = "baylee_core::wire::left_out")]
    pub targets: Vec<TargetRef>,
    /// What this is, for objects on the stack; `None` everywhere else.
    #[serde(default, skip_serializing_if = "baylee_core::wire::left_out")]
    pub stack_item: Option<StackItem>,
    /// How many times this spell on the stack was kicked (CR 702.33d), which
    /// was announced as it was cast (CR 601.2b). Zero everywhere else.
    #[serde(default, skip_serializing_if = "baylee_core::wire::left_out")]
    pub times_kicked: u8,
    /// Whether this spell on the stack had its buyback cost paid (CR
    /// 702.27a): it goes back to its owner's hand as it resolves.
    #[serde(default, skip_serializing_if = "baylee_core::wire::left_out")]
    pub bought_back: bool,
    /// Whether this is a creature that has *not* been under its controller's
    /// control continuously since their most recent turn began, and has no
    /// haste (CR 302.6) — so it cannot attack, and cannot pay `{T}` or `{Q}`
    /// for an ability of its own.
    ///
    /// Creatures only, which is narrower than it reads: the field once
    /// answered "did this permanent enter this turn", and a land played this
    /// turn came back `true` for a question the rules never ask about lands.
    /// It also holds through an opponent's turn, because the clock it is
    /// measured against is the controller's own.
    #[serde(default, skip_serializing_if = "baylee_core::wire::left_out")]
    pub summoning_sick: bool,
    /// Whether an effect keeps this permanent from untapping during its
    /// controller's next untap step (CR 502.3): Ojutai's "doesn't untap
    /// during its controller's next untap step", an exerted creature
    /// (CR 701.43a), a Paralyze. The engine's untap step reads the same
    /// rule (`baylee_engine::effects::keeps_tapped`).
    ///
    /// Battlefield and phased in only. A stun counter is not this: it is in
    /// [`Self::counters`] and replaces the untap rather than forbidding it
    /// (CR 122.1d). Untapped permanents can carry it too, since the effect
    /// waits for the next untap step either way.
    ///
    /// Left out of the frozen version-113 layout a Tower worker still sends
    /// (`crate::seats::with_legacy_mana`): there it reads `false`.
    #[serde(
        default,
        skip_serializing_if = "crate::seats::omit_legacy",
        deserialize_with = "crate::seats::read_legacy"
    )]
    pub does_not_untap: bool,
    /// Mana this permanent can make through an ability it does not print.
    ///
    /// A projected *characteristic* like the ones above, and carried for the
    /// same reason: a land under a Chromatic Lantern taps for any colour, and
    /// there is no card anywhere a client could read that off — the ability
    /// exists only in the effect table. Without this a client's mana planner
    /// counts such a land for nothing and the player taps it by hand.
    ///
    /// `None` for everything that has no such ability, and for a granted
    /// ability too complicated to reduce to "n mana of these colours".
    #[serde(default, skip_serializing_if = "baylee_core::wire::left_out")]
    pub granted_mana: Option<GrantedMana>,
    /// Spending permission scoped to activation costs of this object.
    pub ability_mana_spending: baylee_core::mana::ManaSpending,
    /// Which colours a **printed** mana ability of this permanent makes, when
    /// the printing does not say.
    ///
    /// The field beside it covers an ability that is on no card; this one
    /// covers an ability that is, and still cannot be read alone. Reflecting
    /// Pool, Exotic Orchard and Fellwar Stone are "one mana of any type that
    /// a land on *that* side of the table could produce", and Command Tower,
    /// Arcane Signet, Commander's Sphere and Path of Ancestry are "any colour
    /// in your commander's identity" — the words are printed, the answer is
    /// the board's. So too for an ability that is one "if" (Gemstone Caverns,
    /// River of Tears): the colours of the side that runs now.
    ///
    /// It is the first that needs a board and no other, which is the same
    /// bargain [`GrantedMana::slot`] strikes: no card in the pool prints two,
    /// and a permanent that did would have its second refused rather than
    /// guessed at — a refused tap costs a player one manual tap, and a wrong
    /// one strands a mana run with the permanent already tapped.
    ///
    /// **Colours only, and no amount.** The ability is printed, so how much
    /// it makes is on the card and the client reads it there; the colours are
    /// the one thing that is not. The union a Reflecting Pool reads is over
    /// `produced_colors`, which is a *projected* characteristic — an animated
    /// land, a land that has lost its abilities and a Chromatic Lantern's
    /// grant are all in it and none of them is in the registry — so a client
    /// re-deriving it would over-count, and over-counting is the direction
    /// that leaves a board half tapped when the engine refuses the colour.
    ///
    /// `None` means there is nothing here to plan with: no such ability, or
    /// one that makes nothing right now. A lone Reflecting Pool contributes
    /// nothing to the union it reads, so it taps for no colour at all.
    #[serde(default, skip_serializing_if = "baylee_core::wire::left_out")]
    pub board_mana: Option<BoardMana>,
    /// What the viewing seat may pay to cast this card from its graveyard:
    /// the cost of a flashback it has right now (CR 702.34a).
    ///
    /// A projected characteristic like [`Self::granted_mana`], and carried
    /// for the same reason: the grant exists only in the effect table. The
    /// engine offers a graveyard spell in `LegalActions::castable` only once
    /// its cost is already floating, so a planner that could not see the
    /// card was castable never tapped for it — Snapcaster Mage's Opt ended
    /// the turn in the graveyard beside an untapped Island (#242).
    ///
    /// A printed flashback is priced at what the card prints (Memory Deluge's
    /// `{5}{U}{U}`); a granted one at the card's own mana cost, and so is a
    /// permanent card a graveyard permission lets the seat cast (Muldrotha,
    /// Wrenn and Realmbreaker's emblem), which is no flashback but is the
    /// same question for the planner. A card with escape is priced at its
    /// escape mana once its owner's graveyard holds the other cards it
    /// exiles (Uro, Titan of Nature's Wrath), and at nothing before.
    ///
    /// Graveyard only, and per viewer: `None` unless this seat may cast the
    /// card, which is only ever from its own graveyard.
    #[serde(default, skip_serializing_if = "baylee_core::wire::left_out")]
    pub flashback: Option<ManaCost>,
    /// Granted definitions, each carrying its stable identity explicitly.
    /// Entries may disappear without renumbering the remaining abilities.
    /// Empty for anything that is not a permanent, and for a permanent
    /// granted nothing.
    ///
    /// Per viewer: a grantor this seat may not see — gone to a hand or a
    /// library since, or face down — is an entry with every field `None`.
    /// A nontoken card keeps its handle across zones (#240), so naming it
    /// would say which card in a hidden zone it is.
    #[serde(default, skip_serializing_if = "baylee_core::wire::left_out")]
    pub grants: Vec<GrantSource>,
}

/// Where a granted ability comes from, as far as the viewing seat may know.
///
/// The ability is printed on no card the permanent has: a land under a
/// Chromatic Lantern prints nothing about the `{T}` it was given. The
/// grantor prints it, in a sentence saying the permanent "has" it
/// (CR 113.10), and this says which grantor and which sentence.
#[derive(Clone, Debug, Default, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct GrantSource {
    /// Stable runtime identity in the granted action partition.
    pub slot: u32,
    /// Complete activated definition on `rules`, for an inherited printed ability.
    pub ability: Option<u32>,
    /// Exact rules classification, even when production depends on the board.
    pub mana_ability: bool,
    /// A free tap mana production this particular grant supports.
    pub mana: Option<GrantedMana>,
    /// The object that granted it, when this seat may see that object.
    pub source: Option<ObjectId>,
    /// The card and face the grant's sentence is printed on.
    ///
    /// Its own field and not the grantor's [`PublicObject::rules`], because
    /// the two differ for a copy: a Machine God's Effigy copying an
    /// artifact has the copied card's abilities, and still prints the
    /// clause that grants it `{T}: Add {U}`.
    pub rules: Option<RulesFace>,
    /// Which sentence of [`Self::rules`] granted it, for a client drawing it
    /// in the player's own language.
    ///
    /// `None` when the grantor is hidden, when no ability of its card wrote
    /// this grant (found by value; there is no nearest match), and when the
    /// card prints no line for the ability that did. A client then draws
    /// its own label, as it did before this field existed.
    pub text: Option<StackText>,
    /// Whether the ability's cost includes `{T}`.
    ///
    /// A planner keeps this permanent out of the mana that pays for it: mana
    /// abilities come before costs are paid (CR 601.2g), and a permanent
    /// tapped for mana has no tap left to pay with. A printed cost is on the
    /// card; this one is on no card, so the host says.
    #[serde(default, skip_serializing_if = "baylee_core::wire::left_out")]
    pub taps: bool,
}

/// Mana a granted ability makes, as much of it as a planner can use.
///
/// Deliberately not an ability: the client already knows the handle
/// (`choice::GRANTED_ABILITY`) and the engine already decided whether it may
/// be activated. What it cannot know is what comes out.
#[derive(Clone, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct GrantedMana {
    /// Stable runtime identity of this granted ability.
    ///
    /// Carried because it is not always the first: a permanent may be granted
    /// several, and the one that makes mana is not necessarily the one at the
    /// front. Without it a client would tap the slot next to the one it was
    /// told about. The identity excludes the engine's synthetic-index tag,
    /// because this crate does not depend on the rules kernel and the
    /// encoding is the kernel's (`choice::granted_ability`).
    pub slot: u32,
    /// The colours it may make. More than one means the ability asks.
    pub colors: Vec<baylee_core::mana::ManaColor>,
    /// How much, of whichever colour is chosen.
    pub amount: u8,
}

/// Which colours a printed mana ability makes, once a board has been read.
///
/// The counterpart of [`GrantedMana`] for an ability that *is* printed —
/// see [`PublicObject::board_mana`] for which cards these are and why the
/// answer cannot be worked out from the card.
#[derive(Clone, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct BoardMana {
    /// Which of the permanent's printed abilities this is, counting from 0 on
    /// the face it is showing.
    ///
    /// The same numbering `AbilityRef` uses and the same one a client indexes
    /// the registry with, so it addresses the ability directly instead of
    /// being matched by shape. Carried for the reason [`GrantedMana::slot`]
    /// is: a permanent whose mana ability is not its first — Commander's
    /// Sphere prints a sacrifice ability beside it — would otherwise have the
    /// colours read onto the wrong row.
    pub index: u32,
    /// The colours it may make. More than one means the ability asks, except
    /// for a fixed mixture whose repeated entries are all produced together, and
    /// for an ability that adds one of each colour it reads (Bloom Tender).
    ///
    /// Never empty: an ability that makes nothing right now is reported as no
    /// [`PublicObject::board_mana`] at all.
    pub colors: Vec<baylee_core::mana::ManaColor>,
    /// The exact card this mana may be spent to cast, when its restriction
    /// names one object rather than a filter. Object identity, not card name.
    #[serde(default, skip_serializing_if = "baylee_core::wire::left_out")]
    pub restricted_to: Option<ObjectId>,
}

impl PublicObject {
    /// The granted definition with this stable runtime identity.
    #[must_use]
    pub fn grant(&self, slot: u32) -> Option<&GrantSource> {
        self.grants.iter().find(|grant| grant.slot == slot)
    }

    /// Every public free-tap mana grant, including older views' first summary.
    pub fn granted_mana_options(&self) -> impl Iterator<Item = &GrantedMana> {
        self.grants
            .iter()
            .filter_map(|grant| grant.mana.as_ref())
            .chain(self.granted_mana.iter().filter(|mana| {
                !self.grants.iter().any(|grant| {
                    grant
                        .mana
                        .as_ref()
                        .is_some_and(|other| other.slot == mana.slot)
                })
            }))
    }

    /// Mana production for this particular stable grant identity.
    #[must_use]
    pub fn granted_mana_for(&self, slot: u32) -> Option<&GrantedMana> {
        self.granted_mana_options().find(|mana| mana.slot == slot)
    }

    /// Effective toughness minus marked damage; `None` for non-creatures.
    ///
    /// Clients show this as the "remaining" number so a player can see lethal
    /// without doing arithmetic under time pressure.
    #[must_use]
    pub fn remaining_toughness(&self) -> Option<i16> {
        self.toughness.map(|t| t - self.damage as i16)
    }

    /// Whether marked damage is lethal (CR 704.5g), ignoring indestructible —
    /// a client uses it to tint the damage badge, not to decide the rules.
    #[must_use]
    pub fn is_lethally_damaged(&self) -> bool {
        self.remaining_toughness().is_some_and(|r| r <= 0)
    }

    /// How many counters of a given kind sit on the object.
    #[must_use]
    pub fn counter_count(&self, kind: CounterKind) -> u16 {
        self.counters
            .iter()
            .find(|c| c.kind == kind)
            .map_or(0, |c| c.count)
    }

    /// Which player this permanent is attached to on the battlefield (Curses
    /// and `Enchant player` Auras, CR 303.4b).
    #[must_use]
    pub fn attached_player(&self) -> Option<PlayerId> {
        if self.stack_item.is_some() {
            return None;
        }
        self.targets.iter().find_map(|target| match *target {
            TargetRef::Player(player) => Some(player),
            TargetRef::Object(_) => None,
        })
    }

    /// Which creature on the battlefield this permanent is paired with via
    /// soulbond (CR 702.95b).
    #[must_use]
    pub fn paired_with(&self) -> Option<ObjectId> {
        if self.stack_item.is_some() {
            return None;
        }
        self.targets.iter().find_map(|target| match *target {
            TargetRef::Object(reference) => Some(reference.object),
            TargetRef::Player(_) => None,
        })
    }

    /// A stable grouping key for identical objects.
    ///
    /// Token-heavy boards are unreadable one card at a time; a client collapses
    /// objects that share this key into a single stack with a count. Two
    /// objects group only when every property a decision reads matches —
    /// drawn or not, since the merged card shows one member's — so collapsing
    /// can never hide a difference that matters to a decision. Left out:
    /// `id`; `targets`, `stack_item` and `flashback`, which a permanent never
    /// has; and
    /// `rules` and `mana_value`, which `card`, `name` and `status` already
    /// decide on the battlefield. `attached_to` is in only as a yes or no.
    #[must_use]
    pub fn summary_key(&self) -> ObjectSummaryKey {
        let mut counters: Vec<CounterEntry> = self.counters.clone();
        counters.sort_by_key(|c| (format!("{:?}", c.kind), c.count));
        ObjectSummaryKey {
            card: self.card.map(|c| (c.index, c.face)),
            prepared_spell: self.prepared_spell,
            token: self.token,
            name: self.name.clone(),
            controller: self.controller,
            owner: self.owner,
            battle_protector: self.battle_protector,
            commander: self.commander,
            status: self.status,
            types: self.types,
            supertypes: self.supertypes,
            subtypes: self.subtypes,
            chosen_subtype: self.chosen_subtype,
            second_chosen_subtype: self.second_chosen_subtype,
            chosen_card_type: self.chosen_card_type,
            chosen_number: self.chosen_number,
            chosen_name: self.chosen_name,
            chosen_opponent: self.chosen_opponent,
            chosen_color: self.chosen_color,
            linked_exile: self.linked_exile.clone(),
            unlocked_doors: self.unlocked_doors,
            suspended: self.suspended,
            plotted: self.plotted,
            warped: self.warped,
            suspected: self.suspected,
            marks: self.marks,
            class_level: self.class_level,
            colors: self.colors,
            keywords: self.keywords,
            power: self.power,
            toughness: self.toughness,
            base_power: self.base_power,
            base_toughness: self.base_toughness,
            damage: self.damage,
            loyalty: self.loyalty,
            counters,
            attached: self.attached_to.is_some()
                || self.attached_player().is_some()
                || self.paired_with().is_some(),
            summoning_sick: self.summoning_sick,
            does_not_untap: self.does_not_untap,
            granted_mana: self.granted_mana.clone(),
            board_mana: self.board_mana.clone(),
            grants: self.grants.clone(),
            ability_sources: self.ability_sources.clone(),
            ability_mana_spending: self.ability_mana_spending,
        }
    }
}

/// Grouping key produced by [`PublicObject::summary_key`].
#[derive(Clone, PartialEq, Eq, Debug)]
#[allow(clippy::struct_excessive_bools)] // independent public facts, not states of one machine
pub struct ObjectSummaryKey {
    card: Option<(CardIndex, u8)>,
    prepared_spell: Option<RulesFace>,
    /// A token has no `card`, so without this a Soldier with lifelink and
    /// the plain Soldier another set prints group by name alone — and every
    /// token merges, however roomy its row.
    token: Option<u16>,
    name: crate::SharedName,
    controller: PlayerId,
    /// Not drawn, but read: "a permanent you own" is a target filter, and a
    /// stolen token answers it differently from its twin.
    owner: PlayerId,
    battle_protector: Option<PlayerId>,
    /// A commander is drawn with a marker on it, so it must not group with an
    /// ordinary copy of the same card — the token a clone effect makes is
    /// identical in every other field.
    commander: bool,
    status: ObjectStatus,
    /// The projection, all of it: an effect that makes one of two twins a
    /// Zombie, blue or a flier makes them two different cards to decide
    /// about, and the merged card shows only one of them.
    types: TypeSet,
    supertypes: SupertypeSet,
    subtypes: SubtypeSet,
    chosen_subtype: Option<baylee_core::ids::SubtypeId>,
    second_chosen_subtype: Option<baylee_core::ids::SubtypeId>,
    chosen_card_type: Option<TypeSet>,
    chosen_number: Option<u8>,
    /// Two Needles naming different cards are two different cards to look
    /// at, and a pile shows one label.
    chosen_name: Option<NamedFace>,
    chosen_opponent: Option<PlayerId>,
    chosen_color: Option<baylee_core::mana::ManaColor>,
    linked_exile: Vec<ObjectId>,
    /// Two Rooms with different doors open are different cards to act on:
    /// one has a door left to unlock.
    unlocked_doors: Option<[bool; 2]>,
    suspended: bool,
    plotted: bool,
    warped: bool,
    suspected: bool,
    /// Harnessing the harnessed one of two does nothing.
    marks: PermanentMarks,
    class_level: Option<u8>,
    colors: ColorSet,
    keywords: u128,
    power: Option<i16>,
    toughness: Option<i16>,
    /// In the key because it is drawn. A printed 3/3 and a 2/2 under an
    /// anthem are both projected 3/3 and their corners say different things,
    /// so grouping them would put one card's appendage on the other's pile.
    /// The same argument loyalty was added on.
    base_power: Option<i16>,
    base_toughness: Option<i16>,
    damage: u16,
    loyalty: Option<u16>,
    counters: Vec<CounterEntry>,
    attached: bool,
    summoning_sick: bool,
    /// A Paralyzed token is not its twin: one of them misses the next turn.
    does_not_untap: bool,
    /// What the permanent taps for when its card does not say: a land a
    /// spell made tap for any colour is not the Forest beside it.
    granted_mana: Option<GrantedMana>,
    board_mana: Option<BoardMana>,
    grants: Vec<GrantSource>,
    ability_sources: Vec<AbilitySource>,
    ability_mana_spending: baylee_core::mana::ManaSpending,
}

impl core::hash::Hash for ObjectSummaryKey {
    fn hash<H: core::hash::Hasher>(&self, state: &mut H) {
        self.card.hash(state);
        self.prepared_spell.hash(state);
        self.token.hash(state);
        self.name.hash(state);
        self.controller.hash(state);
        self.battle_protector.hash(state);
        self.commander.hash(state);
        self.status.hash(state);
        self.types.hash(state);
        self.chosen_subtype.hash(state);
        self.second_chosen_subtype.hash(state);
        self.chosen_card_type.hash(state);
        self.chosen_number.hash(state);
        self.chosen_name.hash(state);
        self.chosen_opponent.hash(state);
        self.chosen_color.hash(state);
        self.linked_exile.hash(state);
        self.unlocked_doors.hash(state);
        self.suspended.hash(state);
        self.plotted.hash(state);
        self.warped.hash(state);
        self.suspected.hash(state);
        self.marks.hash(state);
        self.class_level.hash(state);
        self.power.hash(state);
        self.toughness.hash(state);
        self.damage.hash(state);
        self.loyalty.hash(state);
        for c in &self.counters {
            c.kind.hash(state);
            c.count.hash(state);
        }
        self.attached.hash(state);
        self.summoning_sick.hash(state);
        self.does_not_untap.hash(state);
        self.granted_mana.hash(state);
        self.board_mana.hash(state);
        self.grants.hash(state);
        self.ability_sources.hash(state);
        self.ability_mana_spending.hash(state);
    }
}

/// A card in the viewing seat's own hand, or in a teammate's it is shown
/// ([`SharedHand`]).
///
/// Separate from [`PublicObject`] because a card in hand has no board state and
/// carrying the permanent-only fields would invite a client to render them.
///
/// [`SharedHand`]: crate::SharedHand
#[derive(Clone, PartialEq, Eq, Debug, Serialize, Deserialize)]
pub struct HandObject {
    /// Engine object handle.
    pub id: ObjectId,
    /// Card identity — always known: it is the seat's own hand, or one its
    /// owner is showing this seat.
    pub card: CardIdentity,
    /// Printed name of the active face.
    pub name: String,
    /// Converted mana cost, for sorting the hand.
    pub mana_value: u32,
    /// Colors, for the hand's color grouping.
    pub colors: ColorSet,
    /// Types, so a client can badge lands and instants.
    pub types: TypeSet,
    /// Whether this is one of the seat's commanders (CR 903.3).
    ///
    /// A commander reaches a hand by declining CR 903.9b's replacement, and
    /// there it is an ordinary card that happens to recast for its printed
    /// cost — CR 903.8 taxes only the command zone. Worth marking for
    /// exactly that reason: it is the one card in the hand whose price goes
    /// up if it is played and then dies.
    pub commander: bool,
}
