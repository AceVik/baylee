use crate::combat::CombatView;
use crate::log::PolicyAct;
use crate::objects::{
    DamageSourceView, HandObject, OrderedTrigger, PublicObject, StackItem, StackText,
};
use crate::seats::SeatView;
use crate::seen::{Seen, SeenIn, from_described, from_hand, from_public};
use crate::shown_hands::SharedHand;
use crate::turn::{DayNight, Phase, Step};
use baylee_core::ids::{CardIndex, ObjectId, PlayerId, PrintRef, SeatSet, TargetRef};
use baylee_core::mana::ManaPayment;
use serde::{Deserialize, Serialize};

/// One effective substitution in a printed five-word vocabulary.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Serialize, Deserialize)]
pub struct WordChange {
    /// True for basic land types; false for color words.
    pub basic_land_type: bool,
    /// Original WUBRG word index.
    pub from: u8,
    /// Current WUBRG word index.
    pub to: u8,
}

/// One seat's running decision clock, as [`PlayerView::clocks`] tells it.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Serialize, Deserialize)]
pub struct SeatClock {
    /// The seat being asked.
    pub seat: PlayerId,
    /// How long it has left to answer, in milliseconds from the moment the
    /// view was built: relative, for [`PlayerView::decision_remaining_ms`]'s
    /// reason.
    pub remaining_ms: u32,
}

/// A player whose connection is lost, as [`PlayerView::lost`] tells it
/// (`docs/protocol/seat-socket.md` §"Leaving, and losing the
/// connection").
#[derive(Clone, Copy, PartialEq, Eq, Debug, Serialize, Deserialize)]
pub struct LostSeat {
    /// The seat whose socket is gone.
    pub seat: PlayerId,
    /// How long the table still waits before the house plays the chair, in
    /// milliseconds from the moment the view was built: relative, for
    /// [`PlayerView::decision_remaining_ms`]'s reason (a client's clock is
    /// never a rules question). `None` while nobody else is at the table and
    /// the game is paused until the player is back.
    pub remaining_ms: Option<u32>,
}

/// One player's vote in the vote in progress, as [`PlayerView::ballots`]
/// tells it (CR 701.38a).
#[derive(Clone, Copy, PartialEq, Eq, Debug, Serialize, Deserialize)]
pub struct Ballot {
    /// The voter.
    pub voter: PlayerId,
    /// What they voted for: an object this view shows.
    pub choice: ObjectId,
}

/// What a player chose objects for during an APNAP held-choice sequence
/// (CR 101.4b, CR 101.4d) before all players' choices are carried out together.
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug, Serialize, Deserialize)]
pub enum ChosenAction {
    /// Chosen to be sacrificed once all players have chosen.
    Sacrifice,
    /// Chosen to be discarded once all players have chosen (CR 101.4d).
    Discard,
    /// Chosen to be destroyed once all players have chosen.
    Destroy,
    /// Chosen to be returned to its owner's hand once all players have chosen.
    ReturnToHand,
    /// Chosen to change controllers after everyone has chosen.
    ChangeControl,
}

/// One player's choice held during a sequential APNAP selection before every
/// player's choice is carried out simultaneously ([`PlayerView::held_choices`],
/// CR 101.4b, CR 101.4d).
#[derive(Clone, Copy, PartialEq, Eq, Debug, Serialize, Deserialize)]
pub struct HeldChoice {
    /// Who made this choice.
    pub player: PlayerId,
    /// The publicly chosen permanent on the battlefield, or `None` when the
    /// choice was made from a hidden zone such as a hand (CR 101.4d).
    #[serde(default, skip_serializing_if = "baylee_core::wire::left_out")]
    pub object: Option<ObjectId>,
    /// What will happen to the chosen card or permanent once all players have
    /// chosen.
    pub action: ChosenAction,
}

// ---------------------------------------------------------------------- view

/// The complete, hidden-information-filtered state of a game as one seat sees
/// it.
///
/// A host tells a seat this whenever the state changes: whole once, then as
/// what changed ([`crate::ViewFrame`]). Everything above the stream holds a
/// whole view, so a reader never sees a patch.
#[derive(Clone, PartialEq, Eq, Debug, Serialize, Deserialize)]
pub struct PlayerView {
    /// What everyone sees at a specialized table.
    #[serde(
        default,
        skip_serializing_if = "Option::is_none",
        serialize_with = "crate::table::write",
        deserialize_with = "crate::table::read"
    )]
    pub table: Option<crate::TableFacts>,
    /// Only this seat's card. Hand sharing and player control never grant it.
    #[serde(
        default,
        skip_serializing_if = "Option::is_none",
        serialize_with = "crate::table::write",
        deserialize_with = "crate::table::read"
    )]
    pub my_role: Option<baylee_core::preset::Role>,
    /// The player whose choices and resources the actor in `awaiting` controls.
    /// This may differ from the viewing seat under CR 724.
    #[serde(default)]
    pub decision_player: Option<PlayerId>,
    /// Hands inspected through current control of another player (CR 724.4).
    /// Separate from voluntary team sharing; rebuilt for every decision.
    #[serde(default)]
    pub controlled_hands: Vec<SharedHand>,
    /// Entitled descriptions for this seat's offered damage-source
    /// incarnations. Historical entries never describe a later incarnation.
    #[serde(default)]
    pub damage_sources: Vec<DamageSourceView>,
    /// Exact current or historical objects referred to as stack/retarget targets.
    /// These rows describe targets, not eligibility for a damage-source choice.
    #[serde(default)]
    pub target_objects: Vec<DamageSourceView>,
    /// Source and printed effect of this seat's current target decision.
    #[serde(default)]
    pub targeting: Option<TargetingContext>,
    /// The card this seat is casting and may take back right now with
    /// `PlayerAction::CancelCast`: set in every question of a cast it began
    /// from priority (its mode, X, targets, extra costs) and in that cast's
    /// payment window ([`Self::owed`]). Only in the casting seat's own view;
    /// `None` in every other, and while a mana ability asks its colour.
    #[serde(default, skip_serializing_if = "baylee_core::wire::left_out")]
    pub casting: Option<ObjectId>,
    /// The spell this seat is currently announcing, including while a nested
    /// mana ability asks a color. Owner-only opt-in payment context; this does
    /// not grant permission to cancel. Archived/default views leave it absent.
    #[serde(default, skip_serializing_if = "baylee_core::wire::left_out")]
    pub announced_cast: Option<ObjectId>,
    /// Settled X of the authorized in-progress announcement, supplied only by
    /// the experimental announcement-context projection. Absent before the X
    /// choice; `Some(0)` distinguishes a settled zero. No encoder consumes it.
    #[serde(default, skip_serializing_if = "baylee_core::wire::left_out")]
    pub announced_x: Option<u32>,
    /// Monotonic sequence number, and what a patch names its base by.
    pub seq: u64,
    /// The seat this view was built for.
    pub seat: PlayerId,
    /// Turn number.
    pub turn: u32,
    /// Current phase.
    pub phase: Phase,
    /// Current step.
    pub step: Step,
    /// The active player (whose turn it is).
    pub active: PlayerId,
    /// The other active player during a shared team turn.
    #[serde(
        default,
        skip_serializing_if = "crate::seats::omit_legacy",
        deserialize_with = "crate::seats::read_legacy"
    )]
    pub active_partner: Option<PlayerId>,
    /// The seat the table is waiting for: whoever the pending question is
    /// addressed to, whatever kind of question it is.
    ///
    /// **Not "who holds priority"**, which is what this field was until
    /// `VIEW_VERSION` 23 and which is a narrower question than any of its
    /// readers were asking. Priority (CR 117) exists only while the engine is
    /// offering it, so a seat picking blockers, discarding to hand size or
    /// naming a card held priority in nobody's view — and a caret, a seat bar
    /// and a stack panel all went dark on every question that was not a
    /// priority pass, each of them written to mean "waiting on them".
    ///
    /// A client cannot work it out for itself: a session sends the pending
    /// question only to the seat it is addressed to, so a seat that is not
    /// being asked never sees one at all.
    ///
    /// **Per seat during the opening mulligans.** Before turn 1 every seat is
    /// asked its own question at once (house rule 4, #257), so there is no
    /// one seat the table waits on. While [`Self::deciding`] is not empty this
    /// is `Some(self.seat)` while this seat still has a question open, and
    /// `None` once it has kept. Who else is still deciding is `deciding`.
    /// From turn 1 on it is the same seat in every view again.
    pub awaiting: Option<PlayerId>,
    /// The seats still deciding their opening mulligan: every seat that has
    /// neither kept nor left. Empty from turn 1 on, so it also says whether
    /// the mulligans are still open.
    ///
    /// **Public, and only seat numbers.** At a real table everybody sees who
    /// is still shuffling. What a seat is being asked, and the cards it is
    /// looking at, stay with that seat: another seat's progress reaches this
    /// view only as this set and its [`SeatView::hand_count`].
    pub deciding: SeatSet,
    /// How long [`PlayerView::awaiting`] has left to answer, in milliseconds
    /// from the moment this view was built.
    ///
    /// **Relative, not a deadline.** An absolute instant would make the
    /// client's own clock a rules question — a seat whose machine runs a
    /// minute fast would draw a minute it does not have, or lose one it does.
    /// A client counts down from this number and takes the next view as the
    /// correction.
    ///
    /// **Public.** Every seat is told the awaited seat's remainder, not only
    /// the seat on the clock. A table where one player is running out of time
    /// and nobody else can see it is a table where the pause reads as
    /// rudeness rather than as a clock. During the opening mulligans every
    /// deciding seat is on its own clock, and each is told its own remainder
    /// and nobody else's, because `awaiting` names this seat or nobody then.
    ///
    /// `None` means *no decision clock is running* for `awaiting`, which is
    /// five situations wearing one answer: nobody is being asked, this seat
    /// has kept while others still decide their mulligans, the table set
    /// `decision_timeout_secs` to zero (`untimed`, where there is no number
    /// because there is no limit), the awaited seat is an AI chair, or the
    /// awaited seat is on the **stand-in** clock instead — its socket is
    /// gone, so it is not deciding at all and a countdown against it would
    /// name the wrong thing happening. Zero would be a seat with no time
    /// left, which is why this is an `Option` and not a sentinel.
    ///
    /// It is also the one field here made of *elapsed wall time*, and so the
    /// one that must never reach a rules decision: a host builds it into the
    /// views it sends to sockets and leaves it `None` in the views it hands
    /// its own agents, because an agent that read it would answer the same
    /// position differently on a slow machine.
    pub decision_remaining_ms: Option<u32>,
    /// Every seat on a decision clock now, with how long it has left, in
    /// seat order (owner, 08.10.2026): what each player's plate draws beside
    /// it, at every seat at the table.
    ///
    /// [`Self::decision_remaining_ms`] names one seat, the one this view waits
    /// on, and during the opening mulligans that is this seat or nobody. This
    /// names them all: while several seats decide their opening hands at once
    /// each of them is here, so a seat that has kept sees who is still
    /// thinking and for how long. **Public**, for the same reason the other
    /// field is: who is deciding is already on the table ([`Self::deciding`],
    /// [`Self::awaiting`]), and the time a seat has left says nothing about
    /// what it is looking at.
    ///
    /// The same numbers by the same rules, read from the same place
    /// (`Session::decision_remaining_ms`): relative milliseconds from the
    /// moment this view was built, and no entry where no decision clock runs
    /// — an untimed table, an AI chair, a seat on the stand-in clock, a table
    /// whose curtain is not up. Empty in every view handed to an agent, for
    /// the reason [`Self::decision_remaining_ms`] gives.
    ///
    /// Additive: absent on the wire while empty, and read as empty when absent.
    #[serde(default, skip_serializing_if = "baylee_core::wire::left_out")]
    pub clocks: Vec<SeatClock>,
    /// Every player whose connection is lost and whose chair the house has
    /// not taken yet, in seat order, with how long the table still waits.
    /// A seat leaves the list when it is back, or when the house sits down
    /// (then the roster says `away`). Empty in every view handed to an agent.
    ///
    /// Additive: absent on the wire while empty, and read as empty when absent.
    #[serde(default, skip_serializing_if = "baylee_core::wire::left_out")]
    pub lost: Vec<LostSeat>,
    /// Whether *this* seat has a standing order that is withholding its own
    /// priority — "let the stack resolve", "not this turn", and so on.
    ///
    /// A bool rather than the engine's `PriorityHold`, for two reasons. This
    /// crate must not depend on the rules kernel, and the client has only two
    /// questions: whether to light the indicator, and whether the toggle key
    /// sets a hold or cancels one. Which flavour of hold is running changes
    /// neither answer.
    ///
    /// One seat's own, never another's: a hold is a statement about what its
    /// owner intends to respond to, and telling the table would hand out
    /// exactly the read a player is entitled to keep.
    pub priority_held: bool,
    /// What this seat's own standing policies for single abilities answered
    /// for it since it last answered anything by hand, oldest first (#234):
    /// a pass over an ability it lets resolve, or its standing yes or no. A
    /// host keeps the latest few.
    ///
    /// An explicit per-ability choice may act for a seat, but never
    /// silently, and this is how the seat is told. One seat's own, never
    /// another's, for [`Self::priority_held`]'s reason.
    pub policy_acts: Vec<PolicyAct>,
    /// What the awaited seat still owes, while the engine is holding a
    /// CR 605.3a payment window open for it.
    ///
    /// Read it with [`Self::awaiting`], which names who owes it: the payer is
    /// the seat holding priority inside its own window, so the pair is one
    /// sentence and this field does not repeat the seat. `None` is the
    /// ordinary case and says the table is not waiting on a payment.
    ///
    /// **It is here because the window is deliberately shaped like nothing.**
    /// A payment window is an ordinary `Pending::Priority` offering mana
    /// abilities and nothing else, which is what lets a client draw it and an
    /// agent answer it with no new question shape — and is exactly why
    /// neither could tell it apart from a quiet priority pass with no plays.
    /// The house agent said yes to ward's tax, was handed the window, found
    /// nothing castable and passed, and its own spell was countered.
    ///
    /// **Not derivable, and it must not be derived.** Reading "I owe
    /// something" off an offer of mana abilities with nothing castable would
    /// tap lands in every other quiet window too. The information was
    /// missing, not merely hard to reach.
    ///
    /// `Fixed` names the entire determined mana cost, not the remainder;
    /// the pool is present in this view. `AnyAmount` permits mana abilities
    /// before a voluntary number choice. Its prevention amount explains
    /// the benefit and never imposes an upper bound or mandatory payment.
    /// `Variable` permits mana abilities before a bounded generic payment.
    /// Nonmana payments use their own pending object choices.
    pub owed: Option<ManaPayment>,
    /// The monarch, if the game has one.
    pub monarch: Option<PlayerId>,
    /// The player who has the initiative, if any (CR 725).
    #[serde(default, skip_serializing_if = "baylee_core::wire::left_out")]
    pub initiative: Option<PlayerId>,
    /// The day/night designation, if the game has one (CR 732).
    ///
    /// `None` for every game with no daybound card in it, which is most of
    /// them — and a client draws nothing at all in that case rather than
    /// reserving a slot for a designation that will never arrive.
    pub day_night: Option<DayNight>,
    /// Per-seat public lines, in seat order.
    pub seats: Vec<SeatView>,
    /// The viewing seat's hand.
    pub hand: Vec<HandObject>,
    /// Other hands revealed by game rules or voluntarily shown by teammates,
    /// in seat order, with each owner present at most once.
    ///
    /// Public reveals are also visible to agents and spectators. Voluntary
    /// sharing requires a living teammate and [`SeatSetting::ShareHand`], and
    /// is excluded from agent views. A hand disappears when neither source
    /// of visibility applies; hidden hands expose only their count.
    ///
    /// [`SeatSetting::ShareHand`]: crate::SeatSetting::ShareHand
    pub shared_hands: Vec<SharedHand>,
    /// The teammates this seat is showing its own hand to.
    pub hand_shared_with: SeatSet,
    /// The teammates asking to see this seat's hand, not yet answered.
    pub hand_requests: SeatSet,
    /// The teammates this seat has asked to see the hand of, not yet
    /// answered.
    pub hand_requested: SeatSet,
    /// The shared battlefield. Objects carry their controller, so a client
    /// partitions this per seat rather than the host sending it eight times.
    pub battlefield: Vec<PublicObject>,
    /// The stack, index 0 = bottom.
    pub stack: Vec<PublicObject>,
    /// Graveyards, indexed by seat.
    pub graveyards: Vec<Vec<PublicObject>>,
    /// Public exile, indexed by seat.
    pub exile: Vec<Vec<PublicObject>>,
    /// Command zones, indexed by seat.
    pub command: Vec<Vec<PublicObject>>,
    /// Combat, when combat is declared.
    pub combat: CombatView,
    /// The ballots of the vote in progress, in the order they were cast,
    /// and empty outside a vote (CR 701.38a: each player in turn order).
    ///
    /// **Public**, the same in every seat's view and a spectator's: each
    /// vote is announced as it is cast (CR 608.2d), so a player votes knowing
    /// every ballot before theirs. The game log tells the same line by line
    /// ([`LogEvent::Voted`](crate::LogEvent::Voted)); this is the tally a
    /// client can draw beside the question without reading the log.
    ///
    /// Additive: absent on the wire while empty, and read as empty when absent.
    #[serde(default, skip_serializing_if = "baylee_core::wire::left_out")]
    pub ballots: Vec<Ballot>,
    /// Choices already made by earlier players during a sequential APNAP
    /// selection whose outcome happens simultaneously once every player has
    /// chosen (CR 101.4b, CR 101.4d). Empty outside such a selection.
    ///
    /// Additive: absent on the wire while empty, and read as empty when absent.
    #[serde(default, skip_serializing_if = "baylee_core::wire::left_out")]
    pub held_choices: Vec<HeldChoice>,
    /// Cards this seat is being *shown*, which live in no zone it can see.
    ///
    /// A library search, a scry, an opponent's revealed hand: the engine asks
    /// the seat about object ids that are in nobody's graveyard and on no
    /// battlefield, and a client that cannot resolve them cannot draw the
    /// choice, let alone answer it. This is the field they arrive in.
    ///
    /// The entitlement is not a second judgement, which is what keeps it
    /// inside the rule this crate is built on: **an object the engine asks
    /// you about is an object you are allowed to see.** The host fills this
    /// from the pending choice itself, only for the seat being asked, and
    /// only while it is being asked — so there is no state here that could
    /// outlive the question and no list a seat could be given by accident.
    ///
    /// Priority is a question like the others: while a permission lets the
    /// seat play cards it owns from outside the game (The Holodeck, CR 400.11),
    /// the ones it is offered are here, and they are for their owner alone,
    /// not for a player who controls them (CR 724.4). While they cast one of
    /// them it is the card shown, since it is on no stack before it is paid for
    /// ([`Self::casting`]).
    ///
    /// Empty in every view where nothing is being shown, which is nearly all
    /// of them.
    pub looking_at: Vec<PublicObject>,
    /// The triggered abilities this seat is being asked to order (CR 603.3b),
    /// in the order the question offers them: top of the stack first.
    ///
    /// What `Pending::Arrange`'s handles stand for, when its prompt is
    /// `TriggerOrder`. Like [`Self::looking_at`] it is rebuilt from the
    /// outstanding question for the seat it asks, and goes with it; a socket
    /// seat has it and an agent answering from its plain view does not.
    ///
    /// Additive: absent on the wire while empty, and read as empty when
    /// absent.
    #[serde(default, skip_serializing_if = "baylee_core::wire::left_out")]
    pub trigger_order: Vec<OrderedTrigger>,
    /// At most one top card per library, included only where this viewer is
    /// entitled to see it. A private look granted to this seat exposes no card
    /// to opponents or spectators, and never exposes the card beneath it.
    #[serde(default)]
    pub library_tops: Vec<PublicObject>,
    /// The permanent holding this seat to sorcery speed, if one is
    /// (Teferi, Time Raveler's static — CR 613.1, a layer-2-and-beyond
    /// continuous effect the engine reads off its own effect table).
    ///
    /// The one thing a client cannot work out and had been guessing at. Its
    /// timing rule is written to be conservative in the direction that costs
    /// the player nothing — offer a spell the engine then refuses, rather
    /// than hide one it would have allowed — and for this effect it was
    /// conservative the expensive way round: an instant was offered
    /// unconditionally, the click armed a mana run, the lands tapped, and the
    /// spell was refused with the mana gone.
    ///
    /// An object and not a flag, because the seat is owed the *reason*: the
    /// card to flash when the offer is withheld is this one. `None` is the
    /// ordinary case and means nothing is holding this seat back.
    pub sorcery_lock: Option<ObjectId>,
    /// Whether this seat's sorceries can be cast as though they had flash.
    /// Added to support Teferi, Time Raveler's +1 ability correctly.
    #[serde(default)]
    pub sorceries_have_flash: bool,
    /// The card types of spells this seat may cast as though they had flash
    /// by an effect it controls (`Modifier::SpellsHaveFlash`): every type
    /// under Alchemist's Refuge or Leyline of Anticipation, creatures under
    /// Vivien, Champion of the Wilds. Empty in the ordinary case, and then
    /// not written. Teferi's +1 stays [`Self::sorceries_have_flash`].
    #[serde(default, skip_serializing_if = "baylee_core::wire::left_out")]
    pub flash_types: baylee_core::types::TypeSet,
    /// Every player whose decisions another player makes now (Mindslaver,
    /// CR 724), as the table sees it: public, so every seat and spectator
    /// is told for the whole controlled turn. Empty in the ordinary case,
    /// and then not written.
    #[serde(default, skip_serializing_if = "baylee_core::wire::left_out")]
    pub controls: Vec<PlayerControl>,
    /// The abilities on [`Self::stack`] whose text has someone other than
    /// their controller choose the targets: Confusion in the Ranks, The
    /// Abyss, Preacher. A stack object says who controls it, and a reader
    /// would take that for who aimed it; one of these aimed at its own
    /// controller is that player's to answer as an opposing spell is. Empty
    /// in the ordinary case, and then not written.
    #[serde(default, skip_serializing_if = "baylee_core::wire::left_out")]
    pub foreign_targets: Vec<ObjectId>,
    /// How each spell or ability on [`Self::stack`] that divides its damage
    /// among its targets divides it, as announced when it was cast or put
    /// on the stack (CR 601.2d, 603.3d). Public: the division is announced
    /// to the table, so every seat and spectator is told it. Beside the
    /// stack and not on its objects, so an object's shape is what it was.
    /// Empty in the ordinary case, and then not written.
    #[serde(default, skip_serializing_if = "baylee_core::wire::left_out")]
    pub divided: Vec<Division>,
}

/// How one object on the stack divides its damage among its targets
/// ([`PlayerView::divided`], CR 601.2d).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Division {
    /// The spell or ability on the stack.
    pub object: ObjectId,
    /// Each target, by the handle [`PublicObject::targets`] names it, with
    /// its share, in the order announced.
    pub shares: Vec<(TargetRef, u32)>,
}

/// One player whose decisions another makes (CR 724.5).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct PlayerControl {
    /// The controlled player.
    pub player: PlayerId,
    /// Who decides for them.
    pub controller: PlayerId,
    /// The card whose effect gave the control, where one did (Mindslaver).
    #[serde(default, skip_serializing_if = "baylee_core::wire::left_out")]
    pub source: Option<CardIndex>,
}

/// Authoritative context, sent only to the seat choosing targets.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct TargetingContext {
    /// Visible source snapshot; its identity follows ordinary visibility rules.
    pub source: PublicObject,
    /// Exact printed sentence, where known.
    pub text: Option<StackText>,
    /// Read the full spell face when it has no selected mode.
    pub whole_spell: bool,
    /// Whether this asks about the second target clause.
    pub second: bool,
    /// Maximum currently waiting consecutive identical triggers.
    pub batch_count: u32,
    /// Which side of the table the effect asking wants what it names on, as
    /// the card's rules read; absent where they do not say. Sent only to the
    /// chooser, about their own question.
    #[serde(default, skip_serializing_if = "baylee_core::wire::left_out")]
    pub side: Option<baylee_core::types::TargetSide>,
}

impl PlayerView {
    /// Whether both heads take this turn together.
    #[must_use]
    pub const fn two_headed_giant(&self) -> bool {
        self.active_partner.is_some()
    }

    /// Members of a team are active together under CR 805.
    #[must_use]
    pub fn is_active(&self, player: PlayerId) -> bool {
        self.archenemy().map_or_else(
            || self.active == player || self.active_partner == Some(player),
            |t| t.active_members.contains(player),
        )
    }

    /// Public shared-turn facts. The Giant partner field is independent.
    #[must_use]
    pub fn archenemy(&self) -> Option<crate::ArchenemyTable> {
        self.table.as_ref().and_then(|t| t.archenemy)
    }

    /// Two-Headed Giant and Archenemy have an active and a defending team.
    /// Ordinary teams have separate turns and defend separately.
    #[must_use]
    pub fn shares_turn(&self, a: PlayerId, b: PlayerId) -> bool {
        a == b
            || self
                .archenemy()
                .is_some_and(|t| (a == t.boss) == (b == t.boss))
            || (self.two_headed_giant() && self.is_active(a) == self.is_active(b))
    }

    /// Whether an unblocked hit at this defender threatens the player's
    /// life total. Planeswalkers and battles take damage independently.
    #[must_use]
    pub fn defends_life(&self, player: PlayerId, defender: baylee_core::ids::Defender) -> bool {
        matches!(defender, baylee_core::ids::Defender::Player(target) if player == target || self.two_headed_giant() && self.shares_turn(player, target))
    }

    /// Permanents on a player's side of combat, including teammates
    /// during shared turns. For costs and ownership use `battlefield_of`.
    pub fn combat_permanents(&self, player: PlayerId) -> impl Iterator<Item = &PublicObject> + '_ {
        self.battlefield
            .iter()
            .filter(move |o| self.shares_turn(o.controller, player))
    }

    /// How `object` on the stack divides its damage among its targets
    /// ([`Self::divided`]): each target with its share, in the order
    /// announced; empty for anything that divides nothing.
    #[must_use]
    pub fn division(&self, object: ObjectId) -> &[(TargetRef, u32)] {
        self.divided
            .iter()
            .find(|division| division.object == object)
            .map_or(&[], |division| division.shares.as_slice())
    }

    /// Describe exactly this target; never substitute a newer object at its handle.
    #[must_use]
    pub fn target_object(
        &self,
        target: baylee_core::ids::DamageSourceRef,
    ) -> Option<&DamageSourceView> {
        self.target_objects
            .iter()
            .find(|object| object.source == target)
    }

    /// Every printing this view actually shows.
    ///
    /// What a host uses to decide which print table entries a seat has earned:
    /// a client is entitled to the art of a card it can see, and to nothing
    /// else. Combat is not walked — it names objects by id, and every one of
    /// them is already on the battlefield.
    ///
    /// [`Self::looking_at`] *is* walked, and has to be: a card offered out of
    /// a library is a card this seat can see, and one whose printing it has
    /// never been sent. Without it a tutor would open a dialog of blank
    /// rectangles.
    ///
    /// So is [`SeatView::commanders`], for the same reason and one zone
    /// further out. A commander that declined CR 903.9b sits in its owner's
    /// *hand*, which no other seat's view walks — and the seat list still
    /// names it, because CR 903.3 designates it openly. Entitlement has to
    /// follow what the view actually says, or a seat is handed a card
    /// identity it has no printing for and draws a hole.
    pub fn prints(&self) -> impl Iterator<Item = PrintRef> + '_ {
        self.identities().map(|seen| seen.card.print)
    }

    /// Every card this view names, as the card rather than a printing of it.
    ///
    /// What card text is asked for by. The walk is [`Self::prints`]' own —
    /// one walk, so a seat is never asked about text it could not see the
    /// art of — plus the card each object's abilities are printed on
    /// ([`PublicObject::rules`], and a stack ability's `rules`), plus the
    /// card each grant's sentence is on ([`GrantSource::rules`]). Those
    /// differ only for a copy, which names two cards: the one it is and the
    /// one whose text it has. The `rules` fields carry the entitlement of the
    /// objects they sit on, a grant's that of its grantor, so adding them
    /// hands the seat nothing it was not already shown.
    ///
    /// A card may come up more than once; a caller collects into a set.
    ///
    /// [`GrantSource::rules`]: crate::GrantSource::rules
    pub fn cards(&self) -> impl Iterator<Item = CardIndex> + '_ {
        let printed_on = self.public_objects().flat_map(|object| {
            let ability = match object.stack_item {
                Some(StackItem::Ability { rules, .. }) => rules,
                _ => None,
            };
            let granted = object.grants.iter().filter_map(|g| g.rules);
            object
                .rules
                .into_iter()
                .chain(ability)
                .chain(object.prepared_spell)
                .chain(granted)
                .chain(
                    object
                        .ability_sources
                        .iter()
                        .filter_map(|source| source.rules),
                )
                .map(|r| r.card)
        });
        self.identities()
            .map(|seen| seen.card.index)
            .chain(printed_on)
            .chain(
                self.damage_sources
                    .iter()
                    .chain(&self.target_objects)
                    .filter_map(|source| source.rules)
                    .map(|rules| rules.card),
            )
    }

    /// Every card identity this view shows, zone by zone, each with where
    /// it was seen: the one walk [`Self::prints`], [`Self::cards`] and a
    /// report's card references (`client-core::bugreport::refs`) share, so a
    /// zone added to the view later is in all of them or in none.
    ///
    /// An object with no card behind it (a token, an emblem, a face-down
    /// permanent the seat may not look at) is not in it: there is no identity
    /// to yield.
    pub fn identities(&self) -> impl Iterator<Item = Seen<'_>> + '_ {
        let shared = self
            .shared_hands
            .iter()
            .flat_map(move |h| h.cards.iter().map(from_hand(SeenIn::SharedHand, h.player)));
        let controlled = self.controlled_hands.iter().flat_map(move |h| {
            h.cards
                .iter()
                .map(from_hand(SeenIn::ControlledHand, h.player))
        });
        let commanders = self.seats.iter().flat_map(|s| {
            s.commanders.iter().filter_map(move |c| {
                c.card.map(|card| Seen {
                    zone: SeenIn::Commander,
                    card,
                    object: Some(c.object),
                    name: c.name.as_str(),
                    owner: Some(s.player),
                    face_down: false,
                })
            })
        });
        self.hand
            .iter()
            .map(from_hand(SeenIn::Hand, self.seat))
            .chain(shared)
            .chain(controlled)
            .chain(
                self.battlefield
                    .iter()
                    .filter_map(from_public(SeenIn::Battlefield)),
            )
            .chain(self.stack.iter().filter_map(from_public(SeenIn::Stack)))
            .chain(
                self.graveyards
                    .iter()
                    .flatten()
                    .filter_map(from_public(SeenIn::Graveyard)),
            )
            .chain(
                self.exile
                    .iter()
                    .flatten()
                    .filter_map(from_public(SeenIn::Exile)),
            )
            .chain(
                self.command
                    .iter()
                    .flatten()
                    .filter_map(from_public(SeenIn::Command)),
            )
            .chain(
                self.looking_at
                    .iter()
                    .filter_map(from_public(SeenIn::LookingAt)),
            )
            .chain(
                self.library_tops
                    .iter()
                    .filter_map(from_public(SeenIn::LibraryTop)),
            )
            .chain(
                self.targeting
                    .iter()
                    .map(|t| &t.source)
                    .filter_map(from_public(SeenIn::TargetingSource)),
            )
            .chain(commanders)
            .chain(
                self.damage_sources
                    .iter()
                    .filter_map(from_described(SeenIn::DamageSource)),
            )
            .chain(
                self.target_objects
                    .iter()
                    .filter_map(from_described(SeenIn::TargetObject)),
            )
    }

    /// Every object in a zone this seat can see into, hand excluded (a hand
    /// card is a [`HandObject`]).
    fn public_objects(&self) -> impl Iterator<Item = &PublicObject> + '_ {
        self.battlefield
            .iter()
            .chain(&self.stack)
            .chain(self.graveyards.iter().flatten())
            .chain(self.exile.iter().flatten())
            .chain(self.command.iter().flatten())
            .chain(&self.looking_at)
            .chain(&self.library_tops)
            .chain(self.targeting.iter().map(|t| &t.source))
    }

    /// Every permanent controlled by a seat, in battlefield order.
    pub fn battlefield_of(&self, player: PlayerId) -> impl Iterator<Item = &PublicObject> + '_ {
        self.battlefield
            .iter()
            .filter(move |o| o.controller == player)
    }

    /// The seat line for a player.
    #[must_use]
    pub fn seat(&self, player: PlayerId) -> Option<&SeatView> {
        self.seats.iter().find(|s| s.player == player)
    }

    /// The seat whose Ring-bearer `creature` is (CR 701.54a), if it is one.
    #[must_use]
    pub fn seat_of_ring_bearer(&self, creature: ObjectId) -> Option<&SeatView> {
        self.seats
            .iter()
            .find(|seat| seat.ring_bearer == Some(creature))
    }

    /// The object with a given handle, wherever it currently is.
    ///
    /// [`Self::looking_at`] is searched last, so a card that is both on the
    /// table and being shown answers as the object on the table — the
    /// projected one, which is the one the rules are about.
    #[must_use]
    pub fn object(&self, id: ObjectId) -> Option<&PublicObject> {
        self.battlefield
            .iter()
            .chain(self.stack.iter())
            .chain(self.graveyards.iter().flatten())
            .chain(self.exile.iter().flatten())
            .chain(self.command.iter().flatten())
            .chain(self.looking_at.iter())
            .chain(self.library_tops.iter())
            .find(|o| o.id == id)
    }

    /// The top of the stack — the object that resolves next.
    #[must_use]
    pub fn top_of_stack(&self) -> Option<&PublicObject> {
        self.stack.last()
    }

    /// Seats still in the game, in turn order starting after the viewing seat.
    ///
    /// This is the order a client seats opponents around the table, so that the
    /// player on your left is the player who takes their turn after you.
    #[must_use]
    pub fn opponents_in_turn_order(&self) -> Vec<PlayerId> {
        let n = self.seats.len();
        let me = self.seat.get() as usize;
        (1..n)
            .map(|offset| self.seats[(me + offset) % n].player)
            .collect()
    }
}
