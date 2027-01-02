//! Ability definitions on cards.

use crate::cost::Cost;
use crate::effect::{Effect, TargetSpec};
use crate::filter::Filter;

/// When an activated ability may be played.
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug, crate::Parts)]
pub enum ActivationTiming {
    /// Any time you have priority.
    InstantSpeed,
    /// Requires priority even when the ability produces mana.
    PriorityOnly,
    /// Only in your main phase, empty stack ("as a sorcery").
    SorcerySpeed,
}

/// A printed constraint on an activated ability's X (CR 107.3a).
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug, crate::Parts)]
pub enum ActivationX {
    /// The controller may announce any nonnegative payable value.
    Any,
    /// The controller must announce at least this value.
    AtLeast(u32),
    /// The card defines X; determine it when announcing the activation.
    Defined(crate::Amount),
}

/// How often an activated ability may be used.
///
/// "Activate only once each turn" (Wall of Roots, Quirion Ranger, Scryb
/// Ranger) — a restriction on *activating*, so it is checked and recorded
/// where an activation is announced and paid for (CR 602.2), not where the
/// ability resolves. The tally is per object, so a permanent that leaves the
/// battlefield and comes back may be used again: CR 400.7 makes it a new
/// object with no memory of the old one.
///
/// **Each turn, not each of your turns.** A mana ability is activatable
/// whenever its controller has priority, so a Wall of Roots used on its
/// own turn is available again on the opponent's.
///
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug, crate::Parts)]
pub enum ActivationLimit {
    /// No printed limit — as often as its cost can be paid (CR 602.2).
    Unlimited,
    /// Exhaust: once for this ability on this incarnation (CR 702.177a).
    Exhaust,
    /// At most this many activations per turn, per object.
    PerTurn(u8),
    /// At most the currently evaluated number of activations each turn.
    PerTurnAmount(crate::Amount),
    /// Boast: this exact creature must have attacked this turn; normally once.
    /// Rules effects may allow a second activation during its controller's turn.
    Boast,
    /// Once per permanent incarnation (`CR 400.7`; Power-up and non-Exhaust
    /// "Activate only once" abilities). Tracked via a per-incarnation
    /// activation bitmask and reset whenever the permanent changes zones.
    /// Appended to preserve replay identities.
    OncePerPermanent,
    // Lane "effects".
    /// "Choose one that hasn't been chosen this turn" of a modal activated
    /// ability: each of its modes once a turn, on this object (`CR 400.7`).
    EachModeOncePerTurn,
    /// "Choose one that hasn't been chosen": each of its modes once, for as
    /// long as this is the same object.
    EachModeOncePerPermanent,
}

/// Where an activated ability may be activated from.
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug, crate::Parts)]
pub enum ActivationZone {
    /// On the battlefield (default).
    Battlefield,
    /// On the battlefield, activated only by its owner, regardless of controller.
    BattlefieldOwner,
    /// Any player may activate this battlefield ability.
    BattlefieldAnyPlayer,
    /// Only opponents of this permanent's controller may activate it.
    BattlefieldOpponent,
    /// On the battlefield, activated only by the controller of the permanent
    /// this Aura/Equipment is attached to (Merseine: "Enchanted creature's
    /// controller may pay").
    BattlefieldAttachedController,
    /// From the owner's command zone.
    Command,
    /// From your hand (cycling).
    Hand,
    /// From your graveyard (eternalize, embalm): the card is in its owner's
    /// graveyard and the owner activates it.
    Graveyard,
    /// On the battlefield under your control, or from your command zone.
    BattlefieldOrCommand,
    /// From your hand or from your command zone (commander ninjutsu, CR 702.49d).
    /// Appended to preserve replay identities.
    HandOrCommand,
    // ----- lane zones -----
    /// From exile: the card lies face up in its owner's exile and the owner
    /// activates it (Torrent Elemental).
    Exile,
    /// From your graveyard or from exile (Mister Immortal).
    GraveyardOrExile,
}

/// Where a printed triggered ability functions (CR 113.6).
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug, crate::Parts)]
pub enum TriggerZone {
    /// The normal zone; leaves-the-battlefield triggers also look back here.
    Battlefield,
    /// In the card owner's graveyard (CR 113.6b, 113.6m).
    Graveyard,
    /// In exile (CR 113.6b, All Hallow's Eve).
    Exile,
    /// In the card owner's command zone (CR 113.6b: Oloro, Ageless Ascetic).
    Command,
    /// On the battlefield or in the card owner's command zone (CR 113.6b:
    /// eminence — Edgar Markov, Inalla, Arahbo, Sidar Jabari).
    BattlefieldOrCommand,
}

impl TriggerZone {
    /// Whether this trigger zone includes the battlefield.
    #[must_use]
    pub const fn functions_on_battlefield(self) -> bool {
        matches!(self, Self::Battlefield | Self::BattlefieldOrCommand)
    }

    /// Whether this trigger zone includes the owner's command zone.
    #[must_use]
    pub const fn functions_in_command(self) -> bool {
        matches!(self, Self::Command | Self::BattlefieldOrCommand)
    }
}

/// Steps a trigger can listen to, and a step a timing restriction names.
///
/// Listed in turn order, which is the order [`Condition::BeforeStep`]
/// compares in.
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug, crate::Parts)]
pub enum StepKind {
    /// Upkeep step.
    Upkeep,
    /// Draw step.
    Draw,
    /// Beginning of combat.
    CombatBegin,
    /// Declare attackers step (CR 508): attackers are declared as it
    /// begins.
    DeclareAttackers,
    /// Declare blockers step (CR 509): blockers are declared as it begins.
    DeclareBlockers,
    /// A combat damage step (CR 510), the first-strike one included: a
    /// combat with first strike has two, and "the combat damage step" is
    /// reached at the first of them.
    CombatDamage,
    /// End of combat step.
    CombatEnd,
    /// End step.
    End,
    /// First actual main phase reached this turn (not necessarily precombat).
    FirstMain,
    /// Second actual main phase reached this turn (CR 505.1a; postcombat main
    /// phase or the second main phase under extra combat/main phases).
    /// Appended to preserve replay identities.
    SecondMain,
    /// Each main phase after the first actual main phase of the turn (CR 505.1a).
    PostcombatMain,
}

/// Which kind of attacked defender [`Trigger::AttackersDeclaredAtTarget`] listens
/// for (`CR 508.3`, `AttackersDeclaredOneTarget`).
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug, crate::Parts)]
pub enum AttackedTargetKind {
    /// Any attacked player, planeswalker, or battle.
    Any,
    /// Any attacked player.
    Player,
    /// An opponent of the trigger's controller (player only).
    Opponent,
    /// The trigger's controller (player only).
    You,
    /// Any attacked planeswalker.
    Planeswalker,
    /// Any attacked battle.
    Battle,
    /// The trigger's controller or a planeswalker they control.
    YouOrYourPlaneswalker,
    /// An opponent of the trigger's controller or a planeswalker an opponent controls.
    OpponentOrTheirPlaneswalker,
    /// The player enchanted by this Aura (`Player.EnchantedBy`).
    EnchantedPlayer,
}

/// Relational comparison operator between two [`crate::Amount`] expressions.
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug, crate::Parts)]
pub enum AmountCmp {
    /// `left >= right`.
    AtLeast,
    /// `left > right`.
    GreaterThan,
    /// `left <= right`.
    AtMost,
    /// `left < right`.
    LessThan,
    /// `left == right`.
    Equal,
    /// `left != right`.
    NotEqual,
}

impl AmountCmp {
    /// Evaluates `left <op> right`.
    #[must_use]
    pub const fn holds(self, left: u32, right: u32) -> bool {
        use core::cmp::Ordering;

        self.holds_ordering(if left < right {
            Ordering::Less
        } else if left > right {
            Ordering::Greater
        } else {
            Ordering::Equal
        })
    }

    /// Applies this operator to the ordering of two numeric operands.
    #[must_use]
    pub const fn holds_ordering(self, ordering: core::cmp::Ordering) -> bool {
        match self {
            Self::AtLeast => ordering.is_ge(),
            Self::GreaterThan => ordering.is_gt(),
            Self::AtMost => ordering.is_le(),
            Self::LessThan => ordering.is_lt(),
            Self::Equal => ordering.is_eq(),
            Self::NotEqual => ordering.is_ne(),
        }
    }
}

/// A signed life total read when a condition is checked (CR 107.1b).
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug, crate::Parts)]
pub enum LifeTotalOperand {
    /// The ability or spell controller's life total.
    You,
    /// The lowest life total among that controller's opponents still in the game.
    LowestOpponent,
    /// The highest life total among those opponents: "if an opponent has more
    /// life than you". Appended to preserve replay identities.
    HighestOpponent,
}

/// A recipient of a historical counter placement (CR 122.6).
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug, crate::Parts)]
pub enum CounterPlacementSubject {
    /// The exact incarnation of the ability's source.
    Source,
    /// A battlefield creature at the time of placement.
    Creature,
    /// A permanent the ability controller controlled at the time of placement.
    YourPermanent,
}

/// A sentence a card states about the game, for an ability that only does
/// something while it is true.
///
/// It was `ActivationCondition` and named for its one reader — metalcraft
/// and the verge lands, gating [`AbilityDef::ActivatedConditional`]. The
/// name was the accident: a condition is about the *game*, not about how
/// the ability that states it gets used, and Magic asks the same sentences
/// of a triggered ability's intervening-`if` clause (CR 603.4). One
/// vocabulary, and one reader in `eval::condition_holds`, which is what
/// keeps the two from drifting into different answers to the same words.
///
/// What differs between the two is not the sentence but **when it is
/// asked**: an activation condition is checked once, when the ability
/// would be activated (CR 602.5 — "a player can't begin to activate an
/// ability that's prohibited from being activated"), and an intervening
/// `if` is checked twice — once when the ability would trigger and again
/// as it resolves.
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug, crate::Parts)]
#[part(Condition)]
pub enum Condition {
    /// This source incarnation was cast by the ability controller.
    SourceWasCastByYou,
    /// A card discarded for this ability's cost matched before leaving the hand.
    DiscardedForCost(&'static Filter),
    /// It is one of your first N turns to actually begin.
    DuringYourFirstTurns(u32),
    /// A permanent left the battlefield under your control this turn.
    Revolt,
    /// You cast an instant or sorcery spell this turn, even if countered.
    CastInstantOrSorceryThisTurn,
    /// You cast a creature spell this turn, even if countered.
    CastCreatureThisTurn,
    /// You declared at least this many distinct creature incarnations as attackers this turn.
    AttackedWithAtLeast(u32),
    /// This exact incarnation attacked during its controller's last completed turn.
    SourceAttackedDuringYourLastTurn,
    /// A permanent with any listed subtype entered under your control this turn.
    EnteredSubtypeUnderYourControlThisTurn(&'static [baylee_core::ids::SubtypeId]),
    /// One opponent was dealt at least this much damage this turn.
    OpponentWasDealtAtLeast(u32),
    /// Every player still in the game has an empty hand.
    EveryHandEmpty,
    /// At least one remaining player's library has at most this many cards.
    AnyLibraryAtMost(u32),
    /// The signed sum of power of your creatures meets this bound.
    ControlledCreaturePowerAtLeast(i32),
    /// This incarnation dealt damage to an opponent of its current controller this turn.
    SourceDamagedOpponentThisTurn,
    /// The source was present and untapped at the beginning of this turn.
    SourceStartedTurnUntapped,
    /// At least one opponent has this many poison counters.
    OpponentPoisonAtLeast(u16),
    /// An evaluated magnitude meets the printed lower bound.
    AmountAtLeast(crate::Amount, u32),
    /// The evaluated number is even, including zero.
    AmountIsEven(crate::Amount),
    /// This incarnation blocked or became blocked since your previous upkeep.
    SourceBlockedOrWasBlockedSinceYourLastUpkeep,
    /// A creature damaged by this source incarnation died this turn.
    CreatureDamagedBySourceDiedThisTurn,
    /// At least one eligible defending player controls no matching permanent.
    SomeDefendingPlayerControlsNone(&'static Filter),
    /// At least one opponent controls at most this many matching permanents.
    OpponentControlCountAtMost(&'static Filter, u32),
    /// An opponent controls more matching permanents than you do.
    OpponentControlsMore(&'static Filter),
    /// An opponent controls at least N more matching permanents than you.
    OpponentControlsMoreBy(&'static Filter, u32),
    /// This player did not start the game, independent of the current turn.
    NotStartingPlayer,
    /// At least this many of the named card types occur in your graveyard.
    GraveyardTypesAmongAtLeast {
        /// Card types that contribute to the count.
        types: baylee_core::types::TypeSet,
        /// Minimum number of distinct types.
        minimum: u8,
    },
    /// This incarnation was declared as an attacker or blocker this combat,
    /// even if it has since been removed from combat.
    AttackedOrBlockedThisCombat,
    /// It is the current controller's turn (not necessarily the owner's).
    YourTurn,
    /// The controller has at most this many life.
    LifeAtMost(i32),
    /// "If your life total is less than your starting life total" (Resolute
    /// Archangel): the controller's life is below the starting life total of
    /// this game (CR 103.4), whatever the format made it.
    LifeBelowStarting,
    /// "If no spells were cast last turn" — by any player (the Innistrad
    /// werewolves). There was no last turn at the first upkeep of the game,
    /// so the sentence is false there, as daybound's own check is skipped.
    NoSpellsCastLastTurn,
    /// "If you haven't cast a spell this turn" (Conduit of Worlds): the
    /// controller has cast no spell this turn, counting spells that were
    /// countered since and spells cast before the source was theirs.
    YouCastNoSpellThisTurn,
    /// "If a player cast N or more spells last turn" — one player, any
    /// player: the werewolves' way back to their front face.
    APlayerCastLastTurnAtLeast(u8),
    /// You control at least N permanents matching the filter.
    ControlCount(&'static Filter, u8),
    /// At least this many controlled matches, excluding the exact event object.
    ControlCountExceptEvent(&'static Filter, u8),
    /// About the triggering event's creature: at least one creature other
    /// than this source blocking it matches `some`, and no creature blocking
    /// it matches `none` (Wall of Caltrops: "if at least one other Wall
    /// creature is blocking that creature and no non-Wall creatures are
    /// blocking that creature").
    EventBlockedByOthers {
        /// What at least one other blocker is.
        some: &'static Filter,
        /// What no blocker may be.
        none: &'static Filter,
    },
    /// "Cast this spell only after combat" (Glyph of Reincarnation): the
    /// turn is in its postcombat main phase or its end phase.
    AfterCombat,
    /// The opponent the source chose as it entered
    /// (`EnterModifier::ChooseOpponent`) controls a permanent the filter
    /// matches, read with the ability's controller as "you" and the source
    /// as "this" (Jihad: "as long as the chosen player controls a nontoken
    /// permanent of the chosen color"). False with no chosen opponent, or
    /// once that player has left the game.
    ChosenOpponentControls(&'static crate::Filter),
    /// The chosen color occurs strictly more often than every other color among
    /// the chosen opponent's matching permanents. Multicolored objects count for each color.
    ChosenColorIsUniqueMostCommon(&'static crate::Filter),
    /// The resolution's first target is a spell that would destroy a
    /// permanent the filter matches if it resolved now (Equinox: "if it
    /// would destroy a land you control"): one of its own top-level
    /// `Destroy` instructions names such a permanent among its targets, or
    /// one of its `DestroyAll` sweeps (read with the spell's controller as
    /// "you") reaches one. What the spell would destroy only after a choice
    /// (a "may", a choice made as it resolves, a random pick) or only
    /// indirectly (damage, a sacrifice) does not count (the 2004 and 2008
    /// rulings), and neither does an indestructible permanent. Meaningful
    /// only while a resolution asks it; anywhere else it is false.
    TargetSpellWouldDestroy(&'static crate::Filter),
    /// You control **at most** N permanents matching the filter —
    /// Glimmervoid's "if you control no artifacts" and Thran Quarry's "if
    /// you control no creatures", both at nought.
    ///
    /// The downward twin of the line above, and not a parameter on it: the
    /// two sentences are opposite in what a board does to them, and a card
    /// that counts downwards is sacrificing itself while one that counts up
    /// is being rewarded. Its absence was not two cards sitting unwritten —
    /// both lands shipped with the end-step clause **off**, which is a land
    /// that never sacrifices itself and so is strictly stronger than the one
    /// printed.
    ControlCountAtMost(&'static Filter, u8),
    /// At least N permanents on the battlefield match the filter, whoever
    /// controls them — "if there are three or more creatures on the
    /// battlefield". [`Self::ControlCount`] counts one player's side of the
    /// table and this one all of it.
    BattlefieldCount(&'static Filter, u8),
    /// At most N permanents on the battlefield match the filter, whoever
    /// controls them — Pestilence's "if no creatures are on the
    /// battlefield" is at most none.
    BattlefieldCountAtMost(&'static Filter, u8),
    /// You control permanents matching the filter with at least N
    /// **different names** among them — Field of the Dead's "if you
    /// control seven or more lands with different names".
    ///
    /// A count of names, not of permanents: two Forests are one. A
    /// permanent with no name (a face-down one, CR 708.2a) has no name to
    /// differ by and adds nothing.
    ControlDistinctNames(&'static Filter, u8),
    /// **An opponent** controls at least N permanents matching the filter
    /// (Tectonic Edge — "activate only if an opponent controls four or more
    /// lands").
    ///
    /// `any` and not a sum: the sentence is true at a table where one of
    /// three opponents has four lands, which is the same reading
    /// [`Self::OpponentGraveyardCountAtLeast`] already makes of its own
    /// seat.
    ///
    /// The seat is narrowed by the walk and the filter is evaluated from
    /// the **asker's** side, so `Filter::ControlledByOpponent` inside one
    /// is true and `Filter::ControlledByYou` is the contradiction. That is
    /// not a free choice: `xtask validate` holds a card whose text says
    /// "an opponent controls" to a filter that says so, so the scope is
    /// written on the card as well as walked here.
    OpponentControlCount(&'static Filter, u8),
    /// You have at most N cards in hand — hellbent at nought (Keldon
    /// Megaliths, Sea Gate Wreckage).
    ///
    /// Hellbent is an ability word with no rules meaning, exactly like the
    /// threshold below, so the count is a parameter rather than a fixed
    /// nought and nothing here may read the word.
    HandSizeAtMost(u8),
    /// The active player had at most N cards in hand at the beginning of
    /// this turn, before any turn-based action or trigger.
    HandSizeAtTurnStartAtMost(u8),
    /// At least one player still in the game has at most N cards in hand.
    APlayerHandSizeAtMost(u8),
    /// The controller has played at least N lands this turn (CR 305.2).
    /// Fastbond's "if it wasn't the first land you played this turn" is 2:
    /// a trigger on the play is collected after the land it is about was
    /// counted, and the count only grows within a turn, so the second ask
    /// at resolution (CR 603.4) answers as the first did. The count is
    /// reset as its player's own turn begins, which is the only turn this
    /// engine lets a player play lands on.
    LandsPlayedThisTurnAtLeast(u8),
    /// You have **exactly** N cards in hand (Library of Alexandria).
    ///
    /// The sibling of the line above for the same reason
    /// [`Self::CountersOnSelfExactly`] is the sibling of
    /// [`Self::CountersOnSelf`]: a card that prints "exactly seven" is a
    /// card that stops working when you draw the eighth, and an "at most"
    /// reading of it would hand the draw to every hand size below seven.
    HandSizeExactly(u8),
    /// An opponent has at least N cards in their graveyard (Sheoldred's
    /// flip condition).
    OpponentGraveyardCountAtLeast(u8),
    /// **Your** graveyard holds at least N cards — threshold, always seven.
    ///
    /// Threshold has **no CR rule** and deliberately no keyword bit: the
    /// glossary says it "used to be a keyword ability. It is now an ability
    /// word and has no rules meaning", and every card printed with it was
    /// errata'd into the words it stands for. So the condition is the whole
    /// of it, the count is a parameter rather than a fixed 7, and nothing
    /// here may read the word.
    ///
    /// The sibling of the line above and not a parameter on it, because the
    /// two count different players and no card asks the question with the
    /// seat left open. Its absence was not a card sitting unwritten: Cabal
    /// Pit and Centaur Garden shipped the gated ability **ungated**, which
    /// is a land strictly stronger than the one printed, while Barbarian
    /// Ring left the same ability off entirely. One missing variant, two
    /// opposite wrong answers — which is the argument for the variant rather
    /// than for a house style.
    GraveyardCountAtLeast(u8),
    /// At least this many distinct card types among cards in your graveyard.
    GraveyardTypesAtLeast(u8),
    /// This card is in your graveyard with at least N matching **cards**
    /// above it. The graveyard's order matters (CR 404.1–3); cards below
    /// the source and tokens do not count.
    GraveyardCardsAbove(&'static Filter, u8),
    /// The source has at least N counters of a kind (Luminarch
    /// Ascension's quest counters).
    CountersOnSelf(crate::effect::CounterKind, u8),
    /// The source has exactly N counters of a kind.
    CountersOnSelfExactly(crate::effect::CounterKind, u8),
    /// The source has at least the first number and no more than the second
    /// of a kind of counter: a leveler's `{LEVEL N1-N2}` band (CR 711.2a,
    /// "As long as this creature has at least N1 level counters on it, but
    /// no more than N2 level counters on it"). The open `{LEVEL N3+}` band
    /// is [`Self::CountersOnSelf`] (CR 711.2b).
    CountersOnSelfBetween(crate::effect::CounterKind, u8, u8),
    /// A station symbol, `{N+}`: the source has N or more charge counters
    /// on it (CR 722.2a, "As long as this permanent has N or more charge
    /// counters on it, it has [abilities]").
    ///
    /// The same count as `CountersOnSelf(CounterKind::Charge, N)`, and a
    /// variant of its own because it is asked differently. It says whether
    /// the permanent **has** the ability, not an intervening `if` (CR
    /// 603.4): a static ability carrying it applies only while it holds, an
    /// activated one may be activated only while it holds, and a triggered
    /// one triggers only while it holds and is then not asked again, because
    /// a triggered ability on the stack exists independently of its source
    /// (CR 113.7a). An Inspirit, Flagship Vessel destroyed in response to
    /// its own combat trigger still puts the counters on its target.
    Station(u8),
    /// The controller has earned an enduring story (CR 702.195).
    EnduringStory,
    /// The controller has the city's blessing (CR 702.131c).
    CitysBlessing,
    /// The controller has speed 4.
    MaxSpeed,
    /// Test the source as it is or, if it left, as it last existed (CR 608.2h).
    /// An explicit zone test asks where it is now and disables that fallback.
    SourceMatches(&'static Filter),
    /// The permanent enchanted or equipped by the source matches this
    /// filter. An intervening condition reads the attachment again on
    /// resolution, using the source's last attachment if it has left.
    AttachedMatches(&'static Filter),
    /// "If you can't" of "sacrifice a [filter]": you control a permanent
    /// the filter matches, asked with the ability's source as the filter's
    /// `This` — the permanents `Effect::SacrificeFilter` would offer you.
    /// Lord of the Pit's "sacrifice a creature other than this creature. If
    /// you can't, …" is `IfCondition { condition: CanSacrifice(&f), then:
    /// &[SacrificeFilter { who: You, filter: &f }], otherwise: … }`.
    ///
    /// Not `ControlCount(&f, 1)`: that one asks each permanent with itself
    /// as `This`, so `Filter::Another` never matches there.
    CanSacrifice(&'static Filter),
    /// "Activate only during combat" (Jade Statue): the combat phase of any
    /// player's turn, from the beginning of combat step to the end of combat
    /// step (CR 506.1).
    DuringCombat,
    /// At least one of these holds ("activate only if this land entered
    /// this turn **or** if you control a basic land" — the Gathering Place
    /// cycle).
    ///
    /// A combinator rather than a flag on each variant, because the two
    /// halves of that sentence are different kinds of question — one reads
    /// the source, the other counts the board — and a variant that carried
    /// "or you control a basic land" would have to be added to every
    /// `Condition` the cycle could ever pair it with.
    ///
    /// A conjunction printed inside an effect is nested
    /// `Effect::IfCondition`s (the Urza lands' "if you control an Urza's
    /// Mine and an Urza's Power-Plant"); [`Condition::All`] is for one that
    /// stands where a single condition is all there is room for.
    Any(&'static [Condition]),
    /// Every one of these holds. "Activate only during your upkeep" is
    /// `All(&[YourTurn, DuringStep(StepKind::Upkeep)])`: a restriction on
    /// activating (CR 602.5) is one condition, and the sentence is two.
    All(&'static [Condition]),
    /// "If a player has more life than each other player" (Ghazbán Ogre):
    /// one player still in the game has strictly the most life.
    APlayerHasMostLife,
    /// It is an opponent's turn: the active player is an opponent of
    /// "you". Not `Not(&YourTurn)`, which a teammate's turn also satisfies.
    OpponentsTurn,
    /// Test the current step or main phase. First, second and postcombat
    /// main phases use the number of main phases begun this turn.
    DuringStep(StepKind),
    /// This turn has not yet reached this step (CR 506.8): "cast this spell
    /// only before blockers are declared" is `BeforeStep(DeclareBlockers)`,
    /// since blockers are declared as that step begins (CR 506.8b), and
    /// "before the combat damage step" is `BeforeStep(CombatDamage)`. Past
    /// the step's place in the turn it is false, whether or not the step
    /// happened: with no attackers there is no combat damage step (CR
    /// 508.8), and the end of combat step is after it all the same (CR
    /// 506.7e).
    BeforeStep(StepKind),
    /// "If X is N or more" — the X announced for the spell that is the
    /// source (Finale of Devastation). Read off the source's announced X,
    /// as `Filter::CmcAtMostX` reads it; a source that is gone or announced
    /// none has X = 0.
    XAtLeast(u32),
    /// Holds while the condition it names does not — the printed "unless":
    /// Wayward Swordtooth "can't attack or block unless you have the city's
    /// blessing" is a static that holds while `Not(&CitysBlessing)` does.
    Not(&'static Condition),
    /// "If this spell's dash cost was paid" (CR 702.109a), asked of the
    /// source: it is on the battlefield as the permanent a spell cast for
    /// its dash cost became, and has not left it since. The engine writes
    /// dash's return itself; no card prints this.
    DashCostPaid,
    /// "Unless it escaped" (Uro, Titan of Nature's Wrath): the source is the
    /// spell cast from a graveyard with escape, or the permanent that spell
    /// became, and has not left the battlefield since (CR 702.138b).
    Escaped,
    /// At least this many creatures died during the current turn.
    CreaturesDiedThisTurnAtLeast(u32),
    /// This player sacrificed at least this many permanents with the subtype this turn.
    /// Reads actual sacrifice events and captured subtype/controller facts.
    SacrificedSubtypeThisTurn {
        /// Subtype captured when the permanent was sacrificed.
        subtype: baylee_core::ids::SubtypeId,
        /// Minimum actual sacrifices by this player this turn.
        count: u32,
    },
    /// A permanent card owned by this player reached their graveyard this turn.
    /// Tokens and destination-replaced moves do not qualify.
    DescendedThisTurn,
    /// Total counters of all kinds on the source is even (0 is even; Sab-Sunen, Luxa Embodied).
    EvenCountersOnSelf,
    /// The permanent sacrificed or exiled as a cost to cast this spell or
    /// activate this ability matched the filter as it last existed on the
    /// battlefield (Ebon Praetor, Soul Exchange: "if the sacrificed/exiled
    /// creature was a Thrull").
    SacrificedForCost(&'static Filter),
    /// Echo's intervening `if` (CR 702.30a, CR 603.4): this permanent came
    /// under your control since the beginning of your last upkeep, and it is
    /// still yours to sacrifice.
    SourceCameUnderYourControlSinceYourLastUpkeep,
    /// The ability's source was blocked earlier this turn, as that exact
    /// battlefield incarnation (CR 400.7, CR 603.4).
    SourceWasBlockedThisTurn,
    /// You control strictly more matching permanents than each other
    /// still-in-game player (Peer Pressure). Appended to preserve replay
    /// identities.
    ControlMoreThanEachOtherPlayer(&'static Filter),
    /// The source spell (or the permanent that spell became as it resolved)
    /// was kicked with `face.additional_costs[index]` (CR 702.33f, CR 400.7d).
    /// Appended to preserve replay identities.
    KickedWith(u8),
    /// "If this spell's blitz cost was paid" (CR 702.152a), asked of the
    /// source on the battlefield as the permanent a spell cast for its blitz
    /// cost became, and not having left it since. Appended to preserve replay
    /// identities.
    BlitzCostPaid,
    /// The source spell (or the permanent that spell became on resolving from
    /// the stack) was cast for an `AlternativeCost` (`CastModeKind::Alternative`,
    /// e.g. spectacle, surge, prowl, evoke; CR 601.2b, CR 400.7d). Appended to
    /// preserve replay identities.
    AltCostPaid,
    /// An opponent lost life this turn (Spectacle, CR 702.137a; Bloodthirst).
    /// Appended to preserve replay identities.
    OpponentLostLifeThisTurn,
    /// You or one of your teammates has cast another spell this turn (Surge,
    /// CR 702.117a). Appended to preserve replay identities.
    Surge,
    /// A player was dealt combat damage this turn by a source that, at the
    /// time it dealt that damage, was under your control and had any of this
    /// spell's creature types (Prowl, CR 702.76a). Appended to preserve replay
    /// identities.
    Prowl,
    /// You control one of your own designated commanders on the battlefield
    /// (CR 903.3c–d, 702.124d: Bastion Protector, Loyal Apprentice). Appended
    /// to preserve replay identities.
    ControlYourCommander,
    /// This exact source object is currently in the stated zone (CR 113.6b,
    /// CR 603.4, CR 400.7: Oloro's and eminence's intervening `if`). Appended
    /// to preserve replay identities.
    SourceInZone(crate::ZoneRef),
    /// This spell (or the permanent it became) was bargained by sacrificing an
    /// artifact, enchantment, or token as an additional cost (Bargain,
    /// CR 702.166b–c). Appended to preserve replay identities.
    Bargained,
    /// This spell (or the permanent it became, or a copy of either) is
    /// prototyped (Prototype, CR 702.160, CR 719.3b–d). Appended to preserve
    /// replay identities.
    Prototyped,
    /// The game is in the combat phase in or after the declare-blockers step
    /// (`DeclareBlockers`, `CombatDamageFirst`, `CombatDamage`, or `CombatEnd`),
    /// so blockers have already been declared (ninjutsu, CR 702.49a). Appended
    /// to preserve replay identities.
    InCombatAfterBlockers,
    /// Whether the object named by `what` (`&TargetSpec::Object(&Filter::Any)`
    /// for first target, `&TargetSpec::EventObject` for the event object, or
    /// `&TargetSpec::ThisObject` for source) matches `filter`, reading
    /// last-known characteristics if it departed earlier in resolution
    /// (CR 608.2h, CR 603.4). Appended to preserve replay identities.
    ObjectMatches {
        /// Which object to test.
        what: &'static TargetSpec,
        /// Predicate tested against that object.
        filter: &'static Filter,
    },
    /// Compares two evaluated [`crate::Amount`] expressions (`left <op> right`).
    /// Appended to preserve replay identities.
    AmountCompare {
        /// Left-hand evaluated amount.
        left: &'static crate::Amount,
        /// Relational operator.
        op: AmountCmp,
        /// Right-hand evaluated amount.
        right: &'static crate::Amount,
    },
    /// Whether this permanent currently has the renowned designation
    /// (CR 702.112b–c; e.g. `Condition::Not(&Condition::IsRenowned)` for
    /// renown's intervening `if`, or `Condition::IsRenowned` for "as long as
    /// this creature is renowned"). Appended to preserve replay identities.
    IsRenowned,
    /// The source permanent is currently paired with another creature via
    /// soulbond ("As long as [this] is paired with another creature…",
    /// CR 702.95a–e). Appended to preserve replay identities.
    IsPaired,
    /// Soulbond's self-ETB intervening `if` (CR 702.95a, CR 603.4): the source
    /// is an unpaired creature you control and you control at least one other
    /// unpaired creature. Appended to preserve replay identities.
    SoulbondSelfCanPair,
    /// Soulbond's other-creature-ETB intervening `if` (CR 702.95a, CR 603.4):
    /// both the source and the entering event creature are still unpaired
    /// creatures under your control. Appended to preserve replay identities.
    SoulbondEventCanPair,
    /// This spell's (or the permanent it became's) gift cost was promised as it
    /// was cast (`Rider::GiftPromisedTo`, CR 702.174a, CR 702.174k). Appended to
    /// preserve replay identities.
    GiftWasPromised,
    /// An opponent of "you" was dealt damage this turn (Bloodthirst,
    /// CR 702.54a — distinct from life loss). Appended to preserve replay
    /// identities.
    OpponentDealtDamageThisTurn,
    /// Evolve's intervening `if` (CR 702.100c, CR 603.4, CR 608.2h): both this
    /// permanent and the entering creature from the trigger event are creatures
    /// (using LKI if departed) and the entering creature has strictly greater
    /// power or strictly greater toughness than this permanent. Appended to
    /// preserve replay identities.
    EvolveFromEvent,
    /// "If this spell's warp cost was paid" (CR 702.185a), asked of the source
    /// spell or the permanent it became on resolving from the stack while it
    /// remains on the battlefield. Appended to preserve replay identities.
    WarpCostPaid,
    /// A card was warped this turn (CR 702.185c), restricted to players
    /// matching the relation when `Some(who)` or any player when `None` ("if a
    /// card was warped this turn"). Appended to preserve replay identities.
    SpellWarpedThisTurn(Option<crate::PlayerRel>),
    /// At least one snow mana (mana produced by a snow source, CR 107.4h) was
    /// spent to cast this spell, activate this ability, or cast the spell that
    /// became this permanent. Appended to preserve replay identities.
    SnowManaWasSpent,
    /// Source permanent is on the battlefield and is monstrous (CR 701.37a–b).
    /// Appended to preserve replay identities.
    IsMonstrous,
    /// Source permanent is on the battlefield and is suspected (CR 701.60a–b).
    /// Appended to preserve replay identities.
    IsSuspected,
    /// "You" currently control a creature on the battlefield with the
    /// Ring-bearer designation (CR 701.54a, CR 701.54e). Appended to preserve
    /// replay identities.
    HasRingBearer,
    /// A player was dealt combat damage this turn by a creature that, at the
    /// time it dealt that damage, was an Assassin creature or a commander under
    /// your control (Freerunning, CR 702.173a). Appended to preserve replay
    /// identities.
    DealtCombatDamageToPlayerByAssassinOrCommanderThisTurn,
    /// A player matching the relation has committed a crime this turn
    /// (CR 700.13). Appended to preserve replay identities.
    CommittedCrimeThisTurn(crate::PlayerRel),
    /// You have spent at least `N` total mana to cast spells this turn
    /// (expend N, CR 700.14). Appended to preserve replay identities.
    ExpendedThisTurn(u32),
    /// "If tribute wasn't paid" (CR 702.104b): true when no opponent chose to
    /// have this permanent enter the battlefield with +1/+1 counters from its
    /// [`crate::EnterModifier::Tribute`] ability. Appended to preserve replay
    /// identities.
    TributeWasNotPaid,
    /// The source's Class level is exactly N, the requirement to advance
    /// to N + 1 (CR 717.2a). A permanent with no level is level 1 (CR 717.2d).
    /// Appended to preserve replay identities.
    ClassLevelExactly(u8),
    /// The source has the abilities printed at Class level N (CR 717.2a).
    /// A triggered ability checks this when it triggers. Appended to preserve
    /// replay identities.
    ClassLevelAtLeast(u8),
    /// A player matching `PlayerRel` currently has the initiative (CR 725.1).
    /// Appended to preserve replay identities.
    HasInitiative(crate::PlayerRel),
    /// A player matching `PlayerRel` is currently the monarch (CR 724.1).
    /// Appended to preserve replay identities.
    IsMonarch(crate::PlayerRel),
    /// A player matching `PlayerRel` has completed at least one dungeon this
    /// game (CR 309.7). Appended to preserve replay identities.
    CompletedADungeon(crate::PlayerRel),
    /// Trigger-time-only condition (`NoResolvingCheck`, CR 603.4): evaluated
    /// when determining whether a triggered ability triggers, and **not**
    /// re-checked as an intervening `if` clause when the ability resolves
    /// (Battalion, Pack Tactics, `"Whenever ~ attacks while [condition]"`).
    /// May sit at top level or inside [`Self::All`] alongside a genuine
    /// intervening `if` clause. Appended to preserve replay identities.
    TriggerOnly(&'static Self),
    /// The source spell (or the permanent that spell became on resolving from
    /// the stack, CR 400.7d, or a copy of that spell, CR 707.10) had its
    /// non-kicker [`crate::FaceRare::optional_cost`] paid (`CR 118.8b`).
    /// Appended to preserve replay identities.
    OptionalCostPaid,
    /// At least one player still in the game has N cards in their graveyard.
    /// Appended to preserve replay identities.
    AnyGraveyardCountAtLeast(u16),
    /// "If a [kind] counter was put on this permanent this turn": at least
    /// one counter of `kind` was actually put on this exact source
    /// incarnation since the turn began (CR 122.6, CR 400.7). A placement
    /// that a replacement reduced to nothing put none. With `by_you`, only a
    /// placement made by the ability's controller counts ("you put").
    /// Appended to preserve replay identities.
    CountersPlacedOnSourceThisTurn {
        /// The counter kind that must have been put on the source.
        kind: crate::effect::CounterKind,
        /// Only placements made by "you" (the ability's controller) count.
        by_you: bool,
    },
    /// Whether the caster controlled a permanent with `SubtypeId` as this spell
    /// (or the spell that became this permanent, `CR 400.7d`, or a copy of it,
    /// `CR 707.10`) finished being cast (`CR 601.2i`; Tarkir Dragon-reveal
    /// cycle). Appended to preserve replay identities.
    ControlledSubtypeOnCast(baylee_core::ids::SubtypeId),
    /// This source incarnation (spell on the stack or the permanent it became on
    /// resolving, `CR 400.7d`, `CR 603.4`, `CR 608.2h`) was cast by any player
    /// (*Anti-Venom, Horrifying Healer*, *Doomsday Excruciator*, *Wedding Ring*).
    /// False for spell copies (`CR 707.10`) and uncast permanents. Appended to
    /// preserve replay identities.
    SourceWasCast,
    /// This source incarnation (spell on the stack or the permanent it became on
    /// resolving, `CR 400.7d`, `CR 603.4`, `CR 608.2h`) was cast from anywhere
    /// other than a hand (*Antiquities on the Loose*, *Otterball Antics*). False
    /// for spell copies (`CR 707.10`) and uncast objects. Appended to preserve
    /// replay identities.
    CastFromOtherThanHand,
    /// This source incarnation (spell on the stack or the permanent it became on
    /// resolving, `CR 400.7d`, `CR 603.4`, `CR 608.2h`) was cast from `ZoneRef`
    /// (*Increasing Devotion*, *Delayed Blast Fireball*, *Fblthp, the Lost*,
    /// *Retrieve the Esper*). False for spell copies (`CR 707.10`) and uncast
    /// objects. Appended to preserve replay identities.
    SourceCastFromZone(crate::ZoneRef),
    /// "If this spell's mayhem cost was paid" (`CR 702.187b`; *Sandman's
    /// Quicksand*), asked of the source spell or the permanent it became on
    /// resolving from the stack while it remains on the battlefield. Appended
    /// to preserve replay identities.
    MayhemCostPaid,
    /// No earlier spell matching `filter` was cast by `you` earlier this turn
    /// (`Count$ThisTurnCast_<Filter> == 0`), excluding `this` spell itself
    /// when evaluated for a stack static ability (*Anhelo, the Painter*,
    /// *Ashad, the Lone Cyberman*, *Maelstrom Nexus*, *Peri Brown*, *The
    /// Fifteenth Doctor*, *The Twelfth Doctor*, *Wild-Magic Sorcerer*).
    /// Appended to preserve replay identities.
    FirstMatchingSpellThisTurn(&'static Filter),
    /// Mode `u8` was chosen as this permanent entered (`EnterModifier::ChooseMode`).
    ChosenMode(u8),
    /// The innermost enclosing [`crate::Effect::CaptureAffected`] / [`crate::Effect::CaptureMatching`]
    /// remembered at least `u32` objects.
    CapturedCountAtLeast(u32),
    /// At least one object remembered by the innermost enclosing capture satisfies `filter`.
    CapturedMatches(&'static Filter),
    /// The source spell (or the permanent it became on resolving) was cast for
    /// its foretell cost (`CR 702.143a`; *Haunting Voyage*). Appended to
    /// preserve replay identities.
    WasForetold,
    /// The source spell (or the permanent it became on resolving) was cast for
    /// its sneak cost (`CR 702.190a`; *The Last Ronin's Technique*). Appended
    /// to preserve replay identities.
    WasSneaked,
    /// At least one mana produced by a Treasure was spent to cast this spell
    /// or activate this ability (*Devour Intellect*, *Jetmir's Fixer*).
    /// Appended to preserve replay identities.
    TreasureManaWasSpent,
    /// At least one object remembered in the current resolution's subject
    /// context satisfies `filter` (*Hallowed Respite*). Appended to preserve
    /// replay identities.
    RememberedMatches(&'static Filter),
    /// At least one living opponent has life total less than or equal to the
    /// signed threshold (handles `<= 0` including negative life; *Heaven Sent*).
    /// Appended to preserve replay identities.
    OpponentLifeAtMost(i32),
    /// A player matching `who` declared an attacker attacking `you` (the
    /// controller) during the current turn (*Faramir, Prince of Ithilien*).
    /// Appended to preserve replay identities.
    PlayerAttackedYouThisTurn(crate::PlayerRel),
    /// The resolving controller is among the players remembered in the current
    /// resolution (e.g. tied for highest number on *Menacing Ogre*). Appended
    /// to preserve replay identities.
    YouAreRememberedPlayer,
    /// At least one opponent still in the game has zero cards in hand
    /// (*Avatar of Will*). Appended to preserve replay identities.
    OpponentHasNoCardsInHand,
    /// At least one player still in the game has life less than or equal to
    /// half their starting life total, rounded down (*Game Over*). Appended to
    /// preserve replay identities.
    AnyPlayerLifeAtMostHalfStarting,
    /// You control at least `u32` creatures that share a creature type
    /// (*Synchronized Eviction*). Appended to preserve replay identities.
    YouControlSharingCreatureType(u32),
    /// A player attacked you during their most recently completed turn
    /// (*Avenge*). Appended to preserve replay identities.
    PlayerAttackedYouLastTurn,
    /// It is currently night (`CR 730.2`). Appended to preserve replay identities.
    IsNight,
    /// It is currently day (`CR 730.2`). Appended to preserve replay identities.
    IsDay,
    /// Source permanent is on the battlefield and has the solved designation
    /// (`CR 720.3a`–`CR 720.3c`). Appended to preserve replay identities.
    IsSolved,
    /// Every battlefield permanent matching `Filter` shares at least one color
    /// (vacuously true when zero permanents match). Appended to preserve replay
    /// identities.
    AllMatchShareColor(&'static Filter),
    /// Compare live, signed life totals. A comparison requiring an opponent
    /// fails when there are no opponents in the game. Appended to preserve
    /// replay identities.
    LifeTotalCompare {
        /// Life total on the left of the comparison.
        left: LifeTotalOperand,
        /// Comparison to perform.
        op: AmountCmp,
        /// Life total on the right of the comparison.
        right: LifeTotalOperand,
    },
    /// There was an actual life loss on the previous turn that took place.
    /// With no previous turn the condition is false. Appended for replay stability.
    LifeLostLastTurn {
        /// Check for an opponent's loss instead of the controller's loss.
        by_opponent: bool,
    },
    /// At least one counter was put on a matching permanent this turn.
    /// Appended for replay stability.
    CountersPlacedThisTurn {
        /// A specific counter kind, or any kind when absent.
        kind: Option<crate::CounterKind>,
        /// Whether the ability controller must have put the counter there.
        by_you: bool,
        /// Which historical recipient counts.
        on: CounterPlacementSubject,
    },
    /// "Whenever ~ attacks for the first time each turn": this source was
    /// declared as an attacker (CR 508.1) exactly once this turn, as the
    /// object it is now (CR 400.7), so the declaration that triggered is its
    /// first. Part of the trigger event rather than an intervening `if`, so a
    /// card writes it inside [`Self::TriggerOnly`]: the ability still
    /// resolves after its source has left. Appended to preserve replay
    /// identities.
    SourceAttackingForTheFirstTimeThisTurn,
    /// "If it's the first combat phase of the turn": the combat phase now
    /// under way is the first one this turn has begun (CR 506.1; CR 500.8
    /// adds the others). Appended to preserve replay identities.
    FirstCombatPhaseOfTurn,
    /// A card bound to this delayed ability is still in exile (CR 603.4).
    RelatedCardStillExiled,
    // Lane "triggers", appended to preserve replay identities.
    /// A player the relation names has faced a dilemma this turn (CR 700.17):
    /// chosen one or more modes for a spell or ability.
    FacedDilemmaThisTurn(crate::PlayerRel),
    // Lane "triggers2", appended to preserve replay identities.
    /// The player the triggering creature attacked is what the
    /// [`DefenderIs`](crate::DefenderIs) says: "whenever a creature attacks one
    /// of your opponents, if that player is the monarch". The player is the one
    /// it was declared attacking, also once it has left combat (CR 508.5).
    AttackedPlayerIs(crate::DefenderIs),
    /// The player is what the other half says: "while you have the most life or
    /// are tied for most life". False when the relation names nobody, true when
    /// any player it names is.
    PlayerIs(crate::PlayerRel, crate::DefenderIs),
    /// "If this spell is the first spell you've cast this game": asked of a
    /// spell on the stack it is about that casting, and of a card about to be
    /// cast whether you have cast nothing yet. A copy that was not cast is no
    /// such spell (CR 707.10).
    FirstSpellOfGame,
    // --- lane "statics": append only at the end of this block ---
    /// Increment's intervening `if` (CR 702.191a): this permanent is a creature
    /// and more mana was spent to cast the triggering spell than its power or
    /// more than its toughness. Appended to preserve replay identities.
    EventManaSpentAboveStats,
    // --- end of the block of lane "statics" ---
    // Lane "effects", from here on.
    /// "If you've been attacked this step": during the combat phase now under
    /// way a creature was declared as an attacker attacking you (CR 508.6),
    /// not a planeswalker or a battle of yours. It stays true once that
    /// creature has left combat or the battlefield. A creature put onto the
    /// battlefield attacking was never declared (CR 508.4) and does not
    /// count.
    YouWereAttackedThisCombat,
    /// "If you control three or more lands with the same name as one
    /// another": at least this many permanents you control that match share
    /// one name. A nameless one shares none (CR 201.2a). Appended to
    /// preserve replay identities.
    ControlSameName(&'static Filter, u8),
    // Lane "effects2", 23.12.2026.
    /// The source is harnessed (CR 701.64b). "∞ — [ability]" means that a
    /// harnessed permanent has the ability (CR 702.186b), so on a trigger it
    /// stands inside [`Self::TriggerOnly`]: the ability resolves even if its
    /// source has left since.
    IsHarnessed,
    /// Such a player was dealt noncombat damage on the turn before this one.
    /// With no turn before this one it is false.
    NoncombatDamageLastTurn(crate::PlayerRel),
    // League cards.
    /// The color chosen earlier in this resolution ([`Effect::ChooseColor`](crate::Effect::ChooseColor)),
    /// or the one the source keeps, is this one.
    ChosenColorIs(baylee_core::color::Color),
}

/// Trigger conditions for triggered abilities.
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug, crate::Parts)]
#[part(Trigger)]
pub enum Trigger {
    /// A player discards a matching card with defined characteristics.
    Discarded {
        /// The discarding player, relative to this ability's controller.
        who: crate::PlayerRel,
        /// The discarded card's characteristics in hand (CR 701.9c).
        filter: &'static Filter,
    },
    /// An opponent's spell or ability causes this hand card to be discarded.
    /// Functions from the hand under CR 113.6k; `EventPlayer` is that opponent.
    DiscardedThisByOpponent,
    /// This permanent is turned face up (not transformed or entering).
    TurnedFaceUp,
    /// "Whenever this creature transforms into [this face]" (CR 701.27f):
    /// printed on the face the permanent turns *to*, and read off the face
    /// it shows right after the transform — which is how Huntmaster of the
    /// Fells' front and Ravager of the Fells' back each hear only their own
    /// half of the flip.
    TransformsIntoThis,
    /// "When you unlock this door" (CR 709.5h), printed on half `n` of a
    /// Room: 0 the left, 1 the right. It hears the permanent being given
    /// that half's unlocked designation, however it was given: as the Room
    /// enters cast as that half (CR 709.5d), or later, when its controller
    /// pays the half's mana cost (CR 709.5e).
    UnlockThisDoor(u8),
    /// An object matching the filter enters the battlefield.
    EntersBattlefield(&'static Filter),
    /// This permanent enters from the specified absolute zone.
    EnteredThisFrom(crate::ZoneRef),
    /// An object matching the filter leaves the battlefield.
    LeavesBattlefield(&'static Filter),
    /// An object matching the filter dies (battlefield → graveyard).
    Dies(&'static Filter),
    /// A matching permanent died through an operation other than sacrifice.
    DiesNotSacrificed(&'static Filter),
    /// An object matching the filter dies after this source dealt damage to
    /// it this turn. Both objects retain their zone-change identities; the
    /// filter and the source's ability are read immediately before death.
    DiesAfterDamageByThis(&'static Filter),
    /// A spell matching the filter is cast.
    SpellCast(&'static Filter),
    /// A matching spell was cast using mana produced by this exact source.
    /// This is an ordinary permanent trigger, not a delayed mana rider.
    SpellCastUsingSourceMana(&'static Filter),
    /// Magecraft: a spell is cast or a spell copy is created (CR 707.10).
    SpellCastOrCopied(&'static Filter),
    /// This spell was cast using at least one actual mana of this type.
    /// The historical payment cannot change after the cast (CR 603.4).
    CastThisWithMana(crate::ManaColor),
    /// The source becomes the target of a spell or ability (ward,
    /// Phantasmal Image).
    BecomesTarget,
    /// Enchanted permanent becomes the target of a spell or ability; the
    /// controller of that spell or ability is recorded as `EventPlayer`
    /// (Fractured Loyalty).
    EnchantedBecomesTarget,
    /// This permanent becomes a target of an opponent's spell or ability.
    /// Its implicit resolution subject is that stack object (ward).
    Ward,
    /// "Whenever you or a permanent you control becomes the target of a
    /// spell or ability an opponent controls" (Leovold, Emissary of Trest).
    ///
    /// It fires once **per target** that fits, not once per spell: a spell
    /// that targets you and one of your permanents triggers it twice, and so
    /// does one that targets two of your permanents (Leovold's Scryfall
    /// rulings). `filter` names the permanents that count, read against
    /// the controller of this ability; `you` is whether the controller
    /// counts as well.
    TargetedByOpponent {
        /// The permanents whose targeting fires this.
        filter: &'static Filter,
        /// Whether "you" — this ability's controller — counts too.
        you: bool,
    },
    /// A creature matching the filter is exiled from the battlefield
    /// (Soulherder).
    ExiledFromBattlefield(&'static Filter),
    /// A source matching the filter deals combat damage to a player
    /// (Sword of Hearth and Home: the equipped creature).
    DealsCombatDamageToPlayer(&'static Filter),
    /// A source matching the filter deals combat damage to **you**, the
    /// ability's controller — once for each such source (Contested War
    /// Zone: "whenever a creature deals combat damage to you"). The source
    /// is the event object.
    DealsCombatDamageToYou(&'static Filter),
    /// Once per damaged player and simultaneous combat-damage event.
    OneOrMoreDealCombatDamageToPlayer(&'static Filter),
    /// A source matching the filter deals combat damage to an **opponent**
    /// of the ability's controller (Questing Beast). The player dealt to
    /// and the amount ride on the trigger, for "that player" and "that
    /// much".
    DealsCombatDamageToOpponent(&'static Filter),
    /// A source matching the filter deals damage, combat or not, to an
    /// **opponent** of the ability's controller (Hypnotic Specter: "whenever
    /// this creature deals damage to an opponent, that player discards a
    /// card at random"). Once per damage event (CR 603.2c). The player dealt
    /// to and the amount ride on the trigger, as on
    /// [`Self::DealsCombatDamageToOpponent`].
    DealsDamageToOpponent(&'static Filter),
    /// A matching source deals positive damage to a player named by the relation.
    DealsDamageToPlayer {
        /// Source filter, evaluated with the triggering ability's controller.
        source: &'static Filter,
        /// Recipient relative to the triggering ability's controller.
        player: crate::PlayerRel,
    },
    /// A source matching the filter deals damage, combat or not, to any
    /// player or permanent (El-Hajjâj: "whenever this creature deals damage,
    /// you gain that much life"). Once per damage event, and once for a
    /// step's combat damage, whatever it was dealt to (CR 510.2, 603.2c);
    /// "that much" (`Amount::EventAmount`) is all of it.
    DealsDamage(&'static Filter),
    /// A permanent matching the filter is dealt damage (Fungusaur:
    /// "whenever this creature is dealt damage, put a +1/+1 counter on
    /// it"). All combat damage is dealt at once (CR 510.2), so a creature
    /// blocked by three is dealt damage in one event and this triggers once
    /// for it (CR 603.2c); every other damage event triggers it once.
    /// Damage that was prevented was not dealt, and triggers nothing
    /// (CR 603.2g).
    DealtDamage(&'static Filter),
    /// A permanent matching the filter is dealt combat damage (Pious Warrior:
    /// "whenever this creature is dealt combat damage, you gain that much
    /// life"). Fires once for a step's combat damage to that permanent
    /// (CR 510.2, 603.2c), with `Amount::EventAmount` carrying the step's
    /// total combat damage dealt to it.
    DealtCombatDamage(&'static Filter),
    /// A player the relation names is dealt damage (Living Artifact and
    /// Lich: "whenever you're dealt damage"). The player's sibling of
    /// [`Self::DealtDamage`], one event the same way: all combat damage in
    /// a step is dealt at once (CR 510.2), so two attackers unblocked are
    /// one event and trigger it once (CR 603.2c), and "that many" is the
    /// step's total to that player, not the first creature's share. Every
    /// other damage event triggers it once, for its own amount. Damage that
    /// was prevented was not dealt (CR 603.2g). The relation is asked of the
    /// state alone, as [`Self::TappedForMana`]'s is.
    PlayerDealtDamage(crate::effect::PlayerRel),
    /// A permanent matching the filter becomes tapped, for any reason:
    /// City of Brass's own (`Filter::This`), Lifetap's "a Forest an
    /// opponent controls", Psychic Venom's enchanted land. The permanent is
    /// the event's object, so `PlayerRel::ControllerOfEvent` is "that
    /// land's controller".
    BecomesTapped(&'static Filter),
    /// A matching permanent becomes untapped. The permanent is the event's
    /// object, so `PlayerRel::ControllerOfEvent` is "that permanent's controller".
    BecomesUntapped(&'static Filter),
    /// Positive combat damage from a matching source to a creature.
    /// The damaged creature is the event object.
    DealsCombatDamageToCreature(&'static Filter),
    /// A successfully completed activation; copies of abilities do not activate.
    AbilityActivated {
        /// Ability source, evaluated independently of who activates it.
        filter: &'static Filter,
        /// Activating player, not necessarily the source's controller.
        who: crate::PlayerRel,
        /// Whether the paid activation cost contains the tap symbol.
        tap_cost: Option<bool>,
        /// Restrict to mana or nonmana abilities, or accept either.
        mana_ability: Option<bool>,
    },
    /// One positive placement, optionally restricted to its first occurrence this turn.
    CountersPlaced {
        /// Receiving permanent.
        filter: &'static Filter,
        /// Kind placed.
        kind: crate::CounterKind,
        /// Player doing the placing, not necessarily the recipient's controller.
        by: crate::PlayerRel,
        /// Match only the first placement of this kind on this incarnation.
        first_this_turn: bool,
    },
    /// The count of a kind of counter on the source rises from below `n`
    /// to `n` or more — the window CR 715.2b writes out for a chapter
    /// symbol, asked of any kind.
    CountersReach {
        /// The kind counted.
        kind: crate::effect::CounterKind,
        /// The count that must be reached.
        n: u8,
    },
    /// "When [you remove / the] last [kind] counter [is removed] from this
    /// permanent" (Divine Intervention: `by: Some(PlayerRel::You)`; Vanishing,
    /// CR 702.63a: `by: None`, matching any player, effect, cost, or SBA).
    LastCounterRemoved {
        /// The kind removed.
        kind: crate::effect::CounterKind,
        /// Optional player relation restricting whose removal counts (`None`
        /// triggers regardless of who or what removed the last counter).
        by: Option<crate::effect::PlayerRel>,
    },
    /// A player casts their Nth spell this turn. Each player counts separately.
    /// The filter restricts whose spell qualifies, for example `ControlledByYou`.
    NthSpellCast {
        /// Which spell number.
        n: u8,
        /// The spell filter.
        filter: &'static Filter,
    },
    /// An instant cast after that player's first instant in the current turn.
    InstantCastAfterFirst {
        /// Which casting players are observed.
        who: crate::effect::PlayerRel,
    },
    /// A player draws a card.
    Draws(crate::effect::PlayerRel),
    /// "Whenever [a player] plays a land" (Fastbond): the special action of
    /// playing a land (CR 116.2a, 305.1), from whatever zone a permission
    /// allows, and never a land an effect puts onto the battlefield, which
    /// is not played. The relation names whose play: `You` for "you".
    PlaysLand(crate::effect::PlayerRel),
    /// The controller plays a land other than this permanent (not a land put into play).
    PlaysAnotherLand,
    /// "Whenever you tap [a permanent matching the filter] for mana"
    /// (Badgermole Cub): its controller activates a mana ability of it with
    /// {T} in the cost (CR 106.12), and that ability resolves and produces
    /// mana (CR 106.12a). Once per activation, however many colours it made.
    ///
    /// `by` is who tapped it: `You` for "whenever you tap", `EachPlayer` for
    /// "whenever a player taps a land" (Manabarbs) and for "whenever a
    /// Mountain is tapped for mana" (Gauntlet of Might), which names nobody,
    /// `EachOpponent` for "an opponent". The permanent is the event's
    /// object, so `PlayerRel::ControllerOfEvent` is "that player" and "its
    /// controller": only its controller can activate its abilities
    /// (CR 602.2).
    ///
    /// Without a target and with effects that add mana, the ability is
    /// itself a mana ability (CR 605.1b) and resolves at once, off the
    /// stack (CR 605.4a): "add an additional {G}" is in the pool before the
    /// player acts again.
    TappedForMana {
        /// Who tapped it.
        by: crate::effect::PlayerRel,
        /// What was tapped.
        filter: &'static Filter,
    },
    /// A player draws a card except the first one they draw in each of
    /// their draw steps (Orcish Bowmasters). A card drawn in their upkeep
    /// or on another player's turn is in none of their draw steps.
    /// Fires once per card drawn (CR 121.2).
    DrawsExceptFirst(crate::effect::PlayerRel),
    /// An object matching the filter attacks (Sun Titan).
    Attacks(&'static Filter),
    /// "Whenever one or more [creatures matching the filter] attack"
    /// (Raging River): once for a declaration of attackers that holds at
    /// least one, however many (CR 508.3a, 603.2c).
    OneOrMoreAttack(&'static Filter),
    /// Once when this controller declares at least this many creature attackers.
    AttackWithAtLeast(u8),
    /// "Whenever you attack with at least `n` creatures that [filter]" (Path
    /// of Mettle): once for a declaration of attackers in which at least `n`
    /// of this controller's attacking creatures match the filter as they are
    /// declared (CR 508.3a, 603.2c).
    AttackWithAtLeastMatching {
        /// How many.
        n: u8,
        /// What each of them must be.
        filter: &'static Filter,
    },
    /// This creature blocks a creature matching the filter (CR 509.3b) or
    /// becomes blocked by one (CR 509.3d): once for each such pair, each
    /// time a blocker is declared, so a creature blocked by two of them
    /// triggers twice. The filter describes the *other* creature, as it is
    /// when it blocks or is blocked (CR 509.3f), and that creature is the
    /// trigger's event object, [`TargetSpec::EventObject`](crate::TargetSpec)
    /// — Cockatrice's "whenever this creature blocks or becomes blocked by a
    /// non-Wall creature, destroy that creature at end of combat".
    BlocksOrBecomesBlockedBy(&'static Filter),
    /// This creature blocks or becomes blocked by one or more creatures
    /// matching the filter: triggers at most once per declare-blockers step
    /// even when multiple matching blockers are declared (Dwarven Soldier:
    /// "Whenever this creature blocks or becomes blocked by one or more Orcs").
    BlocksOrBecomesBlockedByOneOrMore(&'static Filter),
    /// The creature this source is attached to (enchanted or equipped
    /// creature) blocks a creature matching the filter or becomes blocked by
    /// one: the Aura's own trigger, not one granted to the creature, so its
    /// controller is the Aura's (CR 603.3a) and a creature that lost its
    /// abilities still has it fire. Once per pair, as
    /// [`Self::BlocksOrBecomesBlockedBy`]. The other creature is the event
    /// object; the attached creature, as it was then, is the trigger's
    /// subject, which `Effect::AtNextEndStepAboutSubject` names later
    /// (Infinite Authority's "the first creature").
    AttachedBlocksOrBecomesBlockedBy(&'static Filter),
    /// Rampage's "whenever this creature becomes blocked" (CR 702.23).
    /// Its effects carry N, so every separate instance triggers independently.
    Rampage,
    /// This creature becomes blocked by a creature matching the filter;
    /// once per matching blocker (CR 509.3d). The event object is the blocker.
    BecomesBlockedBy(&'static Filter),
    /// "Whenever this creature becomes blocked" (CR 509.3c): once, however
    /// many creatures block it. The event object is the first of them.
    BecomesBlocked,
    /// Whenever an attacking creature matching `filter` becomes blocked:
    /// once per attacker, however many creatures block it. The attacker,
    /// rather than a blocker, is the event object.
    ControlledBecomesBlocked(&'static Filter),
    /// "Whenever [a creature matching the filter] blocks" (Ydwen Efreet):
    /// once when it is declared as a blocker, however many attackers it
    /// blocks (CR 509.3a). The blocker is the trigger's event object.
    Blocks(&'static Filter),
    /// This creature blocks a matching creature, once for each blocked creature.
    /// The event object is that attacker; becoming blocked is not this event.
    BlocksCreature(&'static Filter),
    /// "Whenever [a creature matching the filter] attacks and isn't
    /// blocked" (Merchant Ship): once per attacker that is unblocked when
    /// the last defending player has declared blockers (CR 509.1h). The
    /// attacker is the trigger's event object.
    AttacksAndIsntBlocked(&'static Filter),
    /// A matching creature is the sole declared attacker (exalted).
    /// This is checked when attacking, not again when the trigger resolves.
    AttacksAlone(&'static Filter),
    /// The first noncreature spell cast by a player each turn (Esper
    /// Sentinel).
    FirstNoncreatureSpellCast(crate::effect::PlayerRel),
    /// The source entered the battlefield AND was evoked (cast for its
    /// evoke cost, CR 702.74).
    EntersBattlefieldEvoked,
    /// "When you cycle this card" — "when you discard this card to pay an
    /// activation cost of a cycling ability" (CR 702.29c). It triggers from
    /// the zone the card winds up in, which is a graveyard unless something
    /// replaced the discard. A cycling ability is the one
    /// [`AbilityDef::is_cycling`] reads; a card's other discard-this-card
    /// abilities (Trumpeting Carnosaur's damage, a channel ability) and a
    /// discard for any other reason are not cycling it.
    CycledThis,
    /// A step begins (whose turn: you/opponent/any).
    StepBegin {
        /// Which step.
        step: StepKind,
        /// Whose turn.
        whose: crate::effect::PlayerRel,
    },
    /// Beginning of a step of the opponent chosen as this permanent entered.
    StepBeginChosenOpponent {
        /// The step to observe.
        step: StepKind,
    },
    /// A state trigger (CR 603.8): "When you control no Islands, sacrifice
    /// this creature." It triggers whenever the condition holds, asked with
    /// the source as `this` and its controller as "you", and not again
    /// while the ability is waiting to go on the stack or is on it; once it
    /// has left the stack, a source still on the battlefield with the
    /// condition still true triggers again. No event matches it.
    State(&'static Condition),
    /// A creature linked by this exact rules acquisition leaves the battlefield.
    LinkedCreatureLeaves,
    /// A player searches a library (Wan Shi Tong, Librarian).
    SearchesLibrary(crate::effect::PlayerRel),
    /// A player draws their Nth card in a turn (Faerie Mastermind, Tamiyo, Inquisitive Student).
    NthCardDrawnInTurn {
        /// Which player's draws are observed.
        who: crate::effect::PlayerRel,
        /// Which draw number in the turn triggers it.
        n: u8,
    },
    /// A source matching the filter deals combat damage to a player or planeswalker (Psychic Frog).
    DealsCombatDamageToPlayerOrPlaneswalker(&'static Filter),
    /// A source matching the filter deals combat damage (Umezawa's Jitte).
    DealsCombatDamage(&'static Filter),
    /// A player gains life (Professor Dellian Fel).
    GainsLife(crate::effect::PlayerRel),
    /// The indicated player actually loses life, including paying life costs.
    LosesLife(crate::effect::PlayerRel),
    /// "Whenever this creature mutates" (Gemrazer, CR 702.140d).
    Mutates,
    /// The attached creature blocks or becomes blocked by one or more matching
    /// creatures: the source's own trigger, once when it blocks and once when
    /// it becomes blocked, not once for every opposing creature (CR 509.3a,
    /// 509.3c). Otherwise this follows [`Self::AttachedBlocksOrBecomesBlockedBy`].
    AttachedBlocksOrBecomesBlockedByOneOrMore(&'static Filter),
    /// Positive damage from a matching source to a matching permanent, combat
    /// or otherwise. The damaged permanent is the event object. Simultaneous
    /// combat damage triggers once per matching damaged permanent.
    DealsDamageToObject {
        /// The damage source, evaluated for the triggering ability's controller.
        source: &'static Filter,
        /// The damaged permanent, evaluated for the same controller.
        recipient: &'static Filter,
    },
    /// A matching permanent enters directly from a graveyard, or was cast from
    /// a graveyard before entering from the stack. The provenance belongs to
    /// the entering object; another object's graveyard cast does not count.
    EntersBattlefieldFromGraveyardOrCast(&'static Filter),
    /// A player cycles a matching card (CR 702.29a, 702.29f).
    Cycled {
        /// The player who cycled the card, relative to this ability's controller.
        by: crate::effect::PlayerRel,
        /// Filter on the cycled card.
        filter: &'static Filter,
    },
    /// One or more chapter numbers of a Saga (CR 715.2, CR 715.2c): triggers
    /// when the number of lore counters on this Saga moves from below a listed
    /// chapter number to at or above it (or equals it on the Saga's entry turn
    /// while this Saga has read ahead, CR 702.155a).
    Chapter(&'static [u8]),
    /// A permanent matching the filter phases in (CR 702.26c, CR 502.1 —
    /// Shimmering Efreet, Teferi's Imp, Warping Wurm).
    PhasesIn(&'static Filter),
    /// A permanent matching the filter phases out (CR 702.26b, CR 603.10b —
    /// Teferi's Imp; looks back in time immediately prior to phasing out).
    PhasesOut(&'static Filter),
    /// A permanent matching the filter phases out or leaves the battlefield
    /// (CR 702.26d, CR 603.10a, CR 603.10b — Ertai's Familiar).
    PhasesOutOrLeavesBattlefield(&'static Filter),
    /// A player flips a coin (CR 705.2): `outcome: None` triggers on any coin
    /// flip by `who`, `Some(true)` on a won flip, and `Some(false)` on a lost
    /// flip. Sets `EventPlayer` to the flipping player.
    CoinFlipped {
        /// Which player(s)' coin flips count.
        who: crate::effect::PlayerRel,
        /// Optional win (`true`) or loss (`false`) filter.
        outcome: Option<bool>,
    },
    /// A player rolls a die (CR 706.2): `min_result: None` triggers on any
    /// non-ignored die roll by `who`; `Some(n)` triggers when the result is at
    /// least `n`. Sets `EventPlayer` to the rolling player and `EventAmount`
    /// to the die result.
    DieRolled {
        /// Which player(s)' die rolls count.
        who: crate::effect::PlayerRel,
        /// Optional inclusive minimum natural die result.
        min_result: Option<u8>,
    },
    /// A permanent matching the filter becomes exerted (CR 701.43a–d), whether
    /// by [`crate::CostPart::ExertSelf`] or [`Effect::ExertSource`]. Sets
    /// `EventObject` to the exerted permanent and `EventPlayer` to the player
    /// who exerted it. Appended to preserve replay identities.
    Exerted(&'static Filter),
    /// One or more objects matching `filter` change zones simultaneously or in
    /// one action batch (`"Whenever one or more [filter] [enter / leave your
    /// graveyard / die / are put into a library]..."`, CR 603.2c, CR 603.10a):
    /// fires once per batch in which at least one matching object moves from
    /// `origin` (any zone when `None`) to `destination` (any zone when `None`),
    /// excluding this ability's source when `exclude_self` is `true`. Binds
    /// `Amount::EventAmount` to the matched batch count and `EventObject` to the
    /// first matching object. Appended to preserve replay identities.
    ChangesZoneAll {
        /// Optional required origin zone.
        origin: Option<crate::ZoneRef>,
        /// Optional required destination zone.
        destination: Option<crate::ZoneRef>,
        /// Filter each counted moving object must match.
        filter: &'static Filter,
        /// Whether this ability's own source is excluded ("one or more other").
        exclude_self: bool,
    },
    /// A player matching `who` sacrifices a permanent matching `filter` via a
    /// cost, effect, or Saga completion SBA (CR 701.21a, CR 715.4, CR 603.10a;
    /// distinct from destruction, lethal damage, zero toughness, and the legend
    /// rule). Looks back to pre-sacrifice battlefield characteristics and binds
    /// `EventPlayer` to the sacrificing player and `EventObject` to the
    /// sacrificed object. Appended to preserve replay identities.
    Sacrificed {
        /// Which player(s)' sacrifices trigger this ability.
        who: crate::effect::PlayerRel,
        /// Pre-sacrifice permanent filter.
        filter: &'static Filter,
    },
    /// One or more creatures are declared as attackers attacking a player
    /// matching `PlayerRel` (`"Whenever [you / enchanted player / a player] is
    /// attacked"`, CR 508.3b): fires once per attacked matching player per
    /// declare-attackers step, binding `EventPlayer` to the attacking player and
    /// `EventAmount` to the number of creatures declared attacking that player.
    /// Appended to preserve replay identities.
    PlayerAttacked(crate::effect::PlayerRel),
    /// A player matching `who` casts a spell matching `spell` that targets at
    /// least one permanent matching `target` and/or `you` (`targets_you`),
    /// firing at most once per cast (CR 207.2c heroic, CR 601.2h, CR 603.2c).
    /// When `only` is `true`, the spell must have exactly one distinct target in
    /// total across object and player targets (Zada, Hedron Grinder; Beamsplitter
    /// Mage). Sets `EventObject` to the cast spell and `EventPlayer` to the
    /// caster. Appended to preserve replay identities.
    SpellCastTargeting {
        /// Which casting players count.
        who: crate::effect::PlayerRel,
        /// Filter the cast spell must match (`&Filter::Any` for any spell).
        spell: &'static Filter,
        /// Optional filter a targeted permanent on the battlefield must match
        /// (`Some(&Filter::This)` for heroic, CR 109.2).
        target: Option<&'static Filter>,
        /// Whether targeting the ability's controller satisfies the trigger.
        targets_you: bool,
        /// Whether the spell must have only that single distinct target in total.
        only: bool,
    },
    /// An attacking creature matching the filter enlists a creature by paying an
    /// enlist tap cost as it attacks (CR 702.154a–d). Sets `EventObject` to the
    /// enlisted creature and `EventPlayer` to the attacking player. Appended to
    /// preserve replay identities.
    Enlisted(&'static Filter),
    /// A card becomes plotted by a player matching `who` (`"Whenever [you / a
    /// player] plot(s) a card"` or `"Whenever a card becomes plotted"`,
    /// CR 702.170a–e), binding `EventPlayer` to that player and `EventObject`
    /// to the plotted card in exile. Appended to preserve replay identities.
    Plotted {
        /// Which player(s) plotting the card trigger this ability.
        who: crate::effect::PlayerRel,
        /// Filter matched against the exiled plotted card.
        filter: &'static Filter,
    },
    /// A player matching the relation gives a gift ("Whenever [you / an
    /// opponent / a player] give(s) a gift", CR 702.174c), firing when an
    /// instant or sorcery spell whose gift cost was paid resolves or when a
    /// permanent's gift triggered ability resolves, binding `EventPlayer` to
    /// the gift recipient. Appended to preserve replay identities.
    GaveGift(crate::effect::PlayerRel),
    /// A creature matching `exploiter` exploits a creature matching `exploited`
    /// (`"When [this creature / a creature you control] exploits a creature"`,
    /// CR 702.110b, CR 603.10a), looking back to pre-sacrifice characteristics
    /// (including when a creature exploits itself) and binding `EventObject` to
    /// the exploited creature and `EventPlayer` to the sacrificing player.
    /// Appended to preserve replay identities.
    Exploited {
        /// Filter matched against the exploiting creature (`&Filter::This` for self).
        exploiter: &'static Filter,
        /// Filter matched against the sacrificed exploited creature (`&Filter::Any` for any).
        exploited: &'static Filter,
    },
    /// A player matching `who` casts a spell matching `filter` for its warp
    /// cost ("Whenever you warp a card…", CR 702.185a–c), binding `EventPlayer`
    /// to the caster and `EventObject` to the warped spell. Appended to
    /// preserve replay identities.
    SpellWarped {
        /// Which casting players count.
        who: crate::effect::PlayerRel,
        /// Filter matched against the warped spell on the stack.
        filter: &'static Filter,
    },
    /// A player matching `who` scries one or more cards ("Whenever [you / an
    /// opponent / a player] scries", CR 701.22a–d; scrying 0 emits no event per
    /// CR 701.22b), binding `EventPlayer` to that player and `Amount::EventAmount`
    /// to the scry count. Appended to preserve replay identities.
    Scried {
        /// Which player(s) scrying trigger this ability.
        who: crate::effect::PlayerRel,
    },
    /// Source permanent becomes monstrous ("When ~ becomes monstrous",
    /// CR 701.37a–c), binding `Amount::EventAmount` to the monstrosity `N` / `X`
    /// count (`CR 701.37c`). Appended to preserve replay identities.
    BecomesMonstrous,
    /// The Ring tempts a player matching `who` ("Whenever the Ring tempts you",
    /// CR 701.54d), firing even if that player controlled no creatures to choose
    /// as Ring-bearer, binding `EventPlayer` to that player, `EventObject` to
    /// the chosen Ring-bearer (if any), and `EventAmount` to that player's total
    /// Ring temptations. Appended to preserve replay identities.
    RingTemptsYou {
        /// Which player(s) being tempted trigger this ability.
        who: crate::effect::PlayerRel,
    },
    /// A player matching `who` firebends ("Whenever you firebend", CR 702.189b),
    /// firing whenever a firebending ability controlled by that player resolves,
    /// binding `EventPlayer` to that player, `EventObject` to the firebending
    /// source, and `EventAmount` to the `{R}` mana added. Appended to preserve
    /// replay identities.
    Firebends(crate::effect::PlayerRel),
    /// A player matching `who` commits a crime by casting a spell, activating
    /// an ability, or putting a triggered ability on the stack that targets at
    /// least one opponent, permanent/spell/ability an opponent controls, or
    /// card in an opponent's graveyard (CR 700.13), optionally restricted to
    /// once each turn. Binds `EventPlayer` to the player who committed the
    /// crime. Appended to preserve replay identities.
    CommittedCrime {
        /// Which player(s) committing a crime trigger this ability.
        who: crate::effect::PlayerRel,
        /// Whether this ability triggers at most once each turn.
        once_per_turn: bool,
    },
    /// A player matching `who` expends `threshold` — i.e., casts a spell whose
    /// mana spent moves that player's cumulative mana spent to cast spells this
    /// turn from below `threshold` to at least `threshold` (CR 700.14). Binds
    /// `EventPlayer` to that player and `EventAmount` to the new cumulative
    /// total. Appended to preserve replay identities.
    Expended {
        /// Which player(s) expending mana trigger this ability.
        who: crate::effect::PlayerRel,
        /// Cumulative spell-mana threshold reached (`4` for `Expend 4`).
        threshold: u32,
    },
    /// A player matching `who` clashes (`won_only: false`) or wins a clash
    /// (`won_only: true`, CR 701.30a–d). Binds `EventPlayer` to that clashing
    /// player. Appended to preserve replay identities.
    Clashed {
        /// Which clashing player(s) trigger this ability.
        who: crate::effect::PlayerRel,
        /// Whether only winning a clash triggers this ability.
        won_only: bool,
    },
    /// "When this Class becomes level N." The new level's triggered ability
    /// can choose its own targets after the level ability has resolved.
    /// Appended to preserve replay identities.
    ClassLevelGained(u8),
    /// One or more attackers matching `attackers` are declared attacking a
    /// single defender matching `attacked` (`CR 508.3`, `AttackersDeclaredOneTarget`),
    /// firing once per qualifying attacked defender. When `exact_count` is `Some(n)`,
    /// requires that exactly `n` total creatures were declared attacking that
    /// defender (e.g. `Some(1)` for "attacks a player alone" / "no other creatures
    /// are attacking that player"). Binds `EventPlayer` to the attacked player (or
    /// attacked planeswalker/battle's defending player/controller), `EventObject`
    /// to the first matching attacker, `EventAmount` to the count of matching
    /// attackers toward that defender, and `SubjectContext::found` to all matching
    /// attackers toward that defender. Appended to preserve replay identities.
    AttackersDeclaredAtTarget {
        /// Filter matched against each attacking creature declared at that defender.
        attackers: &'static Filter,
        /// Which kind of defender must be attacked.
        attacked: AttackedTargetKind,
        /// Optional exact total attacker count declared attacking that defender.
        exact_count: Option<u8>,
    },
    /// Day becomes night or night becomes day (`CR 730.2`, `CR 732.1a`;
    /// *Brimstone Vandal*, *The Celestus*, *Celestus Sanctifier*, *Firmament
    /// Sage*, *Gavony Dawnguard*, *Vadrik, Astral Archmage*). Does not fire
    /// when the game first becomes day or night from neither designation.
    /// Appended to preserve replay identities.
    DayNightChanges,
    /// One or more cards matching `filter` are discarded (`CR 603.2c`,
    /// `CR 701.9a`; Forge `T: Mode$ DiscardedAll`: *Captain Howler*, *Rielle,
    /// the Everwise*, *Toluz, Clever Conductor*, *Tinybones, Pocket Nuisance*,
    /// *Hostile Investigator*, *Veronica, Dissident Scribe*).
    ///
    /// - When `per_player` is `true`, fires once per discarding player matching
    ///   `who` in a simultaneous discard batch; when `false` ("Whenever one or
    ///   more players discard one or more cards"), fires once for the whole
    ///   batch across all matching players.
    /// - When `first_this_turn` is `true`, fires only if no earlier discard run
    ///   this turn already included a matching discard by that player (or by any
    ///   matching player when `!per_player`).
    /// - Binds `EventPlayer` to the discarding player, `EventAmount` to the
    ///   count of matching cards discarded in that batch, and
    ///   `SubjectContext::found` to the post-discard graveyard incarnations of
    ///   those cards. Appended to preserve replay identities.
    OneOrMoreCardsDiscarded {
        /// Which discarding player(s) qualify.
        who: crate::effect::PlayerRel,
        /// Card filter evaluated on the discarded card (must be known when not `Filter::Any`).
        filter: &'static Filter,
        /// Restrict to the first matching discard batch this turn.
        first_this_turn: bool,
        /// `true` for per-player ("Whenever you / a player discards one or more…"),
        /// `false` for whole-table ("Whenever one or more players discard one or more…").
        per_player: bool,
    },
    /// "Whenever a [filter] is turned face up" (CR 701.34 / CR 708.8).
    TurnedFaceUpMatching(&'static Filter),
    /// Once per combat when `attacker` declares one or more attackers
    /// attacking `attacked` (*Cunning Rhetoric*, *Ever-Watching Threshold*;
    /// CR 508.1m, CR 508.3c). Binds `EventPlayer` to the attacking player.
    /// Appended to preserve replay identities.
    AttackersDeclaredAgainst {
        /// Which attacking player(s) qualify.
        attacker: crate::effect::PlayerRel,
        /// What defender kind must be attacked by at least one declared attacker.
        attacked: AttackedTargetKind,
    },
    /// A player matching `who` activates a loyalty ability (`CR 606.2`) of a
    /// permanent matching `filter` (*Elspeth's Talent*, *Rowan's Talent*).
    /// Binds `EventObject` to the planeswalker, `EventPlayer` to the activator,
    /// and `EventAbility` to the activated loyalty ability on the stack.
    /// Appended to preserve replay identities.
    LoyaltyAbilityActivated {
        /// Filter matched against the source permanent of the loyalty ability.
        filter: &'static Filter,
        /// Which activating player(s) qualify.
        who: crate::effect::PlayerRel,
    },
    /// "Whenever a [filter] card leaves your graveyard" (*Murktide Regent*:
    /// `Filter::And(&[Filter::INSTANT_OR_SORCERY, Filter::OwnedByYou])`),
    /// once for each card, wherever it goes: cast from there, returned,
    /// exiled to pay a cost. A card is always in its owner's graveyard
    /// (CR 400.3), so "your" is ownership, said in the filter. Collected
    /// from the battlefield like any other trigger, so a permanent spell
    /// whose own cost exiles the cards (delve) does not see them leave.
    /// Appended to preserve replay identities.
    LeavesGraveyard(&'static Filter),
    /// One or more dice are rolled by `who` in a single roll instruction
    /// (`"Whenever [who] rolls one or more dice"`, `CR 706.5`; *Barbarian Class*,
    /// *Brazen Dwarf*, *Farideh, Devil's Chosen*, *Feywild Trickster*, *Vexing
    /// Puzzlebox*, *Vrondiss, Rage of Ancients*, *Wyll, Blade of Frontiers*).
    /// Fires once per roll batch keeping at least one die, setting `EventPlayer`
    /// to the roller and `EventAmount` to the highest kept die result when
    /// `capture_max` is `true` (*Farideh, Devil's Chosen*), or to the total
    /// batch result (`CR 706.2`) when `capture_max` is `false` (*Vexing
    /// Puzzlebox*). Appended to preserve replay identities.
    DiceRolledOnce {
        /// Which player(s)' dice rolls trigger this ability.
        who: crate::effect::PlayerRel,
        /// Whether `EventAmount` records the highest kept die result (`true`)
        /// rather than the batch sum (`false`).
        capture_max: bool,
    },
    /// A non-ignored die rolled by `who` produces a result in `min..=max`
    /// (`CR 706.2`, `CR 706.5`; *Atomwheel Acrobats*, *Chicken à la King*,
    /// *Critical Hit*), optionally restricted to a `sides`-sided die and/or
    /// the unmodified natural roll (`natural_only`). Sets `EventPlayer` to the
    /// roller and `EventAmount` to the die result. Appended to preserve replay
    /// identities.
    DieRolledInRange {
        /// Which player(s)' die rolls count.
        who: crate::effect::PlayerRel,
        /// Inclusive minimum result.
        min: u8,
        /// Inclusive maximum result.
        max: u8,
        /// Optional required die face count (`Some(6)` for a six-sided die).
        sides: Option<u8>,
        /// Whether `min..=max` checks the unmodified natural roll (`CR 706.2`).
        natural_only: bool,
    },
    /// A non-ignored die rolled by `who` lands on its highest natural face
    /// (`natural == sides`, `CR 706.2`; *Netherese Puzzle-Ward*). Sets
    /// `EventPlayer` to the roller and `EventAmount` to the natural result.
    /// Appended to preserve replay identities.
    DieRolledHighestNatural {
        /// Which player(s)' die rolls count.
        who: crate::effect::PlayerRel,
    },
    /// A permanent matching the filter dies or is exiled from the battlefield
    /// (`CR 603.10a`; *Psychomancer*, *Shard of the Void Dragon*, *Syr Vondam,
    /// Sunstar Exemplar*, *Slagstone Refinery*, *Kaya's Ghostform*). Looks back
    /// in time at last-known characteristics and counters. Appended to preserve
    /// replay identities.
    DiesOrExiled(&'static Filter),
    /// A player matching `who` fully unlocks a Room permanent on the
    /// battlefield (`CR 709.5i`; Eerie `CR 207.2c`), binding `EventPlayer` to
    /// that player and `EventObject` to the Room. Appended to preserve replay
    /// identities.
    RoomFullyUnlocked {
        /// Which player(s) fully unlocking a Room trigger this ability.
        who: crate::effect::PlayerRel,
    },
    /// A player matching `who` surveils one or more cards (`CR 701.25a–d`),
    /// optionally restricted to that player's first surveil each turn, binding
    /// `EventPlayer` to that player and `EventAmount` to the surveil count.
    /// Appended to preserve replay identities.
    Surveilled {
        /// Which player(s) surveilling trigger this ability.
        who: crate::effect::PlayerRel,
        /// Whether only that player's first surveil each turn triggers this.
        first_this_turn: bool,
    },
    /// A matching permanent (and/or `you` / `any_player`) becomes the target of
    /// a spell or ability matching `source` and `source_controller` (CR 603.2).
    /// Appended to preserve replay identities.
    BecomesTargetEx {
        /// Permanent target filter (`None` for player-only targeting).
        target: Option<&'static Filter>,
        /// Also matches when the trigger's controller (`you`) becomes a target.
        you: bool,
        /// Also matches when any player becomes a target.
        any_player: bool,
        /// Which stack objects count as the targeting source.
        source: TargetSourceKind,
        /// Who must control the targeting spell or ability (`None` = any player).
        source_controller: Option<crate::effect::PlayerRel>,
        /// Only the first time each turn the targeted permanent becomes the target
        /// of a matching spell or ability (Valiant / `FirstTime$ True`).
        first_time_each_turn: bool,
    },
    /// "Whenever you reveal a [filter] card this way", where the way is this
    /// permanent's own [`crate::Modifier::RevealsFirstDrawOnOwnTurns`]: the
    /// revealed card matches the filter (`EventObject` is the card,
    /// `EventPlayer` the player who drew it). Appended to preserve replay
    /// identities.
    DrawRevealed(&'static Filter),
    /// A player searches their own library (CR 701.23).
    SearchesOwnLibrary(crate::effect::PlayerRel),
    /// A matching source deals positive **noncombat** damage to a player the
    /// relation names, once per damage event (CR 603.2c): "whenever a source
    /// you control deals noncombat damage to an opponent" (*Chandra's
    /// Incinerator*), and with `Filter::Any` "whenever an opponent is dealt
    /// noncombat damage" (*Chandra's Spitfire*). Only attackers and blockers in
    /// the combat damage step deal combat damage (CR 120.2a); what a spell or
    /// ability deals is noncombat damage, during combat too (CR 120.2b). The
    /// source, the player and the amount ride on the trigger as on
    /// [`Self::DealsDamageToPlayer`], whose noncombat half this is. Appended
    /// to preserve replay identities.
    DealsNoncombatDamageToPlayer {
        /// Source filter, evaluated with the triggering ability's controller.
        source: &'static Filter,
        /// Recipient relative to the triggering ability's controller.
        player: crate::PlayerRel,
    },
    /// A player the relation names is dealt noncombat damage, whatever dealt
    /// it (*Wildfire Elemental*): the noncombat half of
    /// [`Self::PlayerDealtDamage`], once for every such damage event and for
    /// its own amount. Appended to preserve replay identities.
    PlayerDealtNoncombatDamage(crate::effect::PlayerRel),
    /// A source matching the filter deals combat damage to a player or
    /// battle (*Deeproot Wayfinder*): the battle's sibling of
    /// [`Self::DealsCombatDamageToPlayerOrPlaneswalker`]. Appended to
    /// preserve replay identities.
    DealsCombatDamageToPlayerOrBattle(&'static Filter),
    /// "Whenever a [filter] card is put into a graveyard from anywhere"
    /// (`origin: None`; *Vulturous Zombie*, *Compost*) or from one zone, once
    /// for each card. A token is not a card and is not seen, unless the
    /// filter is [`Filter::This`]: a token that is a copy of the card has the
    /// ability itself and triggers before it ceases to exist (CR 111.7).
    ///
    /// Never a leaves-the-battlefield ability, "even if an object is put into
    /// that zone from the battlefield" (CR 603.6c): the card is read as it is
    /// in the graveyard, and the source is asked as it is right after the
    /// event (CR 603.10). A permanent destroyed together with the card does
    /// not see it, and a card whose ability works in the graveyard sees the
    /// cards put there together with it. "When this is put into a graveyard
    /// from anywhere" (*Serra Avatar*) is
    /// `PutIntoGraveyard { origin: None, filter: &Filter::This }` with
    /// `zone = TriggerZone::Graveyard` (CR 113.6k).
    ///
    /// Whose graveyard it is says the filter: a card is always in its owner's
    /// (CR 400.3). `EventObject` is the card in the graveyard. Appended to
    /// preserve replay identities.
    PutIntoGraveyard {
        /// The zone it comes from, any when `None`.
        origin: Option<crate::ZoneRef>,
        /// What the card in the graveyard must match.
        filter: &'static Filter,
    },
    // Lane filters.
    /// "Whenever [it] becomes tapped to pay a teamwork cost"
    /// (`CostPart::Teamwork`): once for each creature tapped that way that
    /// matches.
    TappedForTeamwork(&'static Filter),
    /// "Whenever you attack with exactly N creatures": once for the
    /// declaration (CR 508.1a), with those creatures as its found objects.
    AttackWithExactly(u8),
    // --- lane "values" ---
    /// [`Self::OneOrMoreDealCombatDamageToPlayer`] for an ability that goes
    /// on about "each of those creatures" or "one of them" (Heroes in a Half
    /// Shell): the same event, with every matching source that dealt that
    /// player combat damage in it bound as the found objects
    /// (`Effect::RepeatEachObject { only_found: true, .. }`), each as the
    /// incarnation it was. `EventObject` is the first of them, `EventPlayer`
    /// the player. Appended to preserve replay identities.
    GroupDealsCombatDamageToPlayer(&'static Filter),
    /// [`Self::DealtDamage`], "for the first time each turn" (Hercules,
    /// Olympian Hero): not when that permanent was already dealt damage this
    /// turn, whether or not this ability existed then (CR 603.2). Damage
    /// dealt to it at once is one time. Appended to preserve replay
    /// identities.
    DealtDamageFirstTimeEachTurn(&'static Filter),
    /// [`Self::GainsLife`] or [`Self::LosesLife`], "for the first time each
    /// turn" (Deathless Knight): not when that player already did this turn,
    /// whether or not this ability existed then (CR 603.2). Each source of
    /// lifelink is an event of its own (CR 119.9), so of two at once only one
    /// is the first. Appended to preserve replay identities.
    LifeFirstTimeEachTurn {
        /// Whose life it is.
        who: crate::effect::PlayerRel,
        /// Lost instead of gained.
        loses: bool,
    },
    // --- end of lane "values" ---
    // Lane "triggers", appended to preserve replay identities.
    /// A player or permanent does what a [`KeywordAction`] names: "whenever
    /// you face a dilemma", "whenever a creature you control connives".
    /// `who` is the player who does it, for a permanent its controller at
    /// that time, and `filter` what the permanent must be; an action of a
    /// player alone has [`Filter::Any`]. `EventPlayer` is the player,
    /// `EventObject` the permanent.
    Performs {
        /// What is done.
        action: KeywordAction,
        /// Whose doing counts.
        who: crate::PlayerRel,
        /// What the permanent that does it must match.
        filter: &'static Filter,
    },
    /// "Whenever [by] puts one or more counters on a [filter]": once for
    /// each such permanent, however many counters of however many kinds one
    /// instruction puts on it. Counters a permanent enters with are put on it
    /// (CR 122.6). `EventObject` is the permanent, `EventAmount` the number of
    /// counters.
    CountersPut {
        /// Who puts them.
        by: crate::PlayerRel,
        /// What receives them.
        filter: &'static Filter,
    },
    /// Damage that sources matching `source` deal at one time: all combat
    /// damage of a step (CR 510.2), or all the damage one instruction deals
    /// (CR 120.3). [`OncePer`] says how often it triggers for it: "whenever
    /// one or more Heroes you control deal damage to a player" once for each
    /// player, "whenever one or more opponents are dealt noncombat damage"
    /// once however many are, "whenever a source you control deals noncombat
    /// damage to one or more opponents" once for each source.
    ///
    /// `EventAmount` is all the damage the trigger is about, the sources are
    /// the found objects, `EventPlayer` is the player dealt it, and
    /// `EventObject` the permanent dealt it, or with [`OncePer::Source`] the
    /// source.
    DamageAtOnce {
        /// What has to deal it.
        source: &'static Filter,
        /// Who or what has to be dealt it.
        to: DealtTo,
        /// Only combat damage, only noncombat damage, or either.
        combat: Option<bool>,
        /// How often it triggers for damage dealt at one time.
        once: OncePer,
    },
    // Lane "triggers2", appended to preserve replay identities.
    /// One ability with more than one trigger event: "whenever you scry or
    /// surveil". It triggers for each of them, and what the ability says of
    /// itself ("this ability triggers only once each turn") counts them
    /// together. An alternative that looks back in time (CR 603.10a) or
    /// triggers from the stack has no place here: such a sentence is two
    /// abilities unless something counts both.
    AnyOf(&'static [Trigger]),
    /// "This ability triggers only once": never again for this permanent,
    /// whatever became of the ability (CR 400.7 starts a new one).
    OnlyOnce(&'static Trigger),
    /// "When you discard this card", whoever made you: the sibling of
    /// [`Self::DiscardedThisByOpponent`] that asks for no cause.
    DiscardedThis,
    /// A permanent matching the filter goes from the battlefield to one of
    /// these zones: "is returned to its owner's hand" (`&[Hand]`), "leaves
    /// the battlefield without dying" (every zone but a graveyard). It looks
    /// back in time (CR 603.10a) and triggers once for each permanent.
    LeavesBattlefieldTo {
        /// Where it goes.
        to: &'static [crate::ZoneRef],
        /// What the permanent was.
        filter: &'static Filter,
    },
    /// "Whenever one or more [filter] become tapped": once for permanents
    /// tapped at one time, as attackers are declared, a cost is paid or one
    /// instruction taps them (CR 603.2c, 603.2e). A permanent that enters
    /// tapped does not become tapped.
    OneOrMoreBecomeTapped(&'static Filter),
    /// "Whenever you put one or more +1/+1 counters on one or more other
    /// Heroes you control": once for all the counters of the kind that one
    /// instruction puts on such permanents, those they enter with included
    /// (CR 122.6). `EventAmount` is how many they are together.
    CountersPutTogether {
        /// Which counters.
        kind: crate::CounterKind,
        /// Who puts them.
        by: crate::PlayerRel,
        /// What receives them.
        filter: &'static Filter,
    },
    // Lane mixed2.
    /// "Whenever you attack with creatures with total power [n] or greater for
    /// the first time each turn" (*Desert Were-Worm*): once for the declaration
    /// of attackers (CR 508.3a) whose creatures of this controller have that
    /// total power as they attack, when none earlier this turn had.
    FirstAttackWithTotalPower(u32),
    /// "When you cast that spell, if another player spent mana to cast it"
    /// (assist, CR 702.132a; *Yume, Chronicler of Valor*): a matching spell was
    /// cast that another player than its caster spent mana on. That player is
    /// the trigger's event player.
    SpellCastWithHelp(&'static Filter),
    // End of lane mixed2.
    // --- lane "values", bundle 3 ---
    /// [`Self::TappedForMana`] of one type of mana: "whenever you tap a
    /// permanent for {C}" (Forsaken Monument), "whenever a basic land is
    /// tapped for mana of the chosen color" (Gauntlet of Power). Once per
    /// activation that produced some of it, whatever else it produced
    /// (CR 106.12a). Appended to preserve replay identities.
    TappedForManaOf {
        /// Who tapped it.
        by: crate::effect::PlayerRel,
        /// What was tapped.
        filter: &'static Filter,
        /// The mana it must have produced.
        mana: TappedMana,
    },
    /// "Whenever this Equipment becomes attached to a creature", "whenever an
    /// Aura becomes attached to this": it moves onto that permanent or enters
    /// attached to it; staying where it is is nothing (CR 701.3b).
    /// `EventObject` is the permanent it is now attached to. Appended to
    /// preserve replay identities.
    BecomesAttached {
        /// What becomes attached.
        what: &'static Filter,
        /// What it becomes attached to.
        to: &'static Filter,
    },
    // --- end of lane "values", bundle 3 ---
    // --- lane "newsets" ---
    /// "Whenever a source you control deals damage, if at least one permanent
    /// or player was dealt exactly 2 of that damage": once for each source and
    /// damage event (CR 603.2c), to however many it was dealt and however many
    /// of them were dealt exactly `amount`. The damage of a combat damage step
    /// is one event (CR 510.2), and so is what one instruction deals; two
    /// instructions that follow each other with nothing in between read as one.
    /// The source is the event object, `EventAmount` is `amount`.
    DealsDamageOfExactly {
        /// What the source of the damage must match, for this ability's
        /// controller.
        source: &'static Filter,
        /// What one permanent or player was dealt.
        amount: u32,
    },
    // Lane "effects2", 22.12.2026.
    /// "Whenever [a permanent] becomes tapped, if it's the first time that
    /// permanent has become tapped this turn". A permanent that entered
    /// tapped has not become tapped (CR 701.26a).
    BecomesTappedFirstTimeEachTurn(&'static Filter),
    /// "Whenever a spell or ability [`by`] controls causes one or more cards to
    /// be exiled from [`whose`] library" (*The Madcap Jester*): once for each
    /// player whose cards were exiled together, with exactly those cards found
    /// ([`crate::Effect::GrantFoundExilePermission`]). A cost is nothing a
    /// spell or ability causes as it resolves.
    ExiledFromLibraryBy {
        /// Whose spell or ability, relative to "you".
        by: crate::effect::PlayerRel,
        /// Whose cards.
        whose: crate::effect::PlayerRel,
    },
    // Lane "faults".
    /// [`Self::LoyaltyAbilityActivated`] of an ability whose cost took at
    /// least `removed` loyalty counters off the permanent (*Way of the Mind
    /// Sculptor*): what was paid, whatever raised or lowered the printed
    /// cost. Appended to preserve replay identities.
    LoyaltyAbilityActivatedFor {
        /// Filter matched against the source permanent of the loyalty ability.
        filter: &'static Filter,
        /// Which activating player(s) qualify.
        who: crate::effect::PlayerRel,
        /// The least number of counters removed to activate it.
        removed: u16,
    },
    /// Between `min` and `max` creatures matching `attackers` are declared as
    /// attackers together ("whenever two or more creatures attack", CR
    /// 508.3d): once for the declaration. `EventAmount` is their number and
    /// `EventPlayer` the attacking player.
    AttackersNumber {
        /// Which attackers count.
        attackers: &'static Filter,
        /// The fewest that trigger it.
        min: u8,
        /// The most that trigger it, if there is a limit.
        max: Option<u8>,
    },
    /// A source matching the filter deals combat damage to a player who has
    /// no counter of that kind as it is dealt: "to a player who doesn't have
    /// a contract counter". Otherwise [`Self::DealsCombatDamageToPlayer`];
    /// a counter put on the player before the ability resolves changes
    /// nothing.
    DealsCombatDamageToPlayerWithout {
        /// What deals the damage.
        source: &'static Filter,
        /// The counter the player doesn't have.
        counter: crate::CounterKind,
    },
    /// A player casts a spell with at least one target the clause names, a
    /// player or a permanent: "whenever you cast a spell that targets an
    /// opponent or a creature an opponent controls". Triggers once for the
    /// spell. `EventObject` is the spell, `EventPlayer` who cast it, and the
    /// permanents that count are the found objects ("gain control of that
    /// creature"), fixed as it was cast.
    SpellCastAt {
        /// Who casts it.
        who: crate::PlayerRel,
        /// What the spell is.
        spell: &'static Filter,
        /// The players that count as such a target.
        player: Option<crate::PlayerRel>,
        /// The permanents that count as such a target.
        permanent: Option<&'static Filter>,
        /// The spell has no other target.
        only: bool,
    },
    /// A player casts a spell or activates an ability, one clause for both:
    /// "whenever an opponent casts a spell with the chosen name or activates
    /// an ability of a source with the chosen name". `EventPlayer` is that
    /// player, `EventObject` the spell or what the ability is of, and
    /// [`crate::Effect::CopyEventSpellOrAbility`] finds the ability itself.
    SpellOrAbility {
        /// Who casts or activates.
        who: crate::PlayerRel,
        /// The spells that count, if any do.
        spell: Option<&'static Filter>,
        /// The activated abilities that count, if any do.
        ability: Option<ActivatedUse>,
    },
    /// "When you do": no event is heard for it. The ability before it in the
    /// list makes it trigger ([`crate::Effect::ReflexiveAbility`]).
    WhenYouDo,
    // Lane zones2 (appended to preserve replay identities).
    /// "Whenever you play a land from exile": [`Self::PlaysLand`] for a land
    /// that was somewhere particular when it was played.
    PlaysLandFrom {
        /// Whose play.
        who: crate::effect::PlayerRel,
        /// Where the land was.
        from: LandOrigin,
    },
    // --- lane "values", newest sets (23.12.2026) ---
    /// "Whenever a source you control deals exactly 1 damage to you" (*Sahir,
    /// Visitor in Darkness*): once for each source and time it deals damage, in
    /// combat or not. `EventObject` is the source, `EventPlayer` the player.
    DealsExactDamageToPlayer {
        /// What the source of the damage must match, for this ability's
        /// controller.
        source: &'static Filter,
        /// Who is dealt it.
        player: crate::effect::PlayerRel,
        /// How much, no more and no less.
        amount: u32,
    },
    /// "Whenever a spell or ability you control causes you to lose exactly 1
    /// life" (*Sahir, Visitor in Darkness*): by an effect, or because the cost
    /// of that spell or ability is paid with it (CR 119.4). Life lost with
    /// damage does not count: the damage causes that (CR 120.3a).
    LosesExactLifeTo {
        /// Who loses it.
        who: crate::effect::PlayerRel,
        /// Who controls the spell or ability.
        by: crate::effect::PlayerRel,
        /// How much at one time, no more and no less.
        amount: u32,
    },
    // --- end of lane "values" ---
    // League cards (appended to preserve replay identities).
    /// "Whenever one or more [filter] …": what becomes of several objects at
    /// one time, heard once for all of them (CR 603.2c). `EventAmount` is how
    /// many match and the found objects are those, as they are then; there is
    /// no `EventObject`. `EventPlayer` is who attacks with them.
    AtOnce {
        /// What becomes of them.
        what: AtOnce,
        /// Which of them count.
        filter: &'static Filter,
    },
    /// "Whenever a mana ability of [filter] resolves" (*Tyvar the
    /// Bellicose*): `EventAmount` is the mana it produced.
    ManaAbilityResolves(&'static Filter),
    // Planechase (appended to preserve replay identities).
    /// "Whenever chaos ensues" (CR 311.7): on the face-up plane, under its
    /// planar controller whoever rolled the planar die.
    ChaosEnsues,
    /// "When you planeswalk to [this plane]" (CR 701.31): this plane was
    /// turned face up by a planeswalk. The plane a game starts on was not
    /// (CR 901.5).
    PlaneswalkedTo,
    /// "When you planeswalk away from [this plane]" (CR 701.31): heard by
    /// the plane that is turned face down, as it was while it was face up.
    PlaneswalkedAway,
    // Lane "reader, January 2027" (appended to preserve replay identities).
    /// "Whenever a +1/+1 counter is put on this creature": once for each
    /// counter, those it enters with included (CR 122.6, 603.2c).
    /// `EventObject` is what received it. "One or more counters" is
    /// [`Self::CountersPut`] or [`Self::CountersPlaced`].
    EachCounterPut {
        /// What receives it.
        filter: &'static Filter,
        /// Which kind counts; any without one.
        kind: Option<crate::CounterKind>,
        /// Who puts it.
        by: crate::PlayerRel,
    },
    /// "Whenever you copy a spell": a copy put onto the stack, which is not
    /// cast (CR 707.10). The filter names whose spell it is.
    /// [`Self::SpellCastOrCopied`] is both.
    SpellCopied(&'static Filter),
    /// "Whenever another creature enters from your graveyard": what it is as it
    /// enters, and the zone it came from. [`Self::EnteredThisFrom`] says it of
    /// the source alone.
    EntersFrom {
        /// Where it was.
        from: crate::ZoneRef,
        /// What enters.
        filter: &'static Filter,
    },
    /// "Whenever a player shuffles their library" (CR 701.24), with no card or
    /// one card in it as well (CR 701.24e). `EventPlayer` is whose it is.
    ShufflesLibrary(crate::PlayerRel),
    /// "Whenever you choose a creature as your Ring-bearer" and "whenever the
    /// Ring tempts you, if you chose a creature other than [this]" (CR
    /// 701.54a): the filter is asked of the creature as it is chosen. Nothing
    /// is heard of a player who has no creature to choose.
    RingBearerChosen(&'static Filter),
    /// "Whenever you get one or more {E}" (CR 107.14, 122.1): once for all
    /// that come at one time. `EventAmount` is how many.
    GetsPlayerCounters {
        /// Who gets them.
        who: crate::PlayerRel,
        /// Of which kind.
        kind: crate::effect::CounterKind,
    },
}

/// What [`Trigger::AtOnce`] hears of several objects at one time.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, crate::Parts)]
pub enum AtOnce {
    /// Creatures attack such a player or permanent and no creature is
    /// declared to block them (CR 509.1h); once for each player who attacks
    /// with them.
    AttackUnblocked(AttackedTargetKind),
    /// Creatures are declared as attackers of such players or permanents
    /// (CR 508.1): once for the whole declaration, whatever each attacks.
    Attack(AttackedTargetKind),
}

/// The activated abilities [`Trigger::SpellOrAbility`] is about.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, crate::Parts)]
pub struct ActivatedUse {
    /// What the ability is of, as it last existed where a cost moved it.
    pub source: &'static Filter,
    /// Only loyalty abilities, only others, or either.
    pub loyalty: Option<bool>,
    /// Only mana abilities, only others, or either.
    pub mana: Option<bool>,
    /// Only with {X} in the activation cost (CR 107.3), which a loyalty
    /// cost of -X does not have. No mana ability counts then.
    pub with_x: bool,
    /// Only the abilities of one keyword ("a power-up ability"). No mana or
    /// loyalty ability counts then.
    pub kind: Option<crate::ActivatedAbilityKind>,
}

/// Who or what is dealt the damage of [`Trigger::DamageAtOnce`].
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, crate::Parts)]
pub enum DealtTo {
    /// Any player or permanent.
    Anything,
    /// A player the relation names.
    Player(crate::PlayerRel),
    /// A permanent that matches.
    Permanent(&'static Filter),
}

/// How often [`Trigger::DamageAtOnce`] triggers for damage dealt at one time.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, crate::Parts)]
pub enum OncePer {
    /// Once, however many sources and recipients there are.
    Time,
    /// Once for each player or permanent dealt damage.
    Recipient,
    /// Once for each source that deals damage.
    Source,
}

/// What a player or permanent does to set off [`Trigger::Performs`].
#[derive(
    Debug, Clone, Copy, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize, crate::Parts,
)]
pub enum KeywordAction {
    /// A player faces a dilemma (CR 700.17): chooses one or more modes for a
    /// spell as they cast it, for an activated ability as they activate it,
    /// or for a triggered ability as it goes on the stack, once for each of
    /// them, however many modes are chosen.
    FaceDilemma,
    /// A permanent connives (CR 701.50): once it has drawn, discarded and got
    /// its counters, and also when it has left the battlefield in the
    /// meantime, as it was last there (CR 701.50c).
    Connive,
    // Lane "triggers2", appended to preserve replay identities.
    /// A player leaves something to chance: discards one or more cards at
    /// random, selects one or more targets or modes at random, flips one or
    /// more coins or rolls one or more dice, once for each time and however
    /// many they are. No keyword action of the rules, only what one sentence
    /// lists.
    LeaveToChance,
    // Lane "reader, January 2027", appended to preserve replay identities.
    /// A permanent explores (CR 701.44b), also one that has left the
    /// battlefield, as it was last there (CR 701.44c).
    Explore,
    /// A permanent explores and a land card was revealed.
    ExploreLand,
    /// A permanent explores and a card that is no land was revealed; with an
    /// empty library there is neither.
    ExploreNonland,
    /// A player proliferates (CR 701.34a), whether or not they choose
    /// anything.
    Proliferate,
    /// A player completes a dungeon (CR 309.7).
    CompleteDungeon,
    /// A player mills a card (CR 701.17a), which is the object, where it
    /// went: once for each of them.
    Mill,
    /// A player who was not the monarch becomes it (CR 726.3).
    BecomeMonarch,
    /// A permanent becomes renowned (CR 702.112b).
    BecomeRenowned,
    /// A player's spell or ability taps an untapped permanent (CR 701.26a),
    /// which is the object.
    Tap,
    /// A player's spell or ability counters a spell (CR 701.6a), which is
    /// the object.
    CounterSpell,
}

/// The mana [`Trigger::TappedForManaOf`] asks for.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, crate::Parts)]
pub enum TappedMana {
    /// Mana of this colour, or colourless mana.
    Of(baylee_core::mana::ManaColor),
    /// Mana of the colour chosen for the ability's source; none while no
    /// colour is.
    Chosen,
}

/// Where a land was played from, for [`Trigger::PlaysLandFrom`].
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug, crate::Parts)]
pub enum LandOrigin {
    /// "From exile".
    Exile,
    /// Out of a zone that is nobody's hand.
    NoHand,
    /// Out of another player's hand. With [`Self::NoHand`] this is "from
    /// anywhere other than your hand".
    AnotherHand,
}

/// What kind of stack object must do the targeting for [`Trigger::BecomesTargetEx`].
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, crate::Parts)]
pub enum TargetSourceKind {
    /// Any spell or ability on the stack.
    SpellOrAbility,
    /// Only a spell on the stack (not an activated or triggered ability).
    Spell,
    /// Only an activated or triggered ability on the stack (not a spell).
    Ability,
    /// Only a spell on the stack matching the given filter (e.g. Aura,
    /// Instant/Sorcery).
    SpellMatching(&'static Filter),
    /// Only an ability on the stack matching the given filter: "the target
    /// of an activated ability" is `Filter::ActivatedAbilityFrom(&Filter::Any)`
    /// (CR 602.1; *Professor Hojo*). Appended to preserve replay identities.
    AbilityMatching(&'static Filter),
}

impl Trigger {
    /// "When this enters the battlefield…" — the trigger 99 of the pool's
    /// 110 enter-triggers are.
    ///
    /// `etb` is the word this is called at a table, and it is not a third
    /// name for anything: it abbreviates the older printed wording ("enters
    /// the battlefield") *and* [`Trigger::EntersBattlefield`]. The other ten
    /// triggers point at something other than the source and keep the
    /// variant with its filter, which is the whole reason this is a
    /// constant and not a macro — there is nothing to parameterise.
    pub const ETB: Self = Self::EntersBattlefield(&Filter::This);

    /// The events it triggers on: the alternatives of [`Self::AnyOf`], what
    /// [`Self::OnlyOnce`] is about, and otherwise itself. What looks for
    /// abilities of one event asks this.
    #[must_use]
    pub const fn events(&self) -> &[Self] {
        match self {
            Self::AnyOf(events) => events,
            Self::OnlyOnce(event) => event.events(),
            _ => core::slice::from_ref(self),
        }
    }

    /// "Whenever this permanent phases in…" (CR 702.26c).
    pub const PHASES_IN: Self = Self::PhasesIn(&Filter::This);

    /// "Whenever this permanent phases out…" (CR 702.26b, CR 603.10b).
    pub const PHASES_OUT: Self = Self::PhasesOut(&Filter::This);

    /// "Whenever you exert this permanent…" (CR 701.43a).
    pub const EXERTED_THIS: Self = Self::Exerted(&Filter::This);

    /// Heroic — "Whenever you cast a spell that targets this creature…"
    /// (CR 207.2c, CR 601.2h, CR 603.2c).
    pub const HEROIC: Self = Self::SpellCastTargeting {
        who: crate::effect::PlayerRel::You,
        spell: &Filter::Any,
        target: Some(&Filter::This),
        targets_you: false,
        only: false,
    };

    /// "Whenever this creature enlists a creature…" (CR 702.154c).
    pub const ENLISTED_THIS: Self = Self::Enlisted(&Filter::This);

    /// "When this creature exploits a creature…" (CR 702.110b).
    pub const EXPLOITED_THIS: Self = Self::Exploited {
        exploiter: &Filter::This,
        exploited: &Filter::Any,
    };

    /// "Whenever you commit a crime…" (CR 700.13).
    pub const COMMITTED_CRIME: Self = Self::CommittedCrime {
        who: crate::effect::PlayerRel::You,
        once_per_turn: false,
    };

    /// "Whenever you commit a crime, … This ability triggers only once each turn" (CR 700.13).
    pub const COMMITTED_CRIME_ONCE_PER_TURN: Self = Self::CommittedCrime {
        who: crate::effect::PlayerRel::You,
        once_per_turn: true,
    };
}

/// An ability definition on a [`crate::CardDef`].
#[derive(Clone, Copy, PartialEq, Eq, Debug, crate::Parts)]
#[part(Ability)]
pub enum AbilityDef {
    /// Placeholder for unimplemented stubs.
    Unimplemented,
    /// Starts the controller's speed as a state-based action.
    StartYourEngines,
    /// The spell's own effect (instants/sorceries; permanent spells with
    /// cast/ETB-relevant spell text use triggered/static abilities).
    Spell {
        /// Effect operations, in order.
        effects: &'static [Effect],
        /// Target requirement, if any.
        targets: Option<crate::effect::TargetReq>,
        /// The requirement for a **second** instance of the word "target"
        /// (CR 115.3), chosen after the first and kept apart from it.
        ///
        /// Apart because every reader of the first list takes it to be one
        /// instance: a fight's two creatures appended to `targets` would be
        /// exiled together by an `Exile`, pumped together by a `PumpTarget`,
        /// and narrowed together by CR 608.2b's re-check, which drops an
        /// illegal target *and the position it held*. An effect reaches this
        /// list only by naming [`crate::effect::TargetSlot::Second`].
        second_targets: Option<crate::effect::TargetReq>,
        /// A third instance of the word "target" (CR 115.3), chosen after the
        /// second and kept apart from the first two (*Cone of Flame*).
        third_targets: Option<crate::effect::TargetReq>,
        /// "Cast this spell only [when]" (CR 506.8, 601.3): asked before the
        /// spell may be cast, as an activated ability's condition is asked
        /// before it may be activated. `None` for the spell every other
        /// card is.
        condition: Option<Condition>,
    },
    /// Activated ability (`cost: effect`).
    Activated {
        /// Activation cost.
        cost: Cost,
        /// Effect operations.
        effects: &'static [Effect],
        /// Target requirement: a count as well as a spec, as `Spell`,
        /// `Triggered`, `Loyalty` and `SagaChapter` carry. "Tap two target
        /// lands" is min 2 max 2, and "up to one target" is min 0
        /// (CR 601.2c, CR 115.6). A bare spec could only say exactly one,
        /// and four lands in the pool print something else.
        targets: Option<crate::effect::TargetReq>,
        /// A second instance of the word "target", as on
        /// [`AbilityDef::Spell::second_targets`] (Contested Cliffs).
        second_targets: Option<crate::effect::TargetReq>,
        /// A third instance of the word "target", as on
        /// [`AbilityDef::Spell::third_targets`].
        third_targets: Option<crate::effect::TargetReq>,
        /// Timing restriction.
        timing: ActivationTiming,
        /// Mana abilities don't use the stack (CR 605.1).
        mana_ability: bool,
        /// Where the ability may be activated from (cycling = from hand).
        zone: ActivationZone,
        /// "Activate only once each turn", if the card prints one.
        limit: ActivationLimit,
        /// Printed announcement constraint for X.
        x_value: ActivationX,
        /// "This ability costs {1} less to activate for each …", if the
        /// ability prints one.
        cost_reduction: Option<crate::cost::CostReduction>,
    },
    /// Triggered ability (`when/whenever/at …, effect`).
    Triggered {
        /// Trigger condition.
        trigger: Trigger,
        /// The zone in which this ability functions.
        zone: TriggerZone,
        /// Effect operations.
        effects: &'static [Effect],
        /// Target requirement.
        targets: Option<crate::effect::TargetReq>,
        /// A second instance of the word "target", as on
        /// [`AbilityDef::Spell::second_targets`], chosen after the first as
        /// the ability goes on the stack (CR 603.3d, 601.2c): Ravager of the
        /// Fells' "and 2 damage to up to one target creature that player or
        /// that planeswalker's controller controls".
        second_targets: Option<crate::effect::TargetReq>,
        /// A third instance of the word "target", as on
        /// [`AbilityDef::Spell::third_targets`], chosen after the second as
        /// the ability goes on the stack (CR 603.3d).
        third_targets: Option<crate::effect::TargetReq>,
        /// Fires at most once each turn (Jin-Gitaxias).
        once_per_turn: bool,
        /// The intervening-`if` clause, if the card prints one (CR 603.4).
        ///
        /// `if` between the trigger event and the effect — "at the
        /// beginning of your upkeep, **if this land is tapped**, put a
        /// storage counter on it" — and it is not the same word as the
        /// `if` inside an effect. This one is asked **twice**: the ability
        /// does not trigger at all while it is false, and an ability that
        /// did trigger is removed from the stack and does nothing if it
        /// has stopped being true by the time it would resolve.
        condition: Option<Condition>,
        /// "This ability still resolves if its target becomes illegal"
        /// (Gilded Drake): the card's own exception to CR 608.2b, which
        /// otherwise removes an ability whose every target has become
        /// illegal from the stack without resolving it. With this set it
        /// resolves with no target, and its effects do what they do with
        /// none — the Drake's "if you don't or can't make an exchange,
        /// sacrifice this creature".
        resolves_if_targets_illegal: bool,
    },
    /// Ward {N}: "whenever this becomes the target of a spell or ability
    /// an opponent controls, counter it unless that player pays {N}".
    /// Engine-level keyword trigger (synthetic effects, like prowess).
    Ward {
        /// Generic mana to pay.
        mana: u16,
    },
    /// Toxic N (CR 702.164a): a static ability. Combat damage this
    /// creature deals to a player also gives that player poison counters
    /// equal to its total toxic value, the sum over every toxic ability it
    /// has (CR 702.164b–c). Read by the engine where combat damage is
    /// dealt; like ward, a keyword with a number is data and not a bit.
    Toxic {
        /// N.
        poison: u8,
    },
    /// Static/continuous ability (layers, CR 613).
    /// An activated ability with a precondition (Mox Opal's metalcraft,
    /// Bleachbone Verge's Plains/Swamp check).
    ActivatedConditional {
        /// The cost.
        cost: crate::cost::Cost,
        /// Effect operations.
        effects: &'static [crate::effect::Effect],
        /// Target requirement, with its count, as on the unconditional twin.
        targets: Option<crate::effect::TargetReq>,
        /// A second instance of the word "target", as on the unconditional
        /// twin.
        second_targets: Option<crate::effect::TargetReq>,
        /// A third instance of the word "target", as on the unconditional
        /// twin.
        third_targets: Option<crate::effect::TargetReq>,
        /// Instant/sorcery timing.
        timing: ActivationTiming,
        /// Whether this is a mana ability.
        mana_ability: bool,
        /// Where it may be activated.
        zone: ActivationZone,
        /// The precondition.
        condition: Condition,
        /// "Activate only once each turn", if the card prints one.
        limit: ActivationLimit,
        /// Printed announcement constraint for X.
        x_value: ActivationX,
        /// As on the unconditional twin.
        cost_reduction: Option<crate::cost::CostReduction>,
    },
    /// One chapter of a saga (CR 715): triggers when the corresponding
    /// lore counter is added.
    SagaChapter {
        /// Chapter number (1-based).
        chapter: u8,
        /// Effect operations.
        effects: &'static [crate::effect::Effect],
        /// Target requirement — a count as well as a filter, for the reason
        /// [`AbilityDef::Loyalty::targets`] gives.
        targets: Option<crate::effect::TargetReq>,
    },
    /// Prepared: while this permanent has the prepared marker, you may
    /// cast a copy of the linked spell card; doing so removes the marker
    /// (Emeritus of Woe & co.).
    Prepared {
        /// The definition containing the prepare spell.
        card: baylee_core::ids::CardIndex,
        /// The prepare spell face within that definition.
        face: u8,
    },
    /// Echo (CR 702.30a), a triggered ability the keyword writes out: at the
    /// beginning of your upkeep, if this came under your control since the
    /// beginning of your last upkeep, sacrifice it unless you pay the cost.
    Echo {
        /// The echo cost.
        cost: baylee_core::mana::ManaCost,
    },
    /// Static/continuous ability (layers, CR 613).
    Static(crate::static_ability::StaticAbility),
    /// A replacement or trigger-modification rule (CR 614; Doubling
    /// Season, Panharmonicon, Elesh Norn).
    Replacement(crate::static_ability::ReplacementRule),
    /// A spell with modes (CR 700.2): the caster chooses as many as
    /// `choose` says as the spell is cast (CR 700.2a, 601.2b). Each mode may
    /// override the cost (overload) or add one of its own (spree).
    ModalSpell {
        /// The modes to choose from.
        modes: &'static [SpellMode],
        /// How many of them are chosen: "Choose one —", "Choose two —",
        /// "Choose one or more —".
        choose: ModeCount,
    },
    /// Suspend: exile with N time counters from your hand (sorcery speed);
    /// remove one at your upkeep, cast for free when the last is removed.
    Suspend {
        /// Time counters.
        counters: u8,
        /// The cost to suspend the card (`Suspend N—{C}`).
        cost: baylee_core::mana::ManaCost,
    },
    /// "As ~ enters, you may have it become a copy of … until end of
    /// turn" (Cursed Mirror). Choice is made as it enters; the copy is a
    /// layer-1 continuous effect with `UntilEndOfTurn` duration.
    CopyOnEnterUntilEot {
        /// What may be copied.
        target: crate::effect::TargetSpec,
        /// Copy modifications applied as their own layer effects.
        mods: &'static [CopyMod],
    },
    /// "You may have ~ enter the battlefield as a copy of …" (clone
    /// family). Choice is made as it enters.
    CopyOnEnter {
        /// What may be copied.
        target: TargetSpec,
        /// Modifications applied after copying (artifact, not legendary…).
        mods: &'static [CopyMod],
    },
    /// A planeswalker loyalty ability (cost in loyalty counters; positive
    /// = add, negative = remove).
    Loyalty {
        /// Loyalty delta.
        cost: i8,
        /// Effect operations.
        effects: &'static [Effect],
        /// Target requirement.
        ///
        /// A [`crate::effect::TargetReq`] rather than a bare spec, because
        /// two of the pool's seven walkers print "up to one target": Karn,
        /// the Great Creator's `+1` and Teferi, Time Raveler's `−3`. Read as
        /// *exactly* one, both were abilities a player could not activate at
        /// all with nothing on the board to point at — which for Teferi is a
        /// card that cannot be drawn, and for Karn a loyalty tick that cannot
        /// be taken.
        targets: Option<crate::effect::TargetReq>,
        /// A second instance of the word "target", as on
        /// [`AbilityDef::Spell::second_targets`] (Oko, Thief of Crowns' −5:
        /// one of yours, one of theirs).
        second_targets: Option<crate::effect::TargetReq>,
        /// A third instance of the word "target", as on
        /// [`AbilityDef::Spell::third_targets`].
        third_targets: Option<crate::effect::TargetReq>,
    },
    /// An activated ability whose controller chooses exactly one mode during
    /// announcement, before selecting targets and paying the activation cost.
    ModalActivated {
        /// One activation cost shared by all modes.
        cost: Cost,
        /// Mode effects and target requirements; mode-specific costs are unsupported.
        modes: &'static [SpellMode],
        /// Timing restriction.
        timing: ActivationTiming,
        /// Whether the ability meets the mana-ability criteria.
        mana_ability: bool,
        /// Zone from which the ability can be activated.
        zone: ActivationZone,
        /// Activation precondition, evaluated before announcement.
        condition: Option<Condition>,
        /// Per-turn or per-game activation limit.
        limit: ActivationLimit,
        /// Printed announcement constraint for X.
        x_value: ActivationX,
        /// Generic activation-cost reduction.
        cost_reduction: Option<crate::cost::CostReduction>,
    },
    /// A triggered ability with modes: the controller chooses one when it
    /// triggers (Charming Prince, Aether Channeler).
    ModalTriggered {
        /// Trigger condition.
        trigger: Trigger,
        /// The zone in which this ability functions.
        zone: TriggerZone,
        /// The modes to choose from.
        modes: &'static [SpellMode],
        /// Which previously chosen modes are unavailable (CR 700.2i).
        restriction: crate::ModalRestriction,
        /// Fires at most once each turn.
        once_per_turn: bool,
        /// The intervening-`if` clause, as on [`AbilityDef::Triggered`].
        ///
        /// No card in the pool prints a modal trigger with one. The field
        /// is here because this variant is the *forgotten twin* — six
        /// readers across the engine, the client and the lints once
        /// matched only the unmodal one — and a second door into
        /// `trigger.rs` that could not carry a condition is exactly how
        /// the omission would be found again, one card at a time.
        condition: Option<Condition>,
        /// How many of the modes are chosen.
        choose: &'static TriggerModes,
    },
    /// Unearth (CR 702.84a): `[cost]: Return this card from your graveyard to
    /// the battlefield. It gains haste. Exile it at the beginning of the next
    /// end step. If it would leave the battlefield, exile it instead of putting
    /// it anywhere else. Activate only as a sorcery.`
    Unearth {
        /// The unearth activation cost.
        cost: Cost,
    },
    /// Encore (CR 702.141a): `[cost], Exile this card from your graveyard: For
    /// each opponent, create a token that's a copy of this card that attacks
    /// that opponent this turn if able. The tokens gain haste. Sacrifice them
    /// at the beginning of the next end step. Activate only as a sorcery.`
    Encore {
        /// The encore cost before the implicit `CostPart::ExileSelf`.
        cost: Cost,
    },
    /// Strive / per-extra-target spell mana surcharge ("This spell costs
    /// [cost] more to cast for each target beyond the first", CR 207.2c,
    /// CR 601.2f): adds `(chosen_targets.saturating_sub(1)) * cost` to the
    /// spell's total cost before cost reductions. Appended to preserve replay
    /// identities.
    PerExtraTargetCost(baylee_core::mana::ManaCost),
    /// Splice onto `[onto]` `[cost]` (CR 702.47a–e): while this card is in your
    /// hand, you may reveal it as you cast a spell matching `onto` and pay
    /// `cost` as an additional cost; if you do, that spell gains the rules text
    /// (effects and target clauses) of this card's spell ability while this
    /// card remains in your hand.
    Splice {
        /// Filter matched against the spell being cast (`Filter::ARCANE`, `Filter::INSTANT_OR_SORCERY`, …).
        onto: &'static Filter,
        /// Additional cost paid to splice this card onto that spell.
        cost: Cost,
    },
    /// Awaken `count`—`[cost]` (CR 702.113a): alternative cost `cost` to cast
    /// this instant or sorcery spell; if paid, adds `target land you control`
    /// and puts `count` +1/+1 counters on that land and makes it a 0/0
    /// Elemental creature with haste that's still a land.
    Awaken {
        /// Number of +1/+1 counters placed on the targeted land.
        count: u16,
        /// Alternative cost paid instead of the spell's mana cost.
        cost: Cost,
    },
    /// Champion a `[filter]` (CR 702.72a–b): represents `"When this permanent
    /// enters, sacrifice it unless you exile another [filter] you control"` and
    /// `"When this permanent leaves the battlefield, return the exiled card to
    /// the battlefield under its owner's control."`
    Champion {
        /// Quality of another controlled permanent that may be championed.
        filter: &'static Filter,
    },
    /// A modal spell whose controller chooses `choose` modes (CR 700.2),
    /// optionally allowing the same mode to be chosen more than once
    /// (`can_repeat_modes: true`, CR 700.2d; Mystic Confluence, Fiery
    /// Confluence, Planewide Celebration, Unite the Coalition). Appended to
    /// preserve replay identities.
    Modal {
        /// The modes printed on the spell.
        modes: &'static [SpellMode],
        /// How many mode selections are made (`min..=max`).
        choose: ModeCount,
        /// Whether the same mode may be chosen more than once (CR 700.2d).
        can_repeat_modes: bool,
    },
    /// Ward—Waterbend {N} (`CR 702.21a`, `CR 701.67a`; *The Unagi of Kyoshi
    /// Island*). Engine-level keyword trigger. Appended to preserve replay
    /// identities.
    WardWaterbend {
        /// Generic waterbend mana to pay.
        mana: u16,
    },
}

impl core::hash::Hash for AbilityDef {
    // Manual impl matches `#[derive(Hash)]` byte-for-byte for every ability
    // whose `third_targets` is `None` (so existing `Modifier::Grant*Definition`
    // replay hashes stay unchanged), hashing `third_targets` only when `Some`
    // under Wave 14c's disjoint tag `343_u16`.
    #[allow(clippy::too_many_lines)]
    fn hash<H: core::hash::Hasher>(&self, state: &mut H) {
        core::mem::discriminant(self).hash(state);
        match self {
            Self::Unimplemented | Self::StartYourEngines => {}
            Self::Spell {
                effects,
                targets,
                second_targets,
                third_targets,
                condition,
            } => {
                effects.hash(state);
                targets.hash(state);
                second_targets.hash(state);
                condition.hash(state);
                if let Some(third) = third_targets {
                    (255_u8, 343_u16, third).hash(state);
                }
            }
            Self::Activated {
                cost,
                effects,
                targets,
                second_targets,
                third_targets,
                timing,
                mana_ability,
                zone,
                limit,
                x_value,
                cost_reduction,
            } => {
                cost.hash(state);
                effects.hash(state);
                targets.hash(state);
                second_targets.hash(state);
                timing.hash(state);
                mana_ability.hash(state);
                zone.hash(state);
                limit.hash(state);
                x_value.hash(state);
                cost_reduction.hash(state);
                if let Some(third) = third_targets {
                    (255_u8, 343_u16, third).hash(state);
                }
            }
            Self::Triggered {
                trigger,
                zone,
                effects,
                targets,
                second_targets,
                third_targets,
                once_per_turn,
                condition,
                resolves_if_targets_illegal,
            } => {
                trigger.hash(state);
                zone.hash(state);
                effects.hash(state);
                targets.hash(state);
                second_targets.hash(state);
                once_per_turn.hash(state);
                condition.hash(state);
                resolves_if_targets_illegal.hash(state);
                if let Some(third) = third_targets {
                    (255_u8, 343_u16, third).hash(state);
                }
            }
            Self::Ward { mana } => mana.hash(state),
            Self::WardWaterbend { mana } => (255_u8, 505_u16, mana).hash(state),
            Self::Toxic { poison } => poison.hash(state),
            Self::ActivatedConditional {
                cost,
                effects,
                targets,
                second_targets,
                third_targets,
                timing,
                mana_ability,
                zone,
                condition,
                limit,
                x_value,
                cost_reduction,
            } => {
                cost.hash(state);
                effects.hash(state);
                targets.hash(state);
                second_targets.hash(state);
                timing.hash(state);
                mana_ability.hash(state);
                zone.hash(state);
                condition.hash(state);
                limit.hash(state);
                x_value.hash(state);
                cost_reduction.hash(state);
                if let Some(third) = third_targets {
                    (255_u8, 343_u16, third).hash(state);
                }
            }
            Self::SagaChapter {
                chapter,
                effects,
                targets,
            } => {
                chapter.hash(state);
                effects.hash(state);
                targets.hash(state);
            }
            Self::Prepared { card, face } => {
                card.hash(state);
                face.hash(state);
            }
            Self::Echo { cost } | Self::PerExtraTargetCost(cost) => cost.hash(state),
            Self::Static(sa) => sa.hash(state),
            Self::Replacement(rule) => rule.hash(state),
            Self::ModalSpell { modes, choose } => {
                modes.hash(state);
                choose.hash(state);
            }
            Self::Suspend { counters, cost } => {
                counters.hash(state);
                cost.hash(state);
            }
            Self::CopyOnEnterUntilEot { target, mods } | Self::CopyOnEnter { target, mods } => {
                target.hash(state);
                mods.hash(state);
            }
            Self::Loyalty {
                cost,
                effects,
                targets,
                second_targets,
                third_targets,
            } => {
                cost.hash(state);
                effects.hash(state);
                targets.hash(state);
                second_targets.hash(state);
                if let Some(third) = third_targets {
                    (255_u8, 343_u16, third).hash(state);
                }
            }
            Self::ModalActivated {
                cost,
                modes,
                timing,
                mana_ability,
                zone,
                condition,
                limit,
                x_value,
                cost_reduction,
            } => {
                cost.hash(state);
                modes.hash(state);
                timing.hash(state);
                mana_ability.hash(state);
                zone.hash(state);
                condition.hash(state);
                limit.hash(state);
                x_value.hash(state);
                cost_reduction.hash(state);
            }
            Self::ModalTriggered {
                trigger,
                zone,
                modes,
                restriction,
                once_per_turn,
                condition,
                choose,
            } => {
                trigger.hash(state);
                zone.hash(state);
                modes.hash(state);
                once_per_turn.hash(state);
                condition.hash(state);
                if *restriction != crate::ModalRestriction::None {
                    restriction.hash(state);
                }
                if **choose != TriggerModes::ONE {
                    choose.hash(state);
                }
            }
            Self::Unearth { cost } | Self::Encore { cost } => cost.hash(state),
            Self::Splice { onto, cost } => {
                onto.hash(state);
                cost.hash(state);
            }
            Self::Awaken { count, cost } => {
                count.hash(state);
                cost.hash(state);
            }
            Self::Champion { filter } => filter.hash(state),
            Self::Modal {
                modes,
                choose,
                can_repeat_modes,
            } => {
                modes.hash(state);
                choose.hash(state);
                can_repeat_modes.hash(state);
            }
        }
    }
}

impl AbilityDef {
    /// The condition under which the controller of a mode picked at random
    /// chooses it instead (`ModalRestriction::AtRandomUnless`). Read as the
    /// ability goes on the stack, so whoever looks for what a card asks has to
    /// look here too.
    #[must_use]
    pub const fn chosen_if(&self) -> Option<&'static Condition> {
        match self {
            Self::ModalTriggered {
                restriction: crate::effect::ModalRestriction::AtRandomUnless(unless),
                ..
            } => *unless,
            _ => None,
        }
    }

    /// The loyalty cost "−X" (CR 606.4), beside the costs printed as a
    /// number: [`AbilityDef::Loyalty::cost`] of an ability whose player
    /// announces X.
    pub const LOYALTY_MINUS_X: i8 = i8::MIN;

    /// Leyline opening-hand static ability (`CR 103.6a`).
    pub const OPENING_HAND_ON_BATTLEFIELD: Self =
        Self::Replacement(crate::static_ability::ReplacementRule::OpeningHandOnBattlefield);

    /// Chancellor / *Sphinx of Foresight* opening-hand reveal ability (`CR 103.6b`).
    #[must_use]
    pub const fn opening_hand_reveal_at_first_upkeep(
        effects: &'static [crate::effect::Effect],
    ) -> Self {
        Self::Replacement(
            crate::static_ability::ReplacementRule::OpeningHandRevealAtFirstUpkeep(effects),
        )
    }

    /// Strive per-extra-target mana cost (`CR 207.2c`, `CR 601.2f`).
    #[must_use]
    pub const fn strive(cost: baylee_core::mana::ManaCost) -> Self {
        Self::PerExtraTargetCost(cost)
    }

    /// Returns the per-extra-target mana surcharge when this entry is
    /// [`Self::PerExtraTargetCost`].
    #[must_use]
    pub const fn per_extra_target_cost(&self) -> Option<baylee_core::mana::ManaCost> {
        match self {
            Self::PerExtraTargetCost(cost) => Some(*cost),
            _ => None,
        }
    }
    /// Whether this is a cycling ability: "Cycling [cost]" means "[Cost],
    /// Discard this card: Draw a card" and "[Type]cycling [cost]" means
    /// "[Cost], Discard this card: Search your library for a [type] card,
    /// reveal it, put it into your hand, then shuffle" at instant speed from
    /// the hand (CR 702.29a, 702.29e-f). A card that discards itself for
    /// anything else — Trumpeting Carnosaur's damage, Boseiju's channel, or
    /// sorcery-speed transmute (CR 702.53a) — is not cycled.
    #[must_use]
    pub fn is_cycling(&self) -> bool {
        match self {
            Self::Activated {
                cost,
                effects,
                timing: ActivationTiming::InstantSpeed,
                zone: ActivationZone::Hand,
                ..
            }
            | Self::ActivatedConditional {
                cost,
                effects,
                timing: ActivationTiming::InstantSpeed,
                zone: ActivationZone::Hand,
                ..
            } => {
                cost.parts.contains(&crate::cost::CostPart::DiscardSelf)
                    && (*effects == [crate::effect::Effect::draw(1)]
                        || matches!(
                            *effects,
                            [crate::effect::Effect::SearchLibrary { finds, optional: false, .. }]
                                if *finds == [crate::effect::Find::HAND]
                        ))
            }
            _ => false,
        }
    }

    /// Whether this entry represents the intrinsic CR 305.6 mana ability.
    /// Printed mana symbols deliberately do not qualify, even if identical.
    #[must_use]
    pub fn is_intrinsic_mana_ability(&self) -> bool {
        matches!(self, Self::Activated { effects, .. }
        if matches!(*effects, [crate::Effect::AddMana {
            source: crate::ManaSource::IntrinsicBasicLandTypes, ..
        }]))
    }

    /// Whether this is a mana ability, which the stack never sees (CR 605.1).
    ///
    /// One reading for every caller, because two would disagree: an ability
    /// wrongly read as a mana ability skips the stack, and one wrongly read
    /// as an ordinary ability cannot be activated while a cost is being
    /// paid. Both arms are matched deliberately —
    /// `ActivatedConditional` is the same ability with a condition on it,
    /// and six readers across the engine, the client and the lints once
    /// matched only the unconditional one.
    #[must_use]
    pub fn is_mana_ability(&self) -> bool {
        match self {
            Self::ModalActivated {
                cost,
                modes,
                mana_ability,
                ..
            } => *mana_ability && crate::mana_rule::modal_activated_mana_ability(cost, modes),
            Self::Activated {
                cost,
                effects,
                targets,
                second_targets,
                third_targets,
                mana_ability,
                ..
            }
            | Self::ActivatedConditional {
                cost,
                effects,
                targets,
                second_targets,
                third_targets,
                mana_ability,
                ..
            } => {
                *mana_ability
                    && crate::mana_rule::activated_mana_ability(
                        cost,
                        effects,
                        targets.is_some() || second_targets.is_some() || third_targets.is_some(),
                    )
            }
            _ => false,
        }
    }

    /// Whether this is a **triggered** mana ability (CR 605.1b): it has no
    /// target, it triggers from a mana ability — [`Trigger::TappedForMana`]
    /// and [`Trigger::TappedForManaOf`] are the ones that do — and it could add
    /// mana. Such an ability resolves the moment it triggers, off the stack
    /// (CR 605.4a).
    ///
    /// Derived, as [`Self::is_mana_ability`]'s flag is checked against the
    /// activated criteria by `lints::mana_ability_fault`: a "whenever you
    /// tap this land for mana" that targets (Forbidden Orchard's) is an
    /// ordinary trigger and goes on the stack.
    #[must_use]
    pub fn is_triggered_mana_ability(&self) -> bool {
        matches!(
            self,
            Self::Triggered {
                trigger: Trigger::TappedForMana { .. } | Trigger::TappedForManaOf { .. },
                targets: None,
                second_targets: None,
                third_targets: None,
                effects,
                ..
            } if crate::mana_rule::could_add_mana(effects)
        )
    }

    /// The Saga chapter numbers (1-based) this ability represents, if it is a
    /// chapter ability on the battlefield (CR 715.2, CR 715.2c).
    #[must_use]
    pub const fn saga_chapters(&self) -> &[u8] {
        match self {
            Self::SagaChapter { chapter, .. } => core::slice::from_ref(chapter),
            Self::Triggered {
                trigger: Trigger::Chapter(chapters),
                zone: TriggerZone::Battlefield,
                ..
            }
            | Self::ModalTriggered {
                trigger: Trigger::Chapter(chapters),
                zone: TriggerZone::Battlefield,
                ..
            } => chapters,
            _ => &[],
        }
    }

    /// Whether this ability is a Saga chapter ability (CR 715.2).
    #[must_use]
    pub const fn is_saga_chapter(&self) -> bool {
        !self.saga_chapters().is_empty()
    }

    /// The greatest chapter number named by this ability, or `0` if it is not
    /// a Saga chapter ability (CR 715.2d).
    #[must_use]
    pub const fn max_saga_chapter(&self) -> u8 {
        let chapters = self.saga_chapters();
        let mut max = 0;
        let mut i = 0;
        while i < chapters.len() {
            if chapters[i] > max {
                max = chapters[i];
            }
            i += 1;
        }
        max
    }

    /// Sneak [cost] (CR 702.190a–b): static casting rule functioning on the stack.
    #[must_use]
    pub const fn sneak(cost: Cost) -> Self {
        Self::Static(crate::static_ability::StaticAbility::sneak(cost))
    }

    /// Ravenous's triggered half (CR 702.156a): "When this permanent enters, if
    /// X is 5 or more, draw a card."
    #[must_use]
    pub const fn ravenous_draw() -> Self {
        const DRAW_ONE: [Effect; 1] = [Effect::draw(1)];
        Self::Triggered {
            trigger: Trigger::ETB,
            effects: &DRAW_ONE,
            targets: None,
            second_targets: None,
            third_targets: None,
            zone: TriggerZone::Battlefield,
            condition: Some(Condition::XAtLeast(5)),
            once_per_turn: false,
            resolves_if_targets_illegal: false,
        }
    }

    /// Graft N's triggered half (CR 702.58a): "Whenever another creature enters,
    /// if this permanent has a +1/+1 counter on it, you may move a +1/+1 counter
    /// from this permanent onto that creature."
    #[must_use]
    pub const fn graft_trigger() -> Self {
        const ANOTHER_CREATURE: Filter = Filter::And(&[Filter::CREATURE, Filter::Another]);
        const MOVE_P1P1: [Effect; 1] = [Effect::MoveCounterToEvent {
            kind: crate::CounterKind::P1P1,
        }];
        const MAY_MOVE: [Effect; 1] = [Effect::MayDo {
            effects: &MOVE_P1P1,
        }];
        Self::Triggered {
            trigger: Trigger::EntersBattlefield(&ANOTHER_CREATURE),
            effects: &MAY_MOVE,
            targets: None,
            second_targets: None,
            third_targets: None,
            zone: TriggerZone::Battlefield,
            condition: Some(Condition::CountersOnSelf(crate::CounterKind::P1P1, 1)),
            once_per_turn: false,
            resolves_if_targets_illegal: false,
        }
    }

    /// Transmute `[mana]` (CR 702.53a): `[Mana], Discard this card: Search your
    /// library for a card with the same mana value as this card, reveal it, put
    /// it into your hand, then shuffle. Activate only as a sorcery.`
    #[must_use]
    pub const fn transmute(mana: baylee_core::mana::ManaCost) -> Self {
        Self::transmute_with_parts(mana, &[crate::cost::CostPart::DiscardSelf])
    }

    /// Transmute with custom cost parts (must include [`crate::CostPart::DiscardSelf`]).
    #[must_use]
    pub const fn transmute_with_parts(
        mana: baylee_core::mana::ManaCost,
        parts: &'static [crate::cost::CostPart],
    ) -> Self {
        Self::Activated {
            cost: Cost { mana, parts },
            effects: &[crate::effect::Effect::SearchLibrary {
                filter: &Filter::SameManaValueAsSource,
                finds: &[crate::effect::Find::HAND],
                optional: true,
            }],
            targets: None,
            second_targets: None,
            third_targets: None,
            timing: ActivationTiming::SorcerySpeed,
            mana_ability: false,
            zone: ActivationZone::Hand,
            limit: ActivationLimit::Unlimited,
            x_value: ActivationX::Any,
            cost_reduction: None,
        }
    }

    /// Scavenge `[mana]` (CR 702.97a): `[Mana], Exile this card from your
    /// graveyard: Put a number of +1/+1 counters equal to this card's power on
    /// target creature. Activate only as a sorcery.`
    #[must_use]
    pub const fn scavenge(mana: baylee_core::mana::ManaCost) -> Self {
        Self::scavenge_with_parts(mana, &[crate::cost::CostPart::ExileSelf])
    }

    /// Scavenge with custom cost parts (must include [`crate::CostPart::ExileSelf`]).
    #[must_use]
    pub const fn scavenge_with_parts(
        mana: baylee_core::mana::ManaCost,
        parts: &'static [crate::cost::CostPart],
    ) -> Self {
        Self::Activated {
            cost: Cost { mana, parts },
            effects: &[crate::effect::Effect::AddCounter {
                kind: crate::CounterKind::P1P1,
                amount: crate::effect::Amount::SourcePower,
            }],
            targets: Some(crate::effect::TargetReq::one(
                crate::effect::TargetSpec::Object(&Filter::CREATURE),
            )),
            second_targets: None,
            third_targets: None,
            timing: ActivationTiming::SorcerySpeed,
            mana_ability: false,
            zone: ActivationZone::Graveyard,
            limit: ActivationLimit::Unlimited,
            x_value: ActivationX::Any,
            cost_reduction: None,
        }
    }

    /// Splice onto `[onto]` `[cost]` (CR 702.47a).
    #[must_use]
    pub const fn splice(onto: &'static Filter, cost: Cost) -> Self {
        Self::Splice { onto, cost }
    }

    /// Splice onto `[onto]` `[mana]` with no non-mana cost parts (CR 702.47a).
    #[must_use]
    pub const fn splice_mana(onto: &'static Filter, mana: baylee_core::mana::ManaCost) -> Self {
        Self::Splice {
            onto,
            cost: Cost { mana, parts: &[] },
        }
    }

    /// Awaken `count`—`[mana]` (CR 702.113a).
    #[must_use]
    pub const fn awaken(count: u16, mana: baylee_core::mana::ManaCost) -> Self {
        Self::Awaken {
            count,
            cost: Cost { mana, parts: &[] },
        }
    }

    /// Awaken `count`—`[cost]` with general cost parts (CR 702.113a).
    #[must_use]
    pub const fn awaken_cost(count: u16, cost: Cost) -> Self {
        Self::Awaken { count, cost }
    }

    /// Champion a `[filter]` (CR 702.72a).
    #[must_use]
    pub const fn champion(filter: &'static Filter) -> Self {
        Self::Champion { filter }
    }

    /// If this entry is a modal spell ([`Self::ModalSpell`] or [`Self::Modal`]),
    /// returns `(modes, choose, can_repeat_modes)`.
    #[must_use]
    pub const fn modal_spell(&self) -> Option<(&'static [SpellMode], ModeCount, bool)> {
        match *self {
            Self::ModalSpell { modes, choose } => Some((modes, choose, false)),
            Self::Modal {
                modes,
                choose,
                can_repeat_modes,
            } => Some((modes, choose, can_repeat_modes)),
            _ => None,
        }
    }

    /// Whether only [`crate::Effect::ReflexiveAbility`] makes this ability
    /// trigger.
    #[must_use]
    pub const fn is_reflexive(&self) -> bool {
        matches!(
            self,
            Self::Triggered {
                trigger: Trigger::WhenYouDo,
                ..
            } | Self::ModalTriggered {
                trigger: Trigger::WhenYouDo,
                ..
            }
        )
    }

    /// The modes of a triggered ability that chooses several of them, or
    /// none: its choice is a set of modes and not one mode's index. A
    /// triggered ability that simply chooses one is no such ability.
    #[must_use]
    pub fn several_trigger_modes(&self) -> Option<(&'static [SpellMode], &'static TriggerModes)> {
        match *self {
            Self::ModalTriggered { modes, choose, .. } if *choose != TriggerModes::ONE => {
                Some((modes, choose))
            }
            _ => None,
        }
    }
}

/// A modification applied after a clone copies its target.
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug, crate::Parts)]
pub enum CopyMod {
    /// Adds types ("except it's an artifact").
    AddType(baylee_core::types::TypeSet),
    /// Removes types ("except it's not a creature").
    RemoveType(baylee_core::types::TypeSet),
    /// Adds supertypes to the copy's copiable values ("except it's legendary").
    AddSupertype(baylee_core::types::SupertypeSet),
    /// Removes supertypes ("except it's not legendary").
    RemoveSupertype(baylee_core::types::SupertypeSet),
    /// Adds a subtype ("except it's a Shapeshifter").
    AddSubtype(baylee_core::ids::SubtypeId),
    /// Replace creature types, retaining subtypes of other card types.
    SetCreatureTypes(&'static [baylee_core::ids::SubtypeId]),
    /// Grants a keyword ("with haste").
    AddKeyword(crate::KeywordSet),
    /// Enters tapped only if this copy replacement is chosen. Entry state is
    /// not a characteristic and does not become part of the copiable values.
    EnterTapped,
    /// Enters with counters of a kind.
    AddCounter(crate::CounterKind, u16),
    /// Sets power and toughness ("except it's a 4/4", eternalize,
    /// CR 702.129a). A copiable value of the copy (CR 707.9b).
    SetPT(i16, i16),
    /// Sets the colors ("except it's black"), replacing the copied ones
    /// (CR 707.9b).
    SetColor(baylee_core::color::ColorSet),
    /// Keep the copier's color rather than taking the copied object's color.
    KeepColor,
    /// Add this ability to the copy's copiable values, including duplicates.
    GrantAbility(&'static AbilityDef),
    /// Preserve the ability currently resolving as an additional copiable
    /// ability. This represents "it has this ability" without a cyclic AST.
    KeepResolvingAbility,
    /// "…with no mana cost" (embalm, eternalize): the copy has no mana
    /// cost, so its mana value is 0 (CR 202.3a).
    NoManaCost,
    /// Enters with **X** counters of a kind: Altered Ego's "except it enters
    /// with X additional +1/+1 counters on it".
    ///
    /// X is the value announced for the spell that became this permanent
    /// (CR 107.3m), which is what the entering object's X holds by the time
    /// the copy is made; a copier put onto the battlefield from anywhere but
    /// the stack has an X of 0 (CR 107.3g) and gets none. The counters come
    /// with the copy and only with it, which is why this is not
    /// `EnterModifier::WithCounters`: an Ego that declines to copy is the
    /// 0/0 it prints.
    AddCounterX(crate::CounterKind),
    /// Enters with counters of a kind **if** what it became has one of these
    /// card types: Spark Double's "…except it enters with an additional
    /// +1/+1 counter on it if it's a creature, it enters with an additional
    /// loyalty counter on it if it's a planeswalker".
    ///
    /// The types asked are the copy's, read after the copying: the copied
    /// permanent's copiable values (CR 707.2) with this list's own type
    /// changes applied (CR 707.9b), never the copier's printed types, which
    /// the copy replaced. Each clause asks for itself, so a copy of a
    /// permanent that is both a creature and a planeswalker takes both
    /// counters, and a copy of one that is neither takes none.
    AddCounterIf(baylee_core::types::TypeSet, crate::CounterKind, u16),
    /// Keeps the copier's own printed **static** abilities beside the
    /// copied ones ("except it has Sakashima's other abilities").
    ///
    /// CR 707.9a is the rule, and only half of it is reachable here. It
    /// says a copy effect may cause the copy to gain an ability as part of
    /// the copying process, **and** that the ability joins the copy's
    /// *copiable* values — so a second clone copying this one would copy it
    /// too. What the engine does is register the kept statics as the copy's
    /// own continuous effects, which delivers the first half and not the
    /// second: a Spark Double copying a Sakashima-that-became-a-Padeem gets
    /// Padeem's list.
    ///
    /// That limit is a type and not an oversight.
    /// `GameObject::own_abilities` is a `&'static [AbilityDef]`, so the
    /// concatenation of "what I copied" and "what I keep" is a list no
    /// object can hold; the copiable half waits on that field growing an
    /// owned form, and nothing in the pool can see the difference today.
    ///
    /// Only statics survive the trip, because a continuous effect is what
    /// the engine has to put them in.
    /// `combo_tests::every_copy_that_keeps_its_own_abilities_keeps_only_statics`
    /// is the bound, so a card whose other abilities are triggered or
    /// activated stops the build rather than losing them in silence.
    ///
    /// "Other" is the rest of the arithmetic: what is kept is every
    /// printed ability of the copier **except the copy ability itself**,
    /// or a Sakashima would arrive holding a second offer to copy
    /// something, having already taken one.
    KeepOtherAbilities,
    /// "…except it has '{T}: Add {U}.'" — the copy gains an ability as part
    /// of the copying process (CR 707.9a), carried as the continuous effect
    /// that grants it to the copy: a [`Modifier::GrantActivated`] or a
    /// [`Modifier::GrantTriggered`].
    ///
    /// Every ability printed *beside* a copy ability is overwritten by the
    /// copy (CR 707.2), so an ability the clause names has to travel inside
    /// the clause: written as a sibling it is gone the moment the copy is
    /// made. Three cards shipped that way and claimed
    /// `Coverage::Implemented` — Machine God's Effigy copied an Elf and
    /// tapped for {G} and never for {U}, Progenitor Mimic made no token, and
    /// Phantasmal Image survived being targeted. A card that prints the
    /// ability on its own *as well* (the Effigy, uncopied) keeps its sibling
    /// for that case and writes the grant for this one.
    ///
    /// The grant's filter is the copy itself, so the modifier has to be an
    /// ability the copy *has* — a static that reaches other objects ("other
    /// creatures you control get +1/+1") would land on the copy alone.
    ///
    /// Paid the way [`CopyMod::KeepOtherAbilities`] is paid, and with its
    /// limit: the ability applies to the copy and does not join its
    /// *copiable* values, so a second clone copying this one does not get
    /// it. The token and spell-copy doors reach no effect table and ignore
    /// it; nothing in the pool is copied "except it has …" through either.
    ///
    /// A reference rather than the modifier itself because a `Modifier` is
    /// the size of the `Cost` inside a grant, and every other variant here
    /// is a word or two.
    ///
    /// [`Modifier::GrantActivated`]: crate::static_ability::Modifier::GrantActivated
    /// [`Modifier::GrantTriggered`]: crate::static_ability::Modifier::GrantTriggered
    Grant(&'static crate::static_ability::Modifier),
    /// Sets the copy's copiable name ("except its name is …", CR 707.9b).
    SetName(&'static str),
    /// Retains the copier's prior copiable name ("except it keeps its name", CR 707.9b).
    KeepName,
    /// Sets the copy's copiable mana cost ("except its mana cost is …", CR 707.9b).
    SetManaCost(baylee_core::mana::ManaCost),
    /// Retains the copier's prior copiable mana cost (CR 707.9b).
    KeepManaCost,
    /// Replaces the copy's card types outright (CR 707.9b).
    SetTypes(baylee_core::types::TypeSet),
    /// Adds color(s) to the copy's copiable colors ("in addition to its other colors", CR 707.9b).
    AddColor(baylee_core::color::ColorSet),
    // --- lane "values" ---
    /// It has these subtypes and no others: "and he's a legendary Human
    /// Mercenary Villain creature" (Taskmaster), beside [`Self::SetTypes`]
    /// (CR 205.1a). Appended to preserve replay identities.
    SetSubtypes(&'static [baylee_core::ids::SubtypeId]),
    // --- end of lane "values" ---
    // Lane mixed2.
    /// "It enters with additional counters on it equal to the same number and
    /// kinds of counters the copied permanent has on it" (*Dominion
    /// Saboteur*). An entry action of the permanent that becomes the copy, so
    /// no copiable value; a copied token takes none.
    AddCountersOfCopied,
    // End of lane mixed2.
}

/// How many modes a modal spell's caster chooses (CR 700.2): the count
/// its instruction prints before the bulleted list.
///
/// A choice of more than one is announced as one set (CR 700.2a), no mode
/// twice (CR 700.2d), and the chosen modes are carried out in the order
/// they are printed, whatever order they were picked in (CR 608.2c).
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug, crate::Parts)]
pub struct ModeCount {
    /// The fewest modes that may be chosen.
    pub min: u8,
    /// The most, never more than the modes printed.
    pub max: u8,
}

impl ModeCount {
    /// "Choose one —".
    pub const ONE: Self = Self { min: 1, max: 1 };
    /// "Choose two —" (Cryptic Command).
    pub const TWO: Self = Self { min: 2, max: 2 };
    /// "Choose three —" (Mystic Confluence, Fiery Confluence).
    pub const THREE: Self = Self { min: 3, max: 3 };
    /// "Choose four —" (Planewide Celebration).
    pub const FOUR: Self = Self { min: 4, max: 4 };
    /// "Choose five —" (Unite the Coalition).
    pub const FIVE: Self = Self { min: 5, max: 5 };
    /// "Choose one or more —" (Farewell), and what spree means
    /// (CR 702.172a).
    pub const ONE_OR_MORE: Self = Self {
        min: 1,
        max: u8::MAX,
    };

    /// Whether only one mode is ever chosen: the spell carries a mode index
    /// rather than a set of them.
    #[must_use]
    pub const fn is_one(self) -> bool {
        self.min == 1 && self.max == 1
    }
}

/// "Choose one. If [condition] as you cast this spell, you may choose both
/// instead" (*Akroma's Will*), "choose one or more instead" (*Wail of the
/// Forgotten*). Lane "effects".
#[derive(Clone, Copy, PartialEq, Eq, Debug, crate::Parts)]
pub struct ModesInstead {
    /// What has to be true as the modes are chosen (CR 601.2b).
    pub condition: Condition,
    /// How many modes are chosen then, the printed count included where the
    /// card says "may".
    pub choose: ModeCount,
}

/// How many modes the controller of a [`crate::AbilityDef::ModalTriggered`]
/// chooses as the ability is put on the stack (CR 603.3c, 700.2b). The same
/// mode is never chosen twice (CR 700.2d), and an ability no mode is chosen
/// for is removed from the stack.
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug, crate::Parts)]
pub struct TriggerModes {
    /// The fewest modes that may be chosen: 0 for "choose up to", `None`
    /// where exactly `max` are.
    pub min: Option<u8>,
    /// The most, counted as the modes are chosen; never more than are
    /// printed.
    pub max: crate::Amount,
    /// "You may choose two": that many, or none.
    pub optional: bool,
    /// "Each mode must target a different player."
    pub different_players: bool,
}

impl TriggerModes {
    /// "Choose one —".
    pub const ONE: Self = Self {
        min: Some(1),
        max: crate::Amount::Fixed(1),
        optional: false,
        different_players: false,
    };

    /// "Choose up to `max` —".
    #[must_use]
    pub const fn up_to(max: crate::Amount) -> Self {
        Self {
            min: Some(0),
            max,
            ..Self::ONE
        }
    }

    /// "Choose one or more —", and "choose one or both —".
    #[must_use]
    pub const fn one_to(max: crate::Amount) -> Self {
        Self {
            min: Some(1),
            max,
            ..Self::ONE
        }
    }

    /// "Choose two —".
    #[must_use]
    pub const fn exactly(max: crate::Amount) -> Self {
        Self {
            min: None,
            max,
            ..Self::ONE
        }
    }
}

/// One mode of a [`crate::AbilityDef::ModalSpell`].
#[derive(Clone, Copy, PartialEq, Eq, Debug, crate::Parts)]
pub struct SpellMode {
    /// Effect operations of this mode.
    pub effects: &'static [crate::effect::Effect],
    /// Target requirement of this mode.
    ///
    /// A mode targets for itself, and it states a count as well as a filter:
    /// Inspirit, Flagship Vessel puts a counter "on **up to one** other
    /// target artifact", and read as exactly one that trigger vanishes off
    /// the stack on a board with no other artifact on it.
    pub targets: Option<crate::effect::TargetReq>,
    /// A second instance of the word "target" in this mode, as on
    /// [`crate::AbilityDef::Spell::second_targets`] (CR 115.3, CR 603.3d):
    /// Archdruid's Charm's "Put a +1/+1 counter on target creature you
    /// control. It deals damage equal to its power to target creature you
    /// don't control", or Ayula, Queen Among Bears' modal trigger fight mode.
    pub second_targets: Option<crate::effect::TargetReq>,
    /// Cost override for this mode (overload); `None` = the printed cost.
    pub cost_override: Option<baylee_core::mana::ManaCost>,
    /// The cost printed before this mode's effect, paid on top of the
    /// spell's when the mode is chosen (CR 700.2h): spree's "+ {1} —"
    /// (CR 702.172a). Several chosen modes pay every one of theirs. Not an
    /// alternative cost: a spell cast for one — without paying its mana
    /// cost, say — still has these added to it (CR 118.9d, 601.2f).
    pub additional_cost: Option<baylee_core::mana::ManaCost>,
    /// Escalate (CR 702.120a): [`Self::additional_cost`] is owed for each mode
    /// chosen beyond the first, so the first of a set pays none. Every mode of
    /// such a spell says so, with the same cost.
    pub escalate: bool,
    /// How many pawprint symbols this mode lists (CR 700.2i): what it takes
    /// of the "up to five {P} worth of modes" that [`ModeCount::max`] then
    /// counts. 0 for a mode with a bullet, and all modes of an ability have
    /// some or none has.
    pub pawprints: u8,
}

// `escalate` and `pawprints` are hashed only when set, so that the definitions
// written before them keep theirs.
impl core::hash::Hash for SpellMode {
    fn hash<H: core::hash::Hasher>(&self, state: &mut H) {
        self.effects.hash(state);
        self.targets.hash(state);
        self.second_targets.hash(state);
        self.cost_override.hash(state);
        self.additional_cost.hash(state);
        if self.escalate {
            self.escalate.hash(state);
        }
        if self.pawprints != 0 {
            // Not to be taken for `escalate`.
            b'P'.hash(state);
            self.pawprints.hash(state);
        }
    }
}

// lane triggers2
impl AbilityDef {
    /// Where this ability is activated, or `None` for one that isn't. Every
    /// kind of ability answers here, so that a new one cannot be forgotten.
    #[must_use]
    pub const fn activation_zone(&self) -> Option<ActivationZone> {
        match self {
            Self::Activated { zone, .. }
            | Self::ActivatedConditional { zone, .. }
            | Self::ModalActivated { zone, .. } => Some(*zone),
            // CR 702.84a, 702.141a.
            Self::Unearth { .. } | Self::Encore { .. } => Some(ActivationZone::Graveyard),
            // CR 606.3: of a permanent its player controls.
            Self::Loyalty { .. } => Some(ActivationZone::Battlefield),
            Self::Unimplemented
            | Self::StartYourEngines
            | Self::Spell { .. }
            | Self::Triggered { .. }
            | Self::Ward { .. }
            | Self::Toxic { .. }
            | Self::SagaChapter { .. }
            | Self::Prepared { .. }
            | Self::Echo { .. }
            | Self::Static(_)
            | Self::Replacement(_)
            | Self::ModalSpell { .. }
            // Exiled from the hand as a special action (CR 702.62a, 116.2f).
            | Self::Suspend { .. }
            | Self::CopyOnEnterUntilEot { .. }
            | Self::CopyOnEnter { .. }
            | Self::ModalTriggered { .. }
            | Self::PerExtraTargetCost(_)
            | Self::Splice { .. }
            | Self::Awaken { .. }
            | Self::Champion { .. }
            | Self::Modal { .. }
            | Self::WardWaterbend { .. } => None,
        }
    }
}

/// Which event a trigger-modifying rule cares about.
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug, crate::Parts)]
pub enum TriggerEventKind {
    /// A permanent entering the battlefield.
    EntersBattlefield,
    /// Any event.
    Any,
    /// One or more creatures being declared as attackers (*Wulfgar of Icewind
    /// Dale*, *Isshin, Two Heavens as One*). Appended to preserve replay identities.
    Attack,
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::static_ability::{Layer, Modifier, ReplacementRule, StaticAbility};

    const NOTHING: &[Effect] = &[];
    const TEST_MANA: &[Effect] = &[Effect::mana(crate::ManaColor::Green, 1)];

    fn activated(mana_ability: bool) -> AbilityDef {
        AbilityDef::Activated {
            cost: crate::cost::Cost::TAP,
            effects: TEST_MANA,
            targets: None,
            second_targets: None,
            third_targets: None,
            timing: ActivationTiming::InstantSpeed,
            mana_ability,
            zone: ActivationZone::Battlefield,
            limit: ActivationLimit::Unlimited,
            x_value: crate::ActivationX::Any,
            cost_reduction: None,
        }
    }

    fn conditional(mana_ability: bool) -> AbilityDef {
        AbilityDef::ActivatedConditional {
            cost: crate::cost::Cost::TAP,
            effects: TEST_MANA,
            targets: None,
            second_targets: None,
            third_targets: None,
            timing: ActivationTiming::InstantSpeed,
            mana_ability,
            zone: ActivationZone::Battlefield,
            condition: Condition::ControlCount(&crate::Filter::ARTIFACT, 3),
            limit: ActivationLimit::Unlimited,
            x_value: crate::ActivationX::Any,
            cost_reduction: None,
        }
    }

    /// CR 702.29a is the definition, read as a shape: "[Cost], Discard this
    /// card: Draw a card", from the hand. Each neighbour that shares all but
    /// one half is not cycling: another effect (Trumpeting Carnosaur's
    /// damage), another zone, a cost that keeps the card.
    #[test]
    fn only_discard_this_card_draw_a_card_from_the_hand_is_cycling() {
        use crate::cost::{Cost, CostPart};
        use crate::effect::{Amount, TargetSpec};
        const DISCARD: Cost = Cost {
            mana: baylee_core::mana::ManaCost::ZERO,
            parts: &[CostPart::DiscardSelf],
        };
        const DRAW: &[Effect] = &[Effect::draw(1)];
        const DAMAGE: &[Effect] = &[Effect::DealDamage {
            amount: Amount::Fixed(3),
            target: TargetSpec::Object(&crate::Filter::CREATURE),
        }];
        let ability = |cost, effects, zone| AbilityDef::Activated {
            cost,
            effects,
            targets: None,
            second_targets: None,
            third_targets: None,
            timing: ActivationTiming::InstantSpeed,
            mana_ability: false,
            zone,
            limit: ActivationLimit::Unlimited,
            x_value: crate::ActivationX::Any,
            cost_reduction: None,
        };
        assert!(ability(DISCARD, DRAW, ActivationZone::Hand).is_cycling());
        assert!(!ability(DISCARD, DAMAGE, ActivationZone::Hand).is_cycling());
        assert!(!ability(DISCARD, DRAW, ActivationZone::Battlefield).is_cycling());
        assert!(!ability(crate::cost::Cost::FREE, DRAW, ActivationZone::Hand).is_cycling());
        assert!(!activated(false).is_cycling());
    }

    /// Typecycling (CR 702.29e-f) searches the library and puts the card into
    /// hand at instant speed, which is cycling; sorcery-speed transmute (CR
    /// 702.53a) is not cycling even though it has the same search effect.
    #[test]
    fn typecycling_to_hand_is_cycling_while_sorcery_transmute_is_not() {
        use crate::cost::{Cost, CostPart};
        use crate::effect::Find;
        const DISCARD: Cost = Cost {
            mana: baylee_core::mana::ManaCost::ZERO,
            parts: &[CostPart::DiscardSelf],
        };
        const SEARCH_HAND: &[Effect] = &[Effect::SearchLibrary {
            filter: &crate::Filter::BASIC_LAND,
            finds: &[Find::HAND],
            optional: false,
        }];
        const SEARCH_BATTLEFIELD: &[Effect] = &[Effect::SearchLibrary {
            filter: &crate::Filter::BASIC_LAND,
            finds: &[Find::BATTLEFIELD],
            optional: false,
        }];
        const SEARCH_TWO: &[Effect] = &[Effect::SearchLibrary {
            filter: &crate::Filter::BASIC_LAND,
            finds: &[Find::HAND, Find::HAND],
            optional: false,
        }];
        const OPTIONAL_SEARCH: &[Effect] = &[Effect::SearchLibrary {
            filter: &crate::Filter::BASIC_LAND,
            finds: &[Find::HAND],
            optional: true,
        }];
        let hand_ability = |effects, timing| AbilityDef::Activated {
            cost: DISCARD,
            effects,
            targets: None,
            second_targets: None,
            third_targets: None,
            timing,
            mana_ability: false,
            zone: ActivationZone::Hand,
            limit: ActivationLimit::Unlimited,
            x_value: crate::ActivationX::Any,
            cost_reduction: None,
        };
        assert!(hand_ability(SEARCH_HAND, ActivationTiming::InstantSpeed).is_cycling());
        assert!(!hand_ability(SEARCH_HAND, ActivationTiming::SorcerySpeed).is_cycling());
        assert!(!hand_ability(SEARCH_BATTLEFIELD, ActivationTiming::InstantSpeed).is_cycling());
        assert!(!hand_ability(SEARCH_TWO, ActivationTiming::InstantSpeed).is_cycling());
        assert!(!hand_ability(OPTIONAL_SEARCH, ActivationTiming::InstantSpeed).is_cycling());
    }

    /// CR 605.1 makes a mana ability the exception, and the flag is the
    /// whole difference: an ability read as one skips the stack, where an
    /// opponent can no longer respond to it, and an ability wrongly read as
    /// an ordinary one cannot be activated while a cost is being paid.
    ///
    /// Both arms are the point. `ActivatedConditional` is the same ability
    /// with a precondition on it — Mox Opal's three artifacts — and six readers
    /// across the engine, the client and the lints once matched only the
    /// unconditional twin, so a conditional mana ability answered "no" to
    /// every one of them.
    #[test]
    fn a_mana_ability_is_read_the_same_through_both_of_its_doors() {
        assert!(activated(true).is_mana_ability());
        assert!(
            conditional(true).is_mana_ability(),
            "the conditional twin is the one that gets forgotten"
        );
        assert!(!activated(false).is_mana_ability());
        assert!(!conditional(false).is_mana_ability());
    }

    /// And nothing else is one, whatever it does. A mana ability is an
    /// *activated* ability by CR 605.1a — a triggered ability that produces
    /// mana is a triggered mana ability only under 605.1b, which this pool
    /// does not have a shape for, and a spell that adds mana uses the stack
    /// like any other spell.
    #[test]
    #[allow(clippy::too_many_lines)]
    fn no_other_kind_of_ability_is_a_mana_ability() {
        let others = [
            AbilityDef::Unimplemented,
            AbilityDef::Spell {
                effects: NOTHING,
                targets: None,
                second_targets: None,
                third_targets: None,
                condition: None,
            },
            AbilityDef::Triggered {
                trigger: Trigger::ETB,
                effects: NOTHING,
                targets: None,
                second_targets: None,
                third_targets: None,
                zone: TriggerZone::Battlefield,
                once_per_turn: false,
                condition: None,
                resolves_if_targets_illegal: false,
            },
            AbilityDef::Ward { mana: 2 },
            AbilityDef::SagaChapter {
                chapter: 1,
                effects: NOTHING,
                targets: None,
            },
            AbilityDef::Prepared {
                card: baylee_core::ids::CardIndex::new(1),
                face: 0,
            },
            AbilityDef::Echo {
                cost: baylee_core::mana::ManaCost::ZERO,
            },
            AbilityDef::Static(StaticAbility {
                source_zone: crate::ZoneRef::Battlefield,
                layer: Layer::Ability,
                filter: crate::Filter::This,
                modifier: Modifier::GrantActivated {
                    cost: crate::cost::Cost::TAP,
                    effects: NOTHING,
                    // A *granted* mana ability, and the ability granting it
                    // is still not one itself.
                    mana_ability: true,
                },
                condition: None,
            }),
            AbilityDef::Replacement(ReplacementRule::DoubleTokenCreation {
                controller_filter: &crate::Filter::Any,
            }),
            AbilityDef::ModalSpell {
                modes: &[],
                choose: ModeCount::ONE,
            },
            AbilityDef::Suspend {
                counters: 3,
                cost: baylee_core::mana::ManaCost::ZERO,
            },
            AbilityDef::CopyOnEnterUntilEot {
                target: crate::effect::TargetSpec::Object(&crate::Filter::CREATURE),
                mods: &[],
            },
            AbilityDef::CopyOnEnter {
                target: crate::effect::TargetSpec::Object(&crate::Filter::CREATURE),
                mods: &[],
            },
            AbilityDef::Loyalty {
                cost: 1,
                effects: NOTHING,
                targets: None,
                second_targets: None,
                third_targets: None,
            },
            AbilityDef::ModalTriggered {
                trigger: Trigger::ETB,
                modes: &[],
                restriction: crate::ModalRestriction::None,
                zone: TriggerZone::Battlefield,
                once_per_turn: false,
                condition: None,
                choose: &TriggerModes::ONE,
            },
            AbilityDef::Unearth {
                cost: crate::cost::Cost::FREE,
            },
            AbilityDef::Encore {
                cost: crate::cost::Cost::FREE,
            },
            AbilityDef::Splice {
                onto: &crate::Filter::INSTANT_OR_SORCERY,
                cost: crate::cost::Cost::FREE,
            },
            AbilityDef::Awaken {
                count: 3,
                cost: crate::cost::Cost::FREE,
            },
            AbilityDef::Champion {
                filter: &crate::Filter::CREATURE,
            },
        ];
        for ability in others {
            assert!(
                !ability.is_mana_ability(),
                "{ability:?} answered that it is a mana ability"
            );
        }
    }

    /// `Trigger::ETB` is the spelling most cards use, and it is an alias
    /// rather than a kind of its own: "when **this** enters". A card
    /// reaching for it must get the self-filter, because the same variant
    /// with a wider filter is "whenever *another* creature enters" — a
    /// different card.
    #[test]
    fn the_enters_alias_is_about_the_permanent_itself() {
        assert_eq!(
            Trigger::ETB,
            Trigger::EntersBattlefield(&crate::Filter::This)
        );
        assert_ne!(
            Trigger::ETB,
            Trigger::EntersBattlefield(&crate::Filter::CREATURE),
            "a filter that is not the source is another trigger entirely"
        );
    }
}
