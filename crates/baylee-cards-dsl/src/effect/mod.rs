//! Effect operations — the spell/ability effect vocabulary (v1).
//!
//! Operations are data; the engine interprets them. Anything not
//! expressible here is either an M2 primitive (continuous durations, copy,
//! phases) or a candidate for a flagged `// NOT SUPPORTED:` in the card.

use crate::KeywordSet;
use crate::cost::CostPart;
use crate::filter::Filter;
use baylee_core::color::ColorSet;
use baylee_core::ids::SubtypeId;
use baylee_core::mana::{ManaColor, ManaCost};
use baylee_core::types::{SupertypeSet, TypeSet};

mod amount;
mod counters;
mod division;
mod entry;
mod hidden;
mod mana;
mod play;
mod search;
mod state;
mod target_count;
mod target_total;
mod targets;
mod verbs;

pub use amount::*;
pub use counters::*;
pub use division::*;
pub use entry::*;
pub use hidden::*;
pub use mana::*;
pub use play::*;
pub use search::*;
pub use state::*;
pub use target_total::*;
pub use targets::*;

/// A damage prevention or replacement instruction sequence that commits
/// immediate effects without suspending (CR 615.5). Choices introduced by
/// other replacement effects belong to the game's ordinary counter, life,
/// draw, entry or graveyard-order queues.
#[derive(Clone, Copy, Debug, Eq, PartialEq, Hash, crate::Parts)]
pub struct DamageRider(&'static [Effect]);

impl DamageRider {
    const fn is_valid_op(op: &Effect) -> bool {
        matches!(
            op,
            Effect::GainLife { .. }
                | Effect::AddCounterSource { .. }
                | Effect::AddCounterFilter { .. }
                | Effect::AddCounterDamagedObject { .. }
                | Effect::RemoveCounterSelf { .. }
                | Effect::ExileTop { .. }
                | Effect::Mill { .. }
                | Effect::CreateTokenN { .. }
                | Effect::Rad { .. }
                | Effect::DrawCardsFor { .. }
                | Effect::ShuffleDamagedObjectIntoLibrary
                | Effect::DealDamageToEventSourceOrController { .. }
        )
    }

    /// Build a printed single-instruction rider. Card definitions check this
    /// at compile time.
    ///
    /// # Panics
    /// If the operation needs its own resolution continuation.
    #[must_use]
    pub const fn new(op: &'static [Effect; 1]) -> Self {
        assert!(
            Self::is_valid_op(&op[0]),
            "a damage rider must commit an immediate instruction"
        );
        Self(op.as_slice())
    }

    /// Build a multi-instruction damage rider (*Szadek*, *Sekki*, *New Way
    /// Forward*). Card definitions check every instruction at compile time.
    ///
    /// # Panics
    /// If `ops` is empty or any operation needs its own resolution continuation.
    #[must_use]
    pub const fn sequence(ops: &'static [Effect]) -> Self {
        assert!(
            !ops.is_empty(),
            "a damage rider must contain at least one op"
        );
        let mut i = 0;
        while i < ops.len() {
            assert!(
                Self::is_valid_op(&ops[i]),
                "every damage rider operation must commit immediately"
            );
            i += 1;
        }
        Self(ops)
    }

    /// Queue the follow-up for "When damage is prevented this way".
    /// The trigger remembers the source and amount of the prevented damage.
    ///
    /// # Panics
    /// If this is not a single untargeted trigger remembering the source.
    #[must_use]
    pub const fn when_prevented(op: &'static [Effect; 1]) -> Self {
        assert!(matches!(
            op[0],
            Effect::ReflexiveTrigger {
                when: ReflexiveWhen::Always,
                once: true,
                condition: None,
                targets: None,
                remember: TriggerRemember::EventObject,
                ..
            }
        ));
        Self(op.as_slice())
    }

    /// The printed instructions for execution and DSL traversal.
    #[must_use]
    pub const fn instruction(self) -> &'static [Effect] {
        self.0
    }
}

/// Where a damage-redirection instruction sends damage.
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug, crate::Parts)]
pub enum DamageRedirectTo {
    /// The exact source permanent of the resolving ability.
    ThisObject,
    /// The instruction's chosen target.
    Target(TargetSpec),
    /// The controller of the source dealing the damage.
    DamagingSourceController,
}

/// UI / rules prompt classification for [`Effect::ChooseNumberEx`], mapped onto
/// existing `Pending::ChooseNumber` `NumberPrompt` variants with zero wire changes.
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug, crate::Parts)]
pub enum NumberChoiceKind {
    /// Plain bounded or unbounded numeric choice (`NumberPrompt::Choice`).
    Choice,
    /// Variable energy counter payment (`NumberPrompt::EnergyPayment`, `CR 107.14`).
    EnergyPayment,
    /// Variable generic mana payment (`NumberPrompt::VariableManaPayment`, `CR 605.3a`).
    ManaPayment,
}

/// Variable resource paid equal to the chosen number in [`Effect::ChooseNumberEx`].
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug, crate::Parts)]
pub enum VariablePayKind {
    /// Pay `N` energy counters (`{E}`, `CR 107.14`).
    Energy,
    /// Pay `{N}` generic mana from the chooser's floating mana pool (`CR 118.3`).
    GenericMana,
    /// Pay `N` life (`CR 118.3`, `CR 119.4`, `CR 119.8`).
    Life,
}

/// Which object(s) [`Effect::MoveAndModify`] moves onto the battlefield.
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug, crate::Parts)]
pub enum MoveSubject {
    /// Resolve `TargetSpec` (`ThisObject`, `EventObject`, `Object(...)`,
    /// `CardInGraveyard(...)`, etc.) from the current resolution.
    Target(TargetSpec),
    /// Every object matching `filter` in `zone` in canonical zone order.
    AllInZone {
        /// Zone(s) scanned in canonical order.
        zone: ZoneSel,
        /// Filter each candidate must match in that zone.
        filter: &'static Filter,
    },
    // Lane "zones", 22.12.2026.
    /// "Return this card and target land card …": the source, while it is
    /// still the card the ability came from, and every surviving target,
    /// moved as one event.
    SourceAndTargets(TargetSpec),
    // 02.01.2027.
    /// "Put that card onto the battlefield", said of a permanent that left it:
    /// the card of the event in the public zone it went to (CR 400.7), which
    /// is exile when something sent it there instead. A card that has moved
    /// on since is another object and stays where it is.
    EventObjectWhereItWent,
}

/// Action taken on the moved permanent if the source permanent of
/// [`Effect::MoveAndModify`] later leaves the battlefield (*Animate Dead*,
/// *Dance of the Dead*, *Necromancy*).
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug, crate::Parts)]
pub enum SourceLeaveAction {
    /// The permanent's controller sacrifices it.
    Sacrifice,
    /// Exile the permanent.
    Exile,
}

/// The future event observed by an independent one-shot delayed ability.
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug, crate::Parts)]
pub enum DelayedObservation {
    /// The watched permanent leaves the battlefield or becomes untapped.
    LeavesBattlefieldOrUntaps,
    /// The ability's controller loses control of the watched permanent,
    /// including its departure while that player controls it.
    YouLoseControl,
}

/// Combat events supported by recurring, resolution-created observers.
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug, crate::Parts)]
pub enum CombatWatchEvent {
    /// A creature becomes a blocker, once per declaration rather than per pair.
    Blocks,
    /// An attacking creature becomes unblocked after blockers are declared.
    AttacksAndIsntBlocked,
}

/// Which object(s) from the current resolution a reflexive or delayed trigger
/// captures as its event binding (`TargetSpec::EventObject`, LKI power/toughness,
/// mana value, controller) when created (CR 603.7c, CR 603.12).
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug, crate::Parts)]
pub enum TriggerRemember {
    /// No remembered object from the creating resolution (an event-based delayed
    /// trigger may still bind the future event's own object when it fires).
    None,
    /// The source incarnation of the resolving spell or ability.
    Source,
    /// The first surviving chosen target of the resolving spell or ability.
    FirstTarget,
    /// Register or queue one trigger separately for each surviving chosen target.
    EachTarget,
    /// The resolving ability's own `EventObject`.
    EventObject,
    /// The resolving ability's `EventSubject`.
    EventSubject,
    /// Register or queue one trigger separately for each token created earlier
    /// in this resolution (`ThisWayEntry::CreatedToken`).
    EachCreatedToken,
    /// The object(s) sacrificed earlier in this resolution (by cost or effect),
    /// preserving departure LKI power/toughness/controller.
    SacrificedObject,
    /// Register or queue one trigger separately for each card exiled earlier in
    /// this resolution (`ThisWayEntry::Exiled`).
    EachExiledThisWay,
    /// Both the surviving chosen targets and the object(s) sacrificed to pay
    /// this spell/ability's cost or effect, captured together for one delayed
    /// trigger (*Rescue from the Underworld*, CR 603.7a). Appended to preserve
    /// replay identities.
    TargetAndSacrificed,
    /// The controller of the first chosen target as it last existed when this
    /// resolution began (`CR 608.2h`), bound as the delayed trigger's
    /// `PlayerRel::EventPlayer`, with no object: Arcane Denial's "Its
    /// controller may draw up to two cards at the beginning of the next
    /// turn's upkeep" after the spell it named was countered, a countered
    /// copy that ceased to exist (`CR 707.10a`) included. Nothing is
    /// registered when that player has left the game (`CR 800.4a`).
    /// Appended to preserve replay identities.
    TargetController,
    // Lane "effects".
    /// Everything targeted, in one trigger that handles all of it together
    /// ("those planeswalkers phase out at the beginning of the next end
    /// step"), where [`Self::EachTarget`] makes one trigger for each.
    /// [`Effect::WithRememberedObjects`] says what happens to them.
    TargetsTogether,
    // Lane "targets", spelled as lane triggers2 spells it.
    /// How many, counted once as the trigger is made (CR 608.2h) and read by
    /// it as [`Amount::EventAmount`]: "you gain 1 life for each creature
    /// returned to your hand this way".
    Counting(&'static Amount),
    /// The cards the reveal this stands in has found (`Effect::RevealUntilThen`),
    /// in one trigger about all of them: "sacrifice those lands at the
    /// beginning of your next end step" (Will Riker, First in the Field), with
    /// [`Effect::SacrificeDelayedObjects`]. None found, none made. Appended to
    /// preserve replay identities.
    FoundTogether,
}

/// What gates an on-resolution reflexive stack trigger (CR 603.12).
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug, crate::Parts)]
pub enum ReflexiveWhen {
    /// Fires unconditionally as this instruction resolves ("When …" / immediate
    /// reflexive trigger inside a resolved branch, CR 603.12).
    Always,
    /// Fires when the resolution caused a [`ReflexiveEvent`].
    Event(ReflexiveEvent),
    /// Fires when the resolution recorded at least one matching [`ThisWay`]
    /// action ("when one or more … this way" with `once: true`, or "whenever a
    /// … this way" per occurrence with `once: false`, CR 603.12a).
    ThisWay(ThisWay),
    /// Fires when the resolution tapped at least one permanent matching the
    /// filter (`ThisWayEntry::Tapped`).
    Tapped(&'static Filter),
    // Lane "triggers", appended to preserve replay identities.
    /// Fires once where the amount is at least one as this instruction
    /// resolves, and keeps it as [`Amount::EventAmount`]: "roll a d20. When
    /// you do, … where X is the result", "when you pay this cost one or
    /// more times, … that many".
    Number(Amount),
}

/// Which step of a turn a delayed triggered ability (`Effect::RegisterDelayedTrigger`)
/// waits for (CR 603.7).
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug, crate::Parts)]
pub enum DelayedStep {
    /// Beginning of the upkeep step (CR 503.1).
    Upkeep,
    /// Beginning of the draw step (CR 504.2).
    Draw,
    /// Beginning of the next main phase (precombat or postcombat, CR 505.1).
    MainPhase,
    /// Beginning of combat step (CR 507.1).
    CombatBegin,
    /// Beginning of the end of combat step (CR 511.1).
    CombatEnd,
    /// Beginning of the end step (CR 513.1).
    EndStep,
    /// Beginning of the cleanup step (CR 514.3a).
    Cleanup,
}

/// Lifetime and firing multiplicity of an event-driven delayed triggered ability
/// (CR 603.7b–c).
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug, crate::Parts)]
pub enum DelayedDuration {
    /// Fires at most once, whenever the event next occurs (no turn limit, CR 603.7b).
    OneShot,
    /// Fires at most once during the current turn, expiring at cleanup (CR 603.7b).
    OneShotThisTurn,
    /// Fires each time the event occurs during the current turn, expiring at cleanup (CR 603.7c).
    ThisTurn,
    /// Fires each time the event occurs during the current combat phase, expiring at end of combat.
    ThisCombat,
    /// Fires each time the event occurs until the controller's next turn begins.
    UntilYourNextTurn,
    /// Fires each time the event occurs for the rest of the game (or until a watched
    /// battlefield incarnation leaves, CR 400.7).
    Indefinitely,
}

/// When a delayed triggered ability registered by [`Effect::RegisterDelayedTrigger`]
/// triggers (CR 603.7).
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug, crate::Parts)]
pub enum DelayedTriggerWhen {
    /// At the beginning of a named step (CR 603.7a).
    AtStep {
        /// Which step begins.
        step: DelayedStep,
        /// Whose turn the step must belong to (`None` = the next such step of
        /// any turn; `Some(PlayerRel::You)` = your next such step; etc.).
        whose: Option<PlayerRel>,
        /// If `true`, expires at cleanup if the step was not reached this turn
        /// ("at end of combat this turn", CR 603.7b).
        this_turn_only: bool,
        /// If `true`, triggers every time that step begins rather than only once.
        recurring: bool,
    },
    /// When/whenever a [`crate::Trigger`] event occurs (CR 603.7a–c).
    ///
    /// When `watch` names an object (e.g. `FirstTarget`, `Source`,
    /// `EachCreatedToken`), `Filter::This` inside `trigger` refers to that exact
    /// watched incarnation, and if that incarnation leaves the battlefield
    /// without satisfying `trigger`, a battlefield watch expires per CR 400.7.
    OnTrigger {
        /// Trigger event matched against future game events.
        trigger: &'static crate::Trigger,
        /// Optional watched object(s); registers one delayed watch per resolved
        /// object when `EachTarget` / `EachCreatedToken` / `EachExiledThisWay`.
        watch: TriggerRemember,
        /// Whether it fires once or repeatedly, and when it expires.
        duration: DelayedDuration,
    },
    /// One-shot state/control observation on a watched permanent (e.g. leaves
    /// battlefield or untaps, or controller loses control).
    OnObservation {
        /// Watched permanent(s).
        watch: TriggerRemember,
        /// Observation condition.
        observation: DelayedObservation,
        /// Expire at cleanup if unobserved this turn.
        this_turn_only: bool,
    },
}

/// Delayed cleanup scheduled for tokens created by [`Effect::CreateTokenCopy`]
/// or [`Effect::ChooseAndCreateTokenCopy`] (CR 603.7).
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug, crate::Parts)]
pub enum CopyCleanup {
    /// No delayed cleanup; the token remains on the battlefield indefinitely.
    None,
    /// Sacrifice the created token(s) at the beginning of the next end step
    /// (Kiki-Jiki, Fable of the Mirror Breaker).
    SacrificeAtNextEndStep,
    /// Exile the created token(s) at the beginning of the next end step
    /// (Twinflame, Heat Shimmer, Feldon).
    ExileAtNextEndStep,
    /// Sacrifice the created token(s) at end of combat this turn.
    SacrificeAtEndOfCombat,
    /// Exile the created token(s) at end of combat this turn (Electroduplicate,
    /// Delina,riad-like combat copies).
    ExileAtEndOfCombat,
}

/// Repeat-selection restriction on [`Effect::ChooseOneRestricted`]
/// (`CR 700.2i`, `CR 400.7`; *Demonic Pact*, *Henrika Domnathi*).
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug, crate::Parts)]
pub enum ModalRestriction {
    /// No repeat restriction — any mode may be chosen each time.
    None,
    /// Each mode may be chosen at most once per turn on this permanent
    /// incarnation; cleared at end of turn.
    OncePerTurn,
    /// Each mode may be chosen at most once on this permanent incarnation
    /// ("choose one that hasn't been chosen"); cleared on zone change per
    /// `CR 400.7`.
    OncePerPermanent,
    // Lane effects2.
    /// No repeat restriction, and the mode is chosen at random among those
    /// that can be chosen ("choose one at random") unless the condition
    /// holds as the choice is made: then the controller chooses. [`None`] is
    /// always at random.
    AtRandomUnless(Option<&'static crate::ability::Condition>),
}

/// A single effect operation.
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug, crate::Parts)]
#[part(Effect)]
pub enum Effect {
    /// Execute instructions for each exact graveyard card left by a creature
    /// this source damaged that died this turn, naming it as `EventObject`.
    ForEachCreatureDamagedBySourceThatDiedThisTurn {
        /// Instructions for each still-present graveyard incarnation.
        effects: &'static [Effect],
    },
    /// Grant this non-targeting triggered ability only if it is absent.
    GrantTriggeredIfAbsent {
        /// Affected permanent.
        target: TargetSpec,
        /// Trigger event of the granted ability.
        trigger: crate::Trigger,
        /// Instructions of the granted ability.
        effects: &'static [Effect],
        /// Lifetime of the grant.
        duration: crate::Duration,
    },
    /// The named player may choose a matching permanent and gain control of it.
    PlayerMayGainControl {
        /// Player choosing and receiving control.
        player: PlayerRel,
        /// Permitted objects, evaluated from this ability's controller.
        filter: &'static Filter,
        /// Lifetime of the control effect.
        duration: crate::Duration,
    },
    /// Sacrifice the required number, or all available if fewer exist, then
    /// execute the fallback only when the full number could not be sacrificed.
    SacrificeNOrElse {
        /// Permanents the resolving player may sacrifice.
        filter: &'static Filter,
        /// Required number.
        count: u8,
        /// Instructions after an incomplete sacrifice.
        otherwise: &'static [Effect],
    },
    /// Deal damage whose matching current recipients cannot prevent or redirect it.
    DealDamageWithoutPreventionOrRedirection {
        /// Damage amount.
        amount: Amount,
        /// Initial damage recipients.
        target: TargetSpec,
        /// Criterion reread against the recipient after every redirection.
        recipients: &'static Filter,
    },
    /// Prevent damage to this Aura's exact enchanted permanent without targeting it.
    PreventNextDamageToAttached {
        /// Finite shield capacity, until cleanup.
        amount: Amount,
    },
    /// Observe matching future combat events repeatedly for the current turn.
    WheneverCombatEventThisTurn {
        /// Event being observed.
        event: CombatWatchEvent,
        /// Creatures that cause the trigger, read when the event occurs.
        filter: &'static Filter,
        /// End the observer when the current combat ends, rather than at cleanup.
        this_combat_only: bool,
        /// Targets announced separately for each delayed trigger.
        targets: Option<TargetReq>,
        /// Instructions of each delayed trigger.
        effects: &'static [Effect],
    },
    /// Execute instructions separately for every surviving exact target.
    ForEachTarget {
        /// The current target is `EventObject` and its controller is `EventPlayer`.
        effects: &'static [Effect],
    },
    /// Draw cards, then discard only cards actually drawn by this instruction (CR 614.11b).
    DrawThenDiscardDrawn {
        /// Number of individual draws.
        draw: Amount,
        /// Number to discard, or all eligible cards if fewer remain.
        discard: u8,
    },
    /// Exile the top card unseen, then return that exact card at your next end step.
    ExileTopFaceDownUntilYourNextEndStep,
    /// Exile the triggering discard's exact successor only from your graveyard.
    ExileDiscardedCardFromYourGraveyard,

    /// Exchange the groups of creatures blocking two targeted attackers.
    ExchangeBlockersOfTargetAttackers,
    /// Register a prospective one-shot trigger, with separate exact watched
    /// and affected battlefield objects (CR 603.7).
    CreateDelayedObserver {
        /// Object whose future events are observed.
        watch: TargetSpec,
        /// Event that triggers the delayed ability.
        when: DelayedObservation,
        /// Object named by `EventObject` when the delayed ability resolves.
        about: TargetSpec,
        /// Instructions of the delayed ability.
        effects: &'static [Effect],
    },
    /// Prevent this ability source's next damage event to each indicated player this turn.
    PreventNextDamageFromSource {
        /// Protected players, bound when this resolves.
        to: PlayerRel,
        /// Restrict prevention to combat damage.
        combat_only: bool,
    },
    /// Redirect matching combat damage to you for the rest of this turn.
    RedirectCombatDamageToYouThisTurn {
        /// Sources read when damage occurs.
        by: &'static Filter,
        /// New damage recipient, bound when this resolves if a permanent.
        to: DamageRedirectTo,
    },
    /// Deal damage simultaneously to both independently announced target groups.
    DealDamageToBothTargetInstances {
        /// Damage dealt to every recipient of either group.
        amount: Amount,
    },
    /// Redirect the targeted source's damage for the rest of this turn.
    RedirectTargetSourceDamageThisTurn {
        /// The source whose damage is redirected.
        source: TargetSpec,
        /// Only redirect damage that would be dealt to this ability's controller.
        only_to_you: bool,
        /// Destination of the redirected damage.
        to: DamageRedirectTo,
    },
    /// Choose a source, then redirect its next damage to you to the target.
    RedirectNextChosenSourceDamageToTarget {
        /// Recipient of redirected damage.
        target: TargetSpec,
    },
    /// Choose a source and reflect its next damage to you to its controller.
    ReflectNextChosenSourceDamage,
    /// Prevent damage to the target from spells or abilities targeting it this turn.
    PreventDamageFromTargetingCausesThisTurn {
        /// The protected permanent.
        target: TargetSpec,
    },
    /// Copy this resolving spell under the indicated player's control.
    CopyResolvingSpell {
        /// Controller of the copy and its new-target decisions.
        controller: PlayerRel,
    },
    /// Perform these instructions only if this spell was cast from a graveyard.
    IfCastFromGraveyard {
        /// The instructions for a graveyard cast.
        effects: &'static [Effect],
    },
    /// Put this exact source onto the battlefield under its owner's control.
    PutSelfOntoBattlefield,
    /// Choose a color, then make mana unless a player pays the specified cost.
    AddManaUnlessAnyPlayerPays {
        /// The color choices made before any player decides whether to pay.
        source: ManaSource,
        /// Mana produced if nobody pays.
        amount: u32,
        /// Cost offered to each player in turn order.
        cost: baylee_core::mana::ManaCost,
    },
    /// Exile legal graveyard targets, or every matching card in your graveyard,
    /// then optionally cast each resulting card copy for free during resolution.
    ExileAndCastCopies {
        /// `None` uses the spell's surviving targets; `Some` selects without targeting.
        graveyard: Option<&'static Filter>,
    },
    /// Resolve the inherent radiation trigger for its captured event player (CR 729.1).
    Radiation,
    /// Tap matching permanents, then optionally spend energy to put one counter
    /// on up to that many permanents that actually became tapped this way.
    TapAndPayEnergyForCounters {
        /// Whose permanents are tapped.
        who: PlayerRel,
        /// Which permanents are tapped, without targeting them.
        filter: &'static Filter,
        /// Counter kind placed after all selections are made.
        kind: CounterKind,
    },
    /// Choose any counter-bearing permanents and players, then add one of each kind (CR 701.34).
    Proliferate,
    /// Give the named players energy counters (CR 107.14).
    Energy {
        /// Recipients.
        who: PlayerRel,
        /// Number of energy counters.
        amount: Amount,
    },
    /// Offer a fixed energy payment; perform the fallback when unpaid.
    MayPayEnergyOr {
        /// Energy to pay.
        amount: u16,
        /// Unpaid consequence.
        effect: &'static Effect,
    },
    /// Exile top library cards and grant the controller a timed play permission.
    ExileTopToPlay {
        /// Whose library supplies the cards.
        who: PlayerRel,
        /// The number of cards and the resulting permissions.
        play: ExilePlay,
    },
    /// Choose one or more colors during resolution and replace the recipient's colors.
    /// Record a chosen color on this source without changing its characteristics.
    ChooseSourceColor,
    /// Choose actual colors for the selected objects.
    ChooseColors {
        /// Which permanent changes.
        subject: ColorSubject,
        /// At most this many of the five colors, and at least one (CR 105.4).
        max: u8,
        /// How long the chosen colors replace the old ones.
        duration: super::Duration,
    },
    /// Choose a land subtype and grant the corresponding landwalk.
    ChooseLandwalk {
        /// Additional properties required of the defending player's land.
        lands: &'static Filter,
        /// Recipients, fixed before the choice.
        target: TargetSpec,
        /// Restrict the choice to the five basic land types.
        basic_only: bool,
        /// Duration of the granted ability.
        duration: super::Duration,
    },
    /// Choose a basic land type now; this exact source gains that landwalk.
    ChooseSourceLandwalk {
        /// The granted keyword's lifetime.
        duration: super::Duration,
    },
    /// Set this exact source's base P/T to the current signed P/T of the target.
    SetSourcePTFromTarget {
        /// Lifetime, independently of the copied creature's later state.
        duration: super::Duration,
    },
    /// Create a delayed triggered ability for your next upkeep.
    AtNextUpkeep {
        /// Resolved at that upkeep, even if the original source has left.
        effects: &'static [Effect],
    },
    /// Create a delayed triggered ability for the next turn's upkeep (CR 603.7b).
    AtNextTurnsUpkeep {
        /// Resolved at that upkeep, whoever's turn it is, even if the original source has left.
        effects: &'static [Effect],
    },
    /// Return this source's recorded graveyard incarnation (CR 400.7e/f).
    ReturnSourceFromGraveyard {
        /// A transforming card's face on arrival, or its front face normally.
        face: Option<u8>,
        /// Whether it enters tapped.
        tapped: bool,
        /// Owner's control rather than the resolving ability's controller.
        owner_control: bool,
        /// Counters placed as this new permanent enters, before entry triggers.
        counters: Option<(CounterKind, u16)>,
    },
    /// Fabricate (CR 702.123a): optionally put counters on this incarnation,
    /// otherwise create that many of the supplied Servo tokens.
    Fabricate {
        /// Counters or tokens before replacement effects.
        count: u16,
        /// The keyword's token definition.
        token: &'static TokenDef,
    },
    /// Create a token, then attach this exact Equipment to one created this way.
    CreateTokenThenAttachSelf {
        /// Token definition, including living weapon's Germ.
        token: &'static TokenDef,
    },
    /// Privately inspect the top card, optionally reveal and take it if it
    /// matches, then optionally move it as stated if it was not taken.
    LookAtTopMayTake {
        /// The characteristics required to take the card.
        filter: &'static Filter,
        /// Treatment of a card not put into the hand.
        rest: LookRest,
        /// Instructions after the inspected card actually reaches your hand.
        then: &'static [Effect],
    },
    /// Choose one of your commanders currently in the command zone for your hand.
    CommanderToHand,
    /// Deal damage only to chosen object targets which match at resolution.
    DealDamageToMatchingTargets {
        /// Damage per matching target.
        amount: Amount,
        /// Additional resolution-time condition.
        filter: &'static Filter,
    },
    /// Return a uniformly chosen matching card from your graveyard to your hand.
    RandomGraveyardToHand {
        /// Eligible cards, evaluated when the instruction resolves.
        filter: &'static Filter,
    },
    /// Create tokens under each named player's control.
    CreateTokensFor {
        /// Who creates the tokens.
        player: PlayerRel,
        /// The token's copiable characteristics.
        token: &'static crate::TokenDef,
        /// How many tokens each player creates.
        amount: Amount,
    },
    /// Move one counter between two specified permanents (CR 122.5).
    MoveCounter {
        /// Permanent losing the counter.
        from: TargetSlot,
        /// Permanent receiving the counter.
        to: TargetSlot,
        /// A fixed kind, or choose one that can be moved on resolution.
        kind: Option<CounterKind>,
    },
    /// Move a specified counter from this source to the event permanent.
    MoveCounterToEvent {
        /// The kind removed from the source and put onto the event permanent.
        kind: CounterKind,
    },
    /// Unattach this exact permanent; used by reconfigure's second ability.
    DetachSource,
    /// Reconfigure's attach ability permits the Equipment to be a creature
    /// before it attaches and stops being one (CR 702.151a-b).
    ReconfigureAttach,
    /// Evaluate the first resolution subject once and run exactly one branch.
    IfTargetMatchesElse {
        /// Condition on the current characteristics of the subject.
        filter: &'static Filter,
        /// Matching branch.
        then: &'static [Effect],
        /// Nonmatching branch.
        otherwise: &'static [Effect],
    },
    /// Add exactly one mana of each color present among matching permanents.
    ManaForColorsAmong(&'static Filter),
    /// Put the ability's original source from its controller's hand onto the battlefield.
    PutSourceFromHandOntoBattlefield,
    /// Each targeted permanent's owner shuffles it into their library.
    ShuffleTargetsIntoOwnersLibraries,
    /// Put all cards in the named player's graveyard on their library bottom,
    /// randomizing those cards without disturbing the existing library.
    GraveyardToLibraryBottom {
        /// Whose graveyard is moved.
        player: PlayerRel,
    },
    /// Choose a card from your graveyard during resolution, then move it.
    /// Earlier instructions (notably mill) happen before the card is chosen.
    ChooseFromYourGraveyard {
        /// Cards offered in the public graveyard.
        filter: &'static Filter,
        /// Hand, battlefield, or the top of your library.
        destination: SearchDest,
        /// Whether a battlefield arrival enters tapped.
        tapped: bool,
        /// Whether choosing no card is permitted when matches exist.
        optional: bool,
    },
    /// Put or remove counters on the source's attached host, using its last
    /// attachment if the source left while this ability was waiting.
    ChangeAttachedCounters {
        /// Counter kind.
        kind: CounterKind,
        /// How many, evaluated during resolution.
        amount: Amount,
        /// Remove rather than put counters.
        remove: bool,
    },
    /// Change the attached host, including attachment LKI after source departure.
    ModifyAttached {
        /// Characteristic change.
        modifier: super::Modifier,
        /// Lifetime bound to the host's exact incarnation.
        duration: super::Duration,
    },
    /// Change the original source permanent, independently of chosen targets.
    ModifySource {
        /// The change applied to the source's retained incarnation.
        modifier: super::Modifier,
        /// Lifetime of the change.
        duration: super::Duration,
    },
    /// Set only the source's base toughness, with a signed offset. The
    /// amount is evaluated once, including a target's negative power.
    SetSourceToughness {
        /// Value before the offset.
        base: Amount,
        /// Added after evaluating the signed base.
        offset: i16,
        /// Lifetime of the setting effect.
        duration: super::Duration,
    },
    /// Put counters on the original source permanent, never a chosen target.
    AddCounterSource {
        /// Counter being placed.
        kind: CounterKind,
        /// Number before replacement effects.
        amount: Amount,
    },
    /// Test the first target's types as this resolution began, retaining
    /// that information after an earlier instruction moved the card.
    IfTargetHadType {
        /// At least one of these card types must have been present.
        types: TypeSet,
        /// Instructions when the test holds.
        then: &'static [Effect],
    },
    /// Apply one continuous modifier to every surviving target of the first
    /// target instance. Each binding retains that object's incarnation.
    ModifyTargets {
        /// Characteristic or rule change applied to each target.
        modifier: super::Modifier,
        /// How long the change lasts.
        duration: super::Duration,
    },
    /// Modify the exact spell or permanent that caused the trigger, without targeting.
    ModifyEvent {
        /// Characteristic or rule change applied to that incarnation.
        modifier: super::Modifier,
        /// Duration independently of the trigger's source.
        duration: super::Duration,
    },
    /// Empower Jace N (CR 701.71a), using the central token definition.
    EmpowerJace {
        /// Token created only when no Jace planeswalker token is controlled.
        token: &'static TokenDef,
        /// Loyalty counters added to one controlled Jace token.
        amount: u16,
    },
    /// Choose a non-targeted branch while resolving (CR 608.2d), rather
    /// than announcing a modal spell or ability on the stack (CR 700.2).
    /// Each option is one effect; use Sequence for several instructions.
    ChooseOne {
        /// Options in the order printed on the card.
        choices: &'static [Effect],
    },
    /// Choose an affordable creature using the actual X-payment receipt,
    /// then optionally cast it face down with an event-driven reveal replacement.
    CastFaceDownUsingSpentX,
    /// Choose a card in another player's hand, control their play of it,
    /// and control that player again while the chosen spell resolves.
    ControlPlayerPlayCard {
        /// Player whose hand and resources are used.
        player: PlayerRel,
    },
    /// Control a player during the next turn that player actually takes
    /// (CR 724.1): the whole turn, until the next one begins.
    ControlPlayerNextTurn {
        /// The player to control.
        player: PlayerRel,
    },
    /// Instruct a player to activate one mana ability of each land they control,
    /// then move all their unspent mana to this effect's controller.
    ActivateLandsAndTakeMana {
        /// Player activating lands and transferring mana.
        player: PlayerRel,
    },
    /// Divide the amount evenly, rounded down, among the targets still
    /// legal when the spell resolves. Zero targets deal no damage.
    DealDamageEvenly {
        /// Total damage before division.
        amount: Amount,
        /// Chosen recipients, including objects and players for any target.
        target: TargetSpec,
    },
    /// The player may make and spend any amount of mana. Deal the stated
    /// damage to them, with that payment preventing only this damage event.
    PayManaToPreventDamage {
        /// The affected player, captured when the operation begins.
        player: PlayerRel,
        /// Damage before prevention.
        amount: Amount,
    },
    /// Tap this source if it remains the same battlefield object.
    TapSelf,
    /// This player sacrifices a matching permanent chosen by one of their
    /// opponents. The player chooses the opponent if more than one exists.
    SacrificeChosenByOpponent {
        /// Player sacrificing a permanent they control.
        player: PlayerRel,
        /// Permanents the opponent may choose, without targeting.
        filter: &'static Filter,
    },
    /// Deal damage to the chosen target and gain that much life, capped
    /// at its current toughness, or its loyalty/life total before damage,
    /// as applicable.
    DealDamageWithCappedLifeGain {
        /// Damage requested before prevention and replacement effects.
        amount: Amount,
    },
    /// Deal damage with the target's life/loyalty/toughness cap and an
    /// additional computed maximum on the resulting life gain.
    DealDamageWithLimitedLifeGain {
        /// Damage requested before prevention and replacement effects.
        amount: Amount,
        /// Maximum life gain, evaluated before the damage is dealt.
        life_limit: Amount,
    },
    /// Run operations in order.
    Sequence(&'static [Effect]),
    /// You gain life.
    GainLife {
        /// How much.
        amount: Amount,
    },
    /// A chosen relative player gains life.
    GainLifeFor {
        /// How much.
        amount: Amount,
        /// Who.
        who: PlayerRel,
    },
    /// Set the chosen player's life total to an exact value (CR 118.4).
    SetLifeTotal {
        /// Whose life total changes.
        who: PlayerRel,
        /// The new life total.
        amount: Amount,
    },
    /// Raise the chosen player's life total to at least this value, leaving
    /// an equal or greater total unchanged.
    RaiseLifeTotalTo {
        /// Whose life total may change.
        who: PlayerRel,
        /// The minimum resulting life total.
        amount: Amount,
    },
    /// Exile a target object.
    Exile {
        /// What.
        target: TargetSpec,
    },
    /// Damage divided as announced before costs are paid (CR 601.2d), or
    /// while putting a triggered ability on the stack (CR 603.3d).
    /// Each chosen target gets at least one; illegal targets lose their
    /// share without redistributing it. Copies retain the allocation.
    DealDamageDivided {
        /// Total known at announcement, before replacement effects.
        amount: DivisionAmount,
    },
    /// Exile all targets and return them to the battlefield immediately
    /// (Ephemerate, Restoration Angel). Written with [`Effect::blink_to_owner`]
    /// or [`Effect::blink_to_you`], the two sentences the pool prints.
    Blink {
        /// What.
        target: TargetSpec,
        /// Under whose control the card comes back: its owner's (`true`) or
        /// that of the player who controls the resolving spell or ability
        /// (`false`).
        ///
        /// The same field, and the same question, as
        /// [`Effect::GraveyardToBattlefield`]'s. The card that returns is a
        /// new object (CR 400.7), so whatever control effect held the one
        /// that was exiled is gone with it, and the new one enters under the
        /// control the sentence names. That is a printed choice, not a rule:
        /// CR 610.3c's "under its owner's control unless otherwise
        /// specified" is about a card returned by a *second* one-shot effect
        /// after an "until" event, which an immediate blink is not. So
        /// Ephemerate, Soulherder and Emiel the Blessed print "under its
        /// owner's control" and take `true`, while Restoration Angel,
        /// Aminatou's −1 and Sword of Hearth and Home print "under your
        /// control" and take `false` — and a player notices the difference
        /// the moment the creature they flicker is one they stole.
        ///
        /// Only control is chosen here. The owner never changes (CR 108.3),
        /// so a stolen creature kept this way still dies into its owner's
        /// graveyard (CR 400.3) and still leaves the game with its owner
        /// (CR 800.4a).
        owner_control: bool,
    },
    /// Look privately, optionally reveal one matching card into its destination,
    /// then put the rest on the bottom in the stated order.
    LookAtTopFind {
        /// Destination for the selected card.
        found: Find,
        /// Number of cards inspected.
        count: u8,
        /// What the revealed card must match.
        filter: &'static Filter,
        /// Random order rather than the controller's chosen order.
        random: bool,
    },
    /// Look at the top `count` cards of your library; put `pick` of them
    /// into your hand and the rest on the bottom — in any order (Dig
    /// Through Time), or in a random order when `random` (Memory Deluge,
    /// Consult the Star Charts). `count` is read as the effect begins.
    LookAtTopPick {
        /// How many to look at.
        count: Amount,
        /// How many to keep.
        pick: u8,
        /// "In a random order": the rest are shuffled onto the bottom and
        /// nobody is asked.
        random: bool,
    },
    /// Privately keep cards in hand and return the rest to the top in any order.
    LookAtTopPickThenReorder {
        /// Number of top cards inspected.
        count: Amount,
        /// Number moved to hand, or all available if fewer.
        pick: u8,
    },
    /// Inspect top cards, exile a random subset, and order the rest on top.
    LookAtTopExileRandom {
        /// Maximum number inspected.
        count: u8,
        /// Number exiled, or all inspected if fewer.
        exile: u8,
    },
    /// Move top cards to public exile without revealing them first.
    ExileTop {
        /// Affected library.
        who: PlayerRel,
        /// Number moved, limited by the library's size.
        count: Amount,
    },
    /// Reveal down to the first named card; every miss moves to `otherwise`.
    RevealUntilNamed {
        /// Affected library.
        player: PlayerRel,
        /// Destination for the matching card.
        matched: SearchDest,
        /// Destination for each nonmatching card.
        otherwise: SearchDest,
    },
    /// Reveal down to the first card matching `filter`. The match moves to
    /// `matched`, and every other revealed card moves to `otherwise`. All
    /// cards are revealed before any of them moves; a library with no match
    /// reveals and moves its entire contents.
    RevealUntilMatching {
        /// Affected library and recipient of a battlefield destination.
        player: PlayerRel,
        /// What stops the reveal.
        filter: &'static Filter,
        /// Destination for the matching card.
        matched: SearchDest,
        /// Destination for every nonmatching card.
        otherwise: SearchDest,
    },
    /// Reveal one card by name, running the failure branch only on a mismatch.
    RevealTopByNameThen {
        /// Affected library.
        player: PlayerRel,
        /// Destination for the matching card.
        matched: SearchDest,
        /// Destination for a nonmatching card.
        otherwise: SearchDest,
        /// Runs for a mismatch, even if its movement is replaced; never for an empty library.
        otherwise_effects: &'static [Effect],
    },
    /// That player chooses and orders cards from their hand onto their library.
    PutFromHandOnTopFor {
        /// Hand owner, who chooses and orders.
        player: PlayerRel,
        /// Number moved, or the whole hand if fewer.
        count: u8,
    },
    /// The hand's owner puts their whole hand on top in an order they choose.
    PutHandOnTop {
        /// Owner of the hand and library.
        player: PlayerRel,
    },
    /// The controller searches a library for a dynamic number of cards for a separate recipient.
    SearchLibraryFor {
        /// Library searched by the resolving controller.
        library: PlayerRel,
        /// Recipient of cards put into a hand or onto the battlefield.
        receiver: PlayerRel,
        /// Maximum number of matching cards, read once at the search's start.
        count: Amount,
        /// Search quality; a qualified search may fail to find.
        filter: &'static Filter,
        /// Destination and entry details applied to each selected card.
        find: &'static Find,
        /// Whether fewer than the maximum may be selected in an unrestricted search.
        optional: bool,
    },
    /// Another player chooses a graveyard card; paying mana repeats with an unchosen card.
    RechooseGraveyardCard {
        /// Graveyard owner and recipient of the final selection.
        owner: PlayerRel,
        /// Player who chooses a card on each pass.
        chooser: PlayerRel,
        /// Mana the resolving controller may pay for another pass.
        cost: ManaCost,
    },
    /// Look at the top `count` cards of your library; put one of them into
    /// your hand, one on the bottom of your library, and exile the rest —
    /// which you may play this turn (Expressive Iteration). Two choices in
    /// that order: the card for the hand, then the card for the bottom.
    LookAtTopKeepBottomPlay {
        /// How many to look at.
        count: u8,
    },
    /// "Choose an exiled card an opponent owns with a void counter on it.
    /// You may play it this turn without paying its mana cost." (Dauthi
    /// Voidwalker) — the choice is of a card in any exile whose owner
    /// stands in `owner` to you and which carries `counter`, and the answer
    /// is a permission for you to play that object this turn
    /// (`PlayPermission` in the engine), free when `free`. Not a target:
    /// "choose" (CR 115.10a says only the word "target" makes one).
    ChooseExiledToPlay {
        /// Whose cards: the owner's relation to you.
        owner: PlayerRel,
        /// A counter the card must carry.
        counter: Option<CounterKind>,
        /// "Without paying its mana cost".
        free: bool,
    },
    /// "Reveal the top `count` cards of your library. An opponent separates
    /// those cards into two piles. Put one pile into your hand and the other
    /// into your graveyard." (Fact or Fiction.) The opponent answers a
    /// `ChooseCards` naming the first pile (`ChoicePrompt::FirstPile`, any
    /// number, the rest are the second), and the controller a
    /// `Pending::ChoosePile`. At a table with several opponents the
    /// controller first names the one who separates.
    RevealAndSeparate {
        /// Cards revealed.
        count: u32,
    },
    /// "Mill `amount` cards. You may put a [filter] card from among the
    /// milled cards into your hand." (Wrenn and Realmbreaker's −2.) The
    /// choice is a `ChooseCards` with `min: 0` over the milled cards that
    /// match, found wherever they went if that zone is public (CR 701.17c),
    /// a replacement's exile included, and none matching asks nothing.
    MillMayTakeOne {
        /// Cards milled, including a value captured from the triggering event.
        amount: Amount,
        /// What may be taken.
        filter: &'static Filter,
    },
    /// Cascade's effect (CR 702.85a): "exile cards from the top of your
    /// library until you exile a nonland card whose mana value is less than
    /// this spell's mana value. You may cast that card without paying its
    /// mana cost if the resulting spell's mana value is less than this
    /// spell's mana value. Then put all cards exiled this way that weren't
    /// cast on the bottom of your library in a random order."
    ///
    /// The body of a `Trigger::SpellCast(&Filter::This)` ability — "when you
    /// cast this spell" — so "this spell" is the ability's source. The cast
    /// is asked as a `YesNoPrompt::CastWithoutPaying` and made the moment
    /// the ability has finished resolving, through the free-cast wizard, so
    /// targets and modes are chosen as for any spell; a card that turns out
    /// not to be castable goes to the bottom with the rest. "Cascade,
    /// cascade" is two of these abilities (CR 702.85c).
    Cascade,
    /// "You may cast that card", where the card is the ability's first
    /// target (Conduit of Worlds), as the ability resolves (CR 608.2g),
    /// paying its costs; the timing its type would impose does not apply,
    /// because nobody is casting it with priority.
    ///
    /// Asked as a `YesNoPrompt::CastPaying`. A yes opens a CR 605.3a
    /// payment window for the card's mana cost the moment the ability has
    /// finished resolving; passing it casts the card through the cast
    /// wizard, paid out of the pool, and a pool that cannot pay casts
    /// nothing. `then_no_more_spells` is "If you do, you can't cast
    /// additional spells this turn", set once the spell has been cast.
    MayCastTarget {
        /// Whether casting it forbids further spells this turn.
        then_no_more_spells: bool,
    },
    /// "Reveal cards from the top of your library until you reveal a
    /// [filter] card. Put that card [where `found` says] and the rest on the
    /// bottom of your library in a random order." (Nissa, Resurgent
    /// Animist.) No player is asked anything: every revealed card is shown
    /// to every player (CR 701.20a), the first match goes where `found`
    /// says, and the rest go to the bottom in an order the table's generator
    /// picks. A library with no match reveals every card and puts them all
    /// on the bottom, again at random.
    RevealUntil {
        /// What stops the reveal.
        filter: &'static Filter,
        /// Where the match goes.
        found: SearchDest,
    },
    /// Reveal the top card of your library and put it where the filter
    /// sends it: `matched` if it is a `filter` card, `otherwise` if not
    /// (Coiling Oracle: "If it's a land card, put it onto the battlefield.
    /// Otherwise, put that card into your hand.").
    ///
    /// No choice anywhere in it, so no player is asked: the card is shown
    /// to every player (CR 701.20a) and then goes where the text says. An
    /// empty library reveals nothing and does nothing.
    RevealTopAndSort {
        /// What the revealed card is asked about.
        filter: &'static Filter,
        /// Where it goes if it matches.
        matched: SearchDest,
        /// Where it goes if it does not.
        otherwise: SearchDest,
    },
    /// Reveal the top `count` cards. Move every card matching `filter` to
    /// `found`, then put the rest on the bottom in their controller's chosen
    /// order. All cards are revealed before any of them moves.
    RevealTopAllMatching {
        /// Number of cards revealed, limited by the library's size.
        count: u8,
        /// Which revealed cards move to `found`.
        filter: &'static Filter,
        /// Destination and entry details shared by all matching cards.
        found: Find,
    },
    /// Look at the top card of your library; if it is a `filter` card you
    /// may put it where `matched` says, and if you don't — or it is not —
    /// put it `otherwise` (Risen Reef: "If it's a land card, you may put it
    /// onto the battlefield tapped. If you don't put the card onto the
    /// battlefield, put it into your hand.").
    ///
    /// [`Self::RevealTopAndSort`]'s sibling with the two words that make it
    /// a different sentence: "look", so nothing is shown to the table, and
    /// "you may", so a matching card is a question — asked as a choice of
    /// that one card, which is what lets the asked player see it. An empty
    /// library does nothing.
    LookAtTopMayPut {
        /// What the card has to be for the question to be asked.
        filter: &'static Filter,
        /// Where a matching card goes if the player puts it there, and
        /// whether it enters tapped.
        matched: Find,
        /// Where the card goes otherwise.
        otherwise: SearchDest,
    },
    /// "Search your library and/or graveyard for a [filter] card and put it
    /// [where `find` says]. If you search your library this way, shuffle."
    /// (Finale of Devastation.) The player chooses the search zones before
    /// inspecting any library cards. Searching only the graveyard requires
    /// taking a match when one exists. Searching the library lets the player
    /// take a card from either zone or fail to find in the hidden zone. The
    /// library is shuffled only if it was searched.
    SearchLibraryOrGraveyard {
        /// What may be found.
        filter: &'static Filter,
        /// Where the card goes.
        find: &'static Find,
    },
    /// "You may discard up to `count` cards. If you do, draw that many
    /// cards." (Fable of the Mirror-Breaker's chapter II.) One question —
    /// which cards, naming none to decline — and the draw is the number of
    /// cards actually discarded, read off the answer rather than printed.
    DiscardUpToThenDraw {
        /// The most that may be discarded.
        count: u8,
    },
    /// The current subject connives this many times in one action (CR 701.50d).
    /// Its controller draws, discards, then places counters for known nonlands.
    Connive {
        /// Cards drawn and discarded; zero causes no connive event.
        amount: Amount,
    },
    /// Recruit (CR 701.70a): draw, discard, and create the supplied Human Soldier
    /// token if a known nonland card was discarded.
    Recruit {
        /// The standard 1/1 white Human Soldier token.
        token: &'static TokenDef,
    },
    /// Put cards from your hand on top of your library, in the order they
    /// were chosen (Brainstorm-style).
    PutFromHandOnTop {
        /// How many.
        count: u8,
    },
    /// "Choose `count` cards in your hand drawn this turn. For each of those
    /// cards, pay `life` life or put the card on top of your library"
    /// (Sylvan Library). Two questions: which cards — asked only when more
    /// than `count` were drawn and are still in the hand — and then which of
    /// them go back on top, in the order put back; the rest are paid for.
    /// A card whose life cannot be paid has to go back (CR 119.4), which is
    /// the second question's minimum.
    PayLifeOrPutBackDrawn {
        /// How many drawn cards are chosen.
        count: u8,
        /// The life each one kept costs.
        life: u16,
    },
    /// You put a card matching the filter from your hand onto the
    /// battlefield, untapped and under your control — Aether Vial's "you may
    /// put a creature card with mana value equal to the number of charge
    /// counters on this artifact from your hand onto the battlefield", Uro's
    /// "you may put a land card from your hand onto the battlefield".
    ///
    /// Not a cast and not a land play (CR 305.4): nothing is paid, and no
    /// land drop is spent. `mana_value` is read as the effect begins, as
    /// [`Effect::SearchLibraryOf`]'s is.
    PutFromHandOntoBattlefield {
        /// Whether the chosen permanent enters tapped.
        tapped: bool,
        /// What may be put.
        filter: &'static Filter,
        /// A mana-value bound read at resolution, on top of `filter`.
        mana_value: Option<ManaValueBound>,
        /// "You may" — the chooser may put nothing.
        optional: bool,
    },
    /// A player loses life.
    LoseLife {
        /// How much.
        amount: Amount,
        /// Who.
        target: PlayerRel,
    },
    /// You draw cards.
    DrawCards {
        /// How many.
        amount: Amount,
    },
    /// "Draw a card and reveal it. If it isn't [a card the filter matches],
    /// discard it." (Sindbad.) The card drawn is shown to every player
    /// (CR 701.20a) and asked about in the hand. A draw that waits on a
    /// replacement question (Island Sanctuary's, `draws_to_offer`) has no
    /// card yet: nothing is revealed or discarded for it.
    DrawRevealDiscardUnless {
        /// What is kept.
        keep: &'static Filter,
    },
    /// A relative player draws cards.
    DrawCardsFor {
        /// How many.
        amount: Amount,
        /// Who.
        who: PlayerRel,
    },
    /// Exile all targets; each exiled permanent's controller creates the
    /// token (Curse of the Swine).
    ExileTargetsCreateTokens {
        /// The token to create per exiled permanent.
        token: &'static TokenDef,
    },
    /// Deal damage to a target.
    DealDamage {
        /// How much.
        amount: Amount,
        /// To what.
        target: TargetSpec,
    },
    /// Two creatures fight (CR 701.14a): each deals damage equal to its power
    /// to the other, at once, and none of it is combat damage (CR 701.14d).
    ///
    /// CR 701.14b is the half that is easy to get backwards: if either
    /// creature has left the battlefield, stopped being a creature, or is an
    /// illegal target as this resolves, **neither** deals damage — the one
    /// that is still there does not hit the other on its own. A creature
    /// fighting itself deals twice its power to itself (CR 701.14c), which
    /// the two halves say without a special case.
    Fight {
        /// The creature told to fight.
        fighter: TargetSlot,
        /// The creature it fights.
        foe: TargetSlot,
    },
    /// "`dealer` deals damage equal to its power to `to`" — the one-sided
    /// half of a fight, which is not a fight: nothing is dealt back.
    ///
    /// Held to the same "both or nothing" as [`Effect::Fight`], but by
    /// CR 608.2b rather than CR 701.14b: an illegal dealer is one whose power
    /// the effect "fails to determine", so no damage happens, and an illegal
    /// recipient is not affected by the part of the effect it is illegal for.
    DamageEqualToPower {
        /// The creature whose power is the amount, and which deals it.
        dealer: TargetSlot,
        /// What is dealt to — a creature, or a planeswalker (CR 306.8).
        to: TargetSlot,
    },
    /// "that creature deals damage equal to its power to `target`", where
    /// "that creature" is the object the trigger's event named (Pyrogoyf:
    /// "Whenever this creature or another Lhurgoyf creature you control
    /// enters, that creature deals damage equal to its power to any
    /// target").
    ///
    /// The creature is the damage's source (CR 120.3 reads the source's
    /// deathtouch and lifelink), and if it has left the battlefield by the
    /// time the ability resolves, its power and its characteristics are as
    /// it last existed there (CR 608.2h).
    EventObjectDealsDamageEqualToPower {
        /// What is dealt to.
        target: TargetSpec,
    },
    /// Deal damage to the first target's controller (Tuktuk Scrapper).
    DealDamageToTargetController {
        /// How much.
        amount: Amount,
    },
    /// The source deals damage to its enchanted or equipped permanent.
    /// This does not target; the source's last attachment is used if it left.
    DealDamageToAttached {
        /// Damage to deal.
        amount: Amount,
    },
    /// "~ deals N damage to each [filter]" — every permanent the filter
    /// matches as this resolves, all at once (CR 608.2f), the set read once
    /// (CR 608.2h), and none of them a target (CR 115.10a): hexproof and
    /// shroud do not stop it, nothing is chosen, and it asks nobody anything.
    ///
    /// Damage goes to matching creatures, planeswalkers and battles
    /// (CR 120.1a, 120.3c, 120.3h). Name the printed types in the filter.
    /// For example, "each creature with flying" needs both `CREATURE`
    /// and `HasKeyword(FLYING)`.
    ///
    /// Objects only, on purpose. "…and each player", "to you and each
    /// creature you control" and "to each opponent" are
    /// `DealDamage { target: TargetSpec::Player(rel) }` in the same list, so
    /// every sentence has one spelling rather than two.
    DealDamageEach {
        /// How much, read once before anything is dealt.
        amount: Amount,
        /// Which permanents.
        filter: &'static Filter,
    },
    /// Grant its controller a reusable special action until this turn's cleanup.
    GrantSpecialActionUntilEndOfTurn {
        /// Timing permission, independent of activated-ability restrictions.
        timing: crate::SpecialActionTiming,
        /// Cost paid separately for each use.
        cost: crate::SpecialActionCost,
        /// Immediate result; recipient references bind on resolution.
        effect: crate::SpecialActionEffect,
    },
    /// Redirect the next finite amount of damage from a creature this turn.
    /// The recipient creature and destination player are fixed on resolution.
    RedirectNextDamage {
        /// Creature receiving the shield.
        target: TargetSpec,
        /// Total damage redirected before the shield expires.
        amount: Amount,
        /// Player receiving redirected damage.
        to: PlayerRel,
    },
    /// Each indicated player loses half their current positive life, rounded up.
    LoseHalfLife {
        /// Whose life total is read and reduced on resolution.
        player: PlayerRel,
    },
    /// "Prevent the next N damage that would be dealt to any target this
    /// turn" (Samite Healer; CR 615.7): a shield on each recipient the
    /// target names, reduced by 1 for each 1 damage it prevents and gone
    /// once it reaches 0 or the turn's cleanup ends it (CR 514.2).
    ///
    /// The recipient is fixed as this resolves and the shield is on that
    /// object — a creature that leaves the battlefield and comes back is a
    /// new object (CR 400.7) with no shield.
    PreventNextDamage {
        /// Whom the shield is on, as [`Effect::DealDamage`] names a
        /// recipient.
        target: TargetSpec,
        /// How much it prevents in all.
        amount: Amount,
    },
    /// "Prevent all combat damage that would be dealt this turn" (Fog):
    /// every combat damage event until the turn's cleanup, to anything
    /// and from anything, and never used up.
    PreventAllCombatDamageThisTurn,
    /// This combat, your creatures attack without tapping while this exact source is untapped.
    AttackWithoutTappingWhileSourceUntappedThisCombat,
    /// Choose a damage source and prevent all its damage to every recipient this turn.
    ChooseDamageSourcePreventAllThisTurn,
    /// Choose a damage source matching a filter and prevent all its damage
    /// to every recipient this turn.
    ChooseDamageSourcePreventAllThisTurnMatching(&'static Filter),
    /// "The next time a red source of your choice would deal damage to you
    /// this turn, prevent that damage" (Circle of Protection: Red; CR 609.7,
    /// 615.8): the controller chooses a source as this resolves, and a
    /// shield on them waits for the next damage that source would deal
    /// them this turn — one instance of it, however much.
    ///
    /// The source must still match `sources` when it would deal the damage,
    /// or the shield neither prevents it nor is used up (CR 609.7b, 615.9).
    PreventNextFromChosenSource {
        /// What may be chosen, and what it must still be.
        sources: &'static Filter,
        /// Only combat damage (Forcefield).
        combat_only: bool,
        /// How much of that damage is still dealt: 0 is "prevent that
        /// damage", 1 is Forcefield's "prevent all but 1 of that damage".
        /// `u8::MAX` prevents half, rounded down (Dark Sphere).
        all_but: u8,
        /// "You gain life equal to the damage prevented this way" (Reverse
        /// Damage; CR 615.5).
        gain_life: bool,
    },
    /// "The next time a source of your choice would deal damage to target
    /// creature this turn, that source deals that damage to you instead"
    /// (Jade Monolith): the redirection sibling of
    /// [`Self::PreventNextFromChosenSource`] (CR 609.7, 614.9). The source
    /// is chosen as this resolves, any source at all; a shield on the
    /// creature `target` names waits for that source's next damage to it
    /// this turn and moves all of it to the ability's controller. Damage
    /// from any other source leaves it waiting (CR 609.7b), and so does the
    /// creature leaving the battlefield: the creature that comes back is a
    /// new object (CR 400.7) with no shield.
    RedirectNextFromChosenSource {
        /// The creature the damage would have been dealt to.
        target: TargetSpec,
    },
    /// "You may reveal a card you own from outside the game, or choose a
    /// face-up card you own in exile. Put that card into your hand."
    /// (wishes; Karn, the Great Creator's −2).
    WishToHand {
        /// Which cards qualify.
        filter: &'static Filter,
    },
    /// Destroy the permanents in the named target groups simultaneously.
    DestroyTargetSlots {
        /// Which target groups, or the exact source incarnation.
        targets: &'static [TargetSlot],
        /// Prohibit regeneration from this destruction event.
        no_regen: bool,
    },
    /// Destroy a target permanent (CR 701.8a).
    Destroy {
        /// What.
        target: TargetSpec,
        /// Whether the printing adds "it can't be regenerated"
        /// (CR 701.19c): a regeneration shield on the permanent is *not*
        /// applied, and the destruction goes through.
        ///
        /// A field rather than two variants because it is a rider on one
        /// sentence — eight cards in this pool print it and a hundred and
        /// twenty-two do not, with no card on both doors — and
        /// [`Effect::destroy`] supplies the `false`
        /// so no card restates the default. The doc above this used to say
        /// every destroy was unregeneratable, which was true only for as
        /// long as no shield existed.
        no_regen: bool,
    },
    /// "Destroy it. That land's controller may attach this Aura to a land of
    /// their choice" (Kudzu, on "when enchanted land becomes tapped").
    ///
    /// The trigger's event object is destroyed if it is still the object
    /// that became tapped (CR 400.7). Then its controller — the one it had
    /// (CR 608.2h) — may choose a permanent matching `to` that the source
    /// Aura can enchant, and the Aura is attached to it. The choice is not a
    /// target: shroud and hexproof do not stop it, and "If an effect
    /// attempts to attach an Aura on the battlefield to an object or player
    /// it can't legally enchant, the Aura doesn't move" (CR 303.4j).
    DestroyEventThenMayReattach {
        /// What the Aura may be moved to.
        to: &'static Filter,
    },
    /// "That creature's controller sacrifices it": the event object of a
    /// delayed trigger, while it is still the object it was (CR 400.7,
    /// 603.7c), is sacrificed by whoever controls it then (Animate Dead's
    /// leave trigger).
    SacrificeEvent,
    /// "Sacrifice that many nontoken permanents. If you can't, you lose the
    /// game" (Lich). The controller sacrifices `amount` permanents matching
    /// the filter at once, their choice. Holding fewer, they sacrifice all of
    /// them and lose the game (CR 104.3e), unless an effect says they can't.
    SacrificeAmountOrLose {
        /// What may be sacrificed.
        filter: &'static Filter,
        /// How many must be.
        amount: Amount,
    },
    /// "You lose the game" (CR 104.3e; Lich's leave trigger). Not stopped by
    /// a life total above 0, only by an effect saying the player can't lose.
    LoseGame,
    /// "You win the game" (CR 104.2b; Maze's End): the resolving ability's
    /// controller wins, and the game ends at once (CR 104.1) — with every
    /// teammate when the controller plays for a team. A player who has left
    /// the game wins nothing.
    WinGame,
    /// "The game is a draw" (CR 104.4c; Divine Intervention): the game ends
    /// at once with no winner (CR 104.1).
    DrawGame,
    /// The named players receive poison counters; this is not damage.
    Poison {
        /// Recipients relative to the resolution.
        who: PlayerRel,
        /// Number of counters.
        amount: Amount,
    },
    /// Animate Dead's enter trigger: "if it's on the battlefield, it loses
    /// 'enchant creature card in a graveyard' and gains 'enchant creature
    /// put onto the battlefield with this Aura.' Return enchanted creature
    /// card to the battlefield under your control and attach this Aura to
    /// it. When this Aura leaves the battlefield, that creature's
    /// controller sacrifices it." The enchant change is made first and
    /// holds even when the card cannot return (CR 303.4c); the attachment
    /// is made once the card has entered, so replacement and copy choices
    /// as it enters come first.
    ReanimateEnchanted,
    /// As `ReanimateEnchanted`, with the creature entering tapped.
    ReanimateEnchantedTapped,
    /// Put each target on top of its owner's library.
    PutTargetOnTopOfLibrary,
    /// Put each target on the bottom of its owner's library (Banishing
    /// Stroke).
    PutTargetOnBottomOfLibrary,
    /// Put a card that is in a graveyard on the bottom of its owner's
    /// library: Murderous Rider's "when this creature dies, put it on the
    /// bottom of its owner's library", where "it" is
    /// [`TargetSpec::EventObject`] and nothing is targeted.
    ///
    /// Its own variant rather than [`Self::PutTargetOnBottomOfLibrary`]
    /// aimed at the card that died, because that one moves its target from
    /// wherever it is: a card that left the graveyard in response is a new
    /// object (CR 400.7) the trigger knows nothing about, and it stays where
    /// it went (#240).
    PutOnBottomOfLibraryFromGraveyard {
        /// Which card, read at resolution.
        target: TargetSpec,
    },
    /// The first target (a card in a graveyard) gains flashback with
    /// flashback cost = its mana cost until end of turn (Snapcaster
    /// Mage).
    GrantFlashback,
    /// The chosen player, otherwise the targeted player, otherwise the
    /// controller takes an extra turn after this one.
    TakeExtraTurn,
    /// The controller skips their next turn, including an extra turn.
    SkipNextTurn,
    /// Restrict the exact affected creature during its current controller's next actual turn.
    CantAttackDuringNextControllerTurn {
        /// Affected creature, bound when this instruction resolves.
        target: TargetSpec,
    },
    /// Create one payable obligation before the affected player's next draw step.
    LoseLifeAtNextDrawUnlessPaidBefore {
        /// Player who owes the payment or life loss.
        player: PlayerRel,
        /// Life lost if the obligation is not paid before that step.
        amount: u32,
        /// Optional special-action payment, before the delayed trigger fires.
        cost: baylee_core::mana::ManaCost,
    },
    /// Exile the source object (Temporal Mastery's self-exile rider).
    ExileSource,
    /// Exile the exact defeated Siege, then offer to cast its transformed face for free.
    ExileSourceThenCastTransformed {
        /// Whether the source's underlying physical card can be cast transformed.
        cast: bool,
    },
    /// Remove each target from combat (CR 506.4): it stops being an
    /// attacking or blocking creature. With `unblock`, "creatures it was
    /// blocking that had become blocked by only that creature this combat
    /// become unblocked" (False Orders); without it, an attacker it blocked
    /// stays blocked (CR 509.1h). An ability with no target removes its own
    /// source: "remove this creature from combat" (Mijae Djinn).
    RemoveTargetFromCombat {
        /// Whether the attackers it alone had blocked become unblocked.
        unblock: bool,
    },
    /// "You may have it block an attacking creature of your choice" (False
    /// Orders): the controller picks one attacking creature, or none, and
    /// the first target becomes a creature blocking it. Only an attacker
    /// of the target's controller (or of a planeswalker they control) is
    /// offered, as CR 506.3e and 802.4a say a creature may block. Blocking
    /// restrictions are not asked: they bind a declaration (CR 509.1b), and
    /// this is an effect. Choosing does not target.
    TargetMayBlockAttackerOfChoice,
    /// Raging River: "each defending player divides all creatures without
    /// flying they control into a 'left' pile and a 'right' pile. Then, for
    /// each attacking creature you control, choose 'left' or 'right.' That
    /// creature can't be blocked this combat except by creatures with
    /// flying and creatures in a pile with the chosen label." Each defending
    /// player, in turn order from the active player (CR 101.4), names their
    /// left pile; the controller then picks a label per attacker; the
    /// restriction is the combat's (`CombatState::limit_blockers_to_pile`).
    LeftRightPilesRestrictBlocks,
    /// Camouflage: "This turn, instead of declaring blockers, each
    /// defending player chooses any number of creatures they control and
    /// divides them into a number of piles equal to the number of attacking
    /// creatures for whom that player is defending. Then each defending
    /// player assigns each of their piles to a different one of those
    /// attacking creatures at random. Each creature in a pile that can
    /// block the creature that pile is assigned to does so." A replacement
    /// of the declare-blockers turn-based action for the rest of the turn
    /// (`PerTurn::camouflage`, `Engine::ask_camouflage`).
    BlockInPilesAtRandomThisTurn,
    /// Tap each target.
    TapTarget,
    /// Tap the exact permanent that the triggering event named, without targeting.
    TapEventObject,
    /// Prevent the affected incarnation from untapping during its controller's
    /// next actual untap steps. Independent instances overlap, not accumulate.
    SuppressUntap {
        /// The affected permanent or permanents.
        target: TargetSpec,
        /// Number of their controller's untap steps to suppress.
        steps: u8,
    },
    /// Untap each target.
    UntapTarget,
    /// The half of "tap or untap target permanent" that does something:
    /// each target that is untapped becomes tapped and each that is tapped
    /// becomes untapped. Only an untapped permanent can be tapped and only a
    /// tapped one untapped (CR 701.26a, 701.26b), so of the two choices one
    /// always does nothing, and choosing it is declining. The choice is
    /// therefore the `MayDo` around this, asked as the effect resolves:
    /// Twiddle's "you may tap or untap target artifact, creature, or land"
    /// is `MayDo { effects: &[ToggleTapTarget] }`, and so is a "tap or
    /// untap" printed without "may".
    ToggleTapTarget,
    /// Untap the source permanent, which names no target and asks nobody
    /// anything (Basalt Monolith's `{3}: Untap this artifact`).
    ///
    /// Not [`Self::UntapTarget`] with a self-filter. "Untap this artifact"
    /// is not a targeted ability — CR 115.1c makes an activated ability
    /// targeted only when it says the phrase "target [something]" — so it
    /// cannot be made illegal by hexproof or shroud, and — the difference a
    /// player sees — is not asked about: a `TargetSpec` puts a
    /// `Pending::ChooseTargets` with exactly one legal answer in front of
    /// somebody.
    ///
    /// Three cards in this pool print it: Devoted Druid, which plays, and
    /// Basalt Monolith and Grim Monolith, which also print "doesn't untap
    /// during your untap step" and wait on G5. (Frantic Search, Restless
    /// Ridgeline and Song-Mad Treachery untap *something else* without
    /// targeting it, which is a different effect and not this one.)
    UntapSelf,
    /// Untap the exact battlefield incarnations put there by this resolution's
    /// most recent library search. Failed or replaced searches leave none.
    UntapFound,
    /// Choose an Oracle card name during resolution.
    ChooseCardName {
        /// Player who names the card.
        player: PlayerRel,
        /// Required printed types; empty permits any card name.
        types: TypeSet,
        /// Printed types a named face must not have; empty excludes nothing.
        excluded_types: TypeSet,
        /// Printed supertypes a named face must not have; empty excludes nothing.
        excluded_supertypes: SupertypeSet,
        /// Retain the choice on the source permanent for its linked abilities.
        remember: bool,
    },
    /// A chosen player guesses whether the previously named card is in the
    /// named player's hand.
    GuessChosenNameInHand {
        /// Whose hand the guess is about.
        who: PlayerRel,
        /// Who makes the guess without seeing that hand.
        guesser: PlayerRel,
    },
    /// Reveal the controller's hand and record it as proof for a later
    /// wrong-guess reward. Usually nested in `Effect::MayDo`.
    RevealHandForGuess,
    /// Draw a card only if the hand was revealed and the guess was wrong.
    DrawIfGuessWrong,
    /// Reveal the named player's top card and move it according to its name.
    RevealTopByName {
        /// Library inspected and recipient of a matching card.
        player: PlayerRel,
        /// Destination of a card with the previously chosen name.
        matched: SearchDest,
        /// Destination of a card with a different name.
        otherwise: SearchDest,
    },
    /// Reveal random hand cards, then discard those with the chosen name.
    RevealRandomDiscardNamed {
        /// Player whose hand is sampled.
        player: PlayerRel,
        /// Maximum number revealed, sampled without replacement.
        count: Amount,
    },
    /// Choose and remember a number on the source permanent's current incarnation.
    ChooseNumber {
        /// Lowest permitted choice, inclusive.
        min: u8,
        /// Highest permitted choice, inclusive.
        max: u8,
    },
    /// Destroy one matching creature with minimum power, chosen without targeting.
    DestroyWeakest {
        /// Creatures compared at resolution.
        filter: &'static Filter,
        /// Ignore regeneration shields.
        no_regen: bool,
    },
    /// Exile each target; return it to the battlefield under its owner's
    /// control at the beginning of the next end step (Venser +2).
    ExileAndReturnAtEndStep,
    /// Exile each target, then return that exact exiled card tapped under
    /// its owner's control through a delayed next-end-step stack trigger.
    ExileAndReturnTappedAtEndStep,
    /// Return a delayed trigger's exact exiled group under each owner's control.
    ReturnExiledGroupToOwners {
        /// Whether it enters tapped.
        tapped: bool,
    },
    /// Return this exact permanent to its owner's hand as its activator
    /// untaps during their next actual untap step; does not use the stack.
    ReturnSelfDuringNextUntap,
    /// Create a stack trigger at the next cleanup step, whoever's turn it is.
    /// With no targets, `EventObject` retains this source's incarnation.
    AtNextCleanup {
        /// Instructions of the delayed triggered ability.
        effects: &'static [Effect],
    },
    /// "[Effects] at the beginning of the next end step": a delayed
    /// triggered ability (CR 603.7) created as this resolves, with this
    /// ability's source and controller (CR 603.7d, 603.7e). It triggers
    /// once (CR 603.7b) and uses the stack.
    ///
    /// "That creature" in `effects` is [`TargetSpec::EventObject`]: the
    /// first target of the ability that created it, as the object it was
    /// then. One that has left its zone since — and so is a new object even
    /// if it came back (CR 400.7) — is not affected (CR 603.7c): Stone
    /// Giant's "destroy that creature at the beginning of the next end
    /// step". An ability with no target has the source there instead, as
    /// the object it is as this resolves: Dragon Whelp's "sacrifice this
    /// creature at the beginning of the next end step" does not sacrifice
    /// a Whelp that left the battlefield and came back.
    AtNextEndStep {
        /// What the delayed trigger does.
        effects: &'static [Effect],
    },
    /// [`Self::AtNextEndStep`] about the trigger's subject instead of its
    /// target or source: the creature a `Trigger::AttachedBlocksOrBecomesBlockedBy`
    /// was about, carried through the delayed triggers made in between
    /// (CR 603.7c). In `effects` it is the event object and the reference
    /// (`Filter::Reference`); one that has left the battlefield since is
    /// not (CR 400.7). Infinite Authority's "put a +1/+1 counter on the
    /// first creature".
    AtNextEndStepAboutSubject {
        /// What the delayed trigger does.
        effects: &'static [Effect],
    },
    /// For each token created earlier in this resolution, register the same
    /// one-shot delayed trigger at the next end step about that exact token.
    AtNextEndStepForCreatedTokens {
        /// What each delayed trigger does to its token as `EventObject`.
        effects: &'static [Effect],
    },
    /// "When that creature dies this turn, [effects]" (Sandals of Abdallah:
    /// "destroy this artifact"): a delayed triggered ability (CR 603.7)
    /// created as this resolves, with this ability's source and controller
    /// (CR 603.7d, 603.7e), watching the first target as the object it is
    /// now. It triggers once (CR 603.7b) the first time that object goes
    /// from the battlefield to a graveyard (CR 700.4) this turn; it is gone
    /// once the object leaves the battlefield any other way (CR 400.7) or
    /// the turn ends. With no target left, nothing is watched.
    WhenTargetDiesThisTurn {
        /// What the delayed trigger does.
        effects: &'static [Effect],
    },
    /// "[Effects] at end of combat": a delayed triggered ability (CR 603.7)
    /// created as this resolves, with this ability's source and controller
    /// (CR 603.7d, 603.7e), that triggers as the next end of combat step
    /// begins (CR 511.2). It triggers once (CR 603.7b) and uses the stack.
    ///
    /// `about` names the object the delayed trigger remembers, read as this
    /// resolves, and "that creature" in `effects` is it,
    /// [`TargetSpec::EventObject`], as the object it was then: one that has
    /// left its zone since is not affected (CR 603.7c). It is named rather
    /// than derived because one ability can have a target, an event object
    /// and a source, and the sentence says which one it means: Cockatrice's
    /// "whenever this creature blocks or becomes blocked by a non-Wall
    /// creature, destroy that creature at end of combat" is about the
    /// trigger's event object, the other creature.
    AtEndOfCombat {
        /// What the delayed trigger remembers.
        about: TargetSpec,
        /// What the delayed trigger does.
        effects: &'static [Effect],
    },
    /// "At this turn's next end of combat, [effects]" (Glyph of Doom):
    /// [`Self::AtEndOfCombat`], except that the delayed trigger lapses with
    /// the turn (CR 603.7b, a stated duration): resolved after this turn's
    /// last combat, it never triggers, where `AtEndOfCombat` would wait for
    /// the next turn's.
    AtEndOfCombatThisTurn {
        /// What the delayed trigger remembers.
        about: TargetSpec,
        /// What the delayed trigger does.
        effects: &'static [Effect],
    },
    /// "Its owner puts it on their choice of the top or bottom of their
    /// library" (Subtlety). The target leaves the stack or the battlefield
    /// for its owner's library, and the **owner** picks the end, whoever
    /// controls this ability. Not a counter: a spell that can't be countered
    /// goes all the same.
    OwnerPutsOnTopOrBottom {
        /// What (a spell or a permanent the ability targeted).
        target: TargetSpec,
    },
    /// "If that creature would die this turn, exile it instead" (Mawloc):
    /// a replacement effect (CR 614.1a) on each object the spec names, for
    /// the rest of the turn and for that object only — a creature that left
    /// the battlefield and came back is a new object (CR 400.7) and dies as
    /// usual. A token is exiled instead as well, and does not die.
    ExileIfDiesThisTurn {
        /// Which creature.
        target: TargetSpec,
    },
    /// "It can't be regenerated this turn" (Disintegrate): a regeneration
    /// shield is not applied to the objects the spec names for the rest of
    /// the turn (CR 701.19c) — a shield may still be created, it just
    /// saves nothing. For that object only, as `ExileIfDiesThisTurn`: one
    /// that left the battlefield and came back is a new object (CR 400.7).
    CantBeRegeneratedThisTurn {
        /// Which permanent.
        target: TargetSpec,
    },
    /// Creatures actually dealt damage by this resolving source so far
    /// cannot be regenerated this turn, including redirected recipients.
    DamagedThisWayCantBeRegenerated,
    /// Discover N (CR 701.57a): "Exile cards from the top of your library
    /// until you exile a nonland card with mana value N or less. You may
    /// cast that card without paying its mana cost if the resulting spell's
    /// mana value is less than or equal to N. If you don't cast it, put
    /// that card into your hand. Put the remaining exiled cards on the
    /// bottom of your library in a random order." (Trumpeting Carnosaur.)
    ///
    /// The exiling and the random bottom happen as the ability resolves;
    /// the cast is offered as soon as the resolution is over, before anybody
    /// receives priority (the engine's `GameState::discovered`), and a card
    /// that cannot be cast, or that its owner declines, goes to the hand.
    Discover {
        /// N: the highest mana value that stops the exiling.
        mana_value: u8,
    },
    /// "Reveal the top `count` cards of your library. For each card type,
    /// you may put a card of that type from among the revealed cards into
    /// your hand. Put the rest on the bottom of your library in a random
    /// order." (Atraxa, Grand Unifier.)
    ///
    /// One question per card type (CR 205.2a) that a revealed card still in
    /// the library has, in that rule's order: up to one card of that type.
    /// A card taken for one type is out of the later questions, which is
    /// what "a card of that type" for each type means for a card with two:
    /// it is put into the hand once, for one of them, and every set of
    /// cards the sentence allows is some sequence of answers.
    RevealTopOnePerType {
        /// How many cards are revealed.
        count: u8,
    },
    /// Counter a spell on the stack; it goes to exile instead of the
    /// graveyard (Force of Negation).
    CounterTargetSpellToExile,
    /// Counter each targeted spell on the stack.
    CounterTargetSpell,
    /// Counter an activated or triggered ability on the stack (Tishana's
    /// Tidebinder).
    CounterTargetAbility,
    /// Counter the exact stack ability captured by the triggering event.
    /// This does not target that ability or any copy of it.
    CounterEventAbility,
    /// Remove the exact event creature incarnation from combat.
    RemoveEventObjectFromCombat {
        /// Unblock attackers originally blocked only by this creature.
        unblock: bool,
    },
    /// Counter each target in this group, spell or ability (Ertai Resurrected).
    CounterTargetSpellOrAbility,
    /// The permanent whose ability an earlier [`Effect::CounterTargetAbility`]
    /// of the same resolution countered loses its abilities, for as long as
    /// the source of this effect remains on the battlefield (Tishana's
    /// Tidebinder).
    ///
    /// `source_filter` is the printed restriction — the Tidebinder's rider
    /// reaches "an artifact, creature, or planeswalker" and nothing else —
    /// and it is data on the card rather than a rule in the engine because
    /// the next card to say this will draw the line somewhere else.
    TargetSourceLosesAbilities {
        /// Which permanents the rider reaches.
        source_filter: &'static Filter,
    },
    /// Register delayed mana at the beginning of the controller's next main
    /// phase, first or second (Mana Drain): mana equal to the first target's
    /// mana value.
    DelayedManaAtNextMain {
        /// Color of the mana.
        color: ManaColor,
    },
    /// "Change the target of target spell" (CR 115.7a): each target of the
    /// first target (a spell or ability on the stack) moves to **another**
    /// target that is legal for that spell and matches `to`. It is all of them
    /// or none, and with no such target the original stays, even if it is
    /// illegal by then. Misdirection passes `Filter::Any`; Hydroelectric
    /// Specimen passes `Filter::This` ("to this creature"). A player passes
    /// only `Filter::Any`, since a filter reads objects. Both cards print
    /// "with a single target", which no filter reads yet (#249), so a spell
    /// with more than one target is left alone.
    ChangeTarget {
        /// What the new target must match, beside being legal for the spell.
        to: &'static Filter,
    },
    /// "You may choose new targets for target spell or ability" (CR 115.7d):
    /// any number of the first target's targets may stay as they are, and a
    /// new one must be legal for that spell (Deflecting Swat).
    ChooseNewTargets,
    /// Exchange control of the source and the first target (Gilded
    /// Drake); if no exchange happens (no/illegal target), sacrifice the
    /// source.
    ExchangeControlOrSacrifice,
    /// Exchange control of the first target and the second (Oko, Thief of
    /// Crowns' −5). CR 701.12a–b: if either is gone or both have one
    /// controller, nothing changes hands.
    ExchangeControl,
    /// You and the player named by `with` exchange the greatest-mana-value
    /// permanent each controls matching `filter`. Each controller breaks
    /// their own ties. The exchange happens only if both transfers can.
    ExchangeGreatestManaValue {
        /// Which permanents participate in this exchange.
        filter: &'static Filter,
        /// The other player; the first player named participates.
        with: PlayerRel,
    },
    /// For each player in `who`, that player chooses up to one matching
    /// permanent they control and it is destroyed (The True
    /// Scriptures I).
    DestroyChosenForPlayers {
        /// Who chooses.
        who: PlayerRel,
        /// What may be destroyed.
        filter: &'static Filter,
    },
    /// In active-player order, each player keeps as many matching permanents
    /// as the player with the fewest; everyone sacrifices the rest together.
    EqualizePermanents {
        /// The kind of permanent to balance.
        filter: &'static Filter,
    },
    /// Each player privately keeps as many hand cards as the smallest hand;
    /// all unchosen cards are discarded only after everyone has chosen.
    EqualizeHands,
    /// Each player in `who` discards `count` cards (their choice).
    DiscardForPlayers {
        /// Who discards.
        who: PlayerRel,
        /// How many cards.
        count: u8,
    },
    /// Each named player discards a computed number of cards. All choices
    /// precede the simultaneous discard; `Recipient` is that player.
    DiscardAmountForPlayers {
        /// Players who discard.
        who: PlayerRel,
        /// Amount evaluated for each player as this instruction begins.
        amount: Amount,
    },
    /// Each named player sacrifices a computed number of matching permanents.
    /// Choices are made in APNAP order before any permanent is sacrificed.
    SacrificeAmountForPlayers {
        /// Players who sacrifice their own permanents.
        who: PlayerRel,
        /// Eligible permanents.
        filter: &'static Filter,
        /// Amount evaluated for each player as this instruction begins.
        amount: Amount,
    },
    /// Each named player discards one card; you draw for each who cannot.
    /// All discard selections precede the simultaneous discards (CR 101.4).
    DiscardEachOrDraw {
        /// Who must discard.
        who: PlayerRel,
    },
    /// The chosen player reveals their entire hand; this spell's controller
    /// chooses one matching card for that player to discard (Thoughtseize).
    /// If none match, reveal the hand without asking an impossible choice.
    RevealHandDiscard {
        /// Which cards the controller may choose from the revealed hand.
        filter: &'static Filter,
    },
    /// The resolving controller privately looks at the chosen player's hand.
    /// Nothing is revealed to the other players and no card changes zones.
    LookAtChosenHand,
    /// Privately inspect a seeded random subset of a player's hand.
    LookAtRandomFromHand {
        /// Owner of the hand; the resolving controller looks.
        who: PlayerRel,
        /// Maximum number of distinct cards inspected.
        count: Amount,
    },
    /// Privately inspect a hand, then choose matching cards for its owner to discard.
    LookHandDiscard {
        /// Owner of the inspected hand.
        player: PlayerRel,
        /// Number chosen, limited by the available matching cards.
        count: Amount,
        /// Selectable cards; the controller still inspects the entire hand.
        filter: &'static Filter,
    },
    /// Privately inspect the top cards without moving or reordering them.
    LookAtTopOf {
        /// Library to inspect; the resolving controller is the viewer.
        player: PlayerRel,
        /// Maximum number of top cards.
        count: u8,
    },
    /// Reveal the top card; move it only if it matches the printed condition.
    RevealTopIf {
        /// Matching characteristics.
        filter: &'static Filter,
        /// Destination and entry state of a match.
        find: Find,
    },
    /// Each player in `who` discards their whole hand (Wheel of Fortune:
    /// "each player discards their hand"). Nobody chooses: every card goes,
    /// and each is a discard of its own (CR 701.9a), as the journal says.
    DiscardHand {
        /// Whose hands.
        who: PlayerRel,
    },
    /// Discard random cards, using the game's seeded RNG (Mind Twist).
    DiscardRandom {
        /// Players whose hands lose cards.
        who: PlayerRel,
        /// Number of cards, capped by each hand's size.
        count: Amount,
    },
    /// Put all creature cards from all graveyards onto the battlefield
    /// under your control (The True Scriptures III).
    AllGraveyardCreaturesToBattlefield,
    /// Put every card matching `filter` in your graveyard onto the
    /// battlefield, tapped when `tapped`: World Shaper's "return all land
    /// cards from your graveyard to the battlefield tapped", which Lumra,
    /// Bellow of the Woods prints too. Nothing is targeted or chosen; the
    /// cards are the ones there as the effect resolves.
    YourGraveyardToBattlefield {
        /// Which cards.
        filter: &'static Filter,
        /// Whether they enter tapped.
        tapped: bool,
    },
    /// "Earthbend N" (CR 701.66a): "Target land you control becomes a 0/0
    /// land creature with haste in addition to its other types. Put N +1/+1
    /// counters on it. When that land dies or is put into exile, return it
    /// to the battlefield tapped under your control."
    ///
    /// The land is the ability's first target, which the card states as
    /// `TargetReq::one(TargetSpec::Object(&Filter::YOUR_LAND))` beside it.
    /// The animation lasts indefinitely and binds that object, so the land
    /// that comes back is a new object and a plain land again (CR 400.7).
    /// The last sentence is a delayed triggered ability (CR 603.7) whose
    /// controller and source are this ability's (CR 603.7d, 603.7e); it
    /// triggers once (CR 603.7b) and uses the stack.
    Earthbend(u16),
    /// "Return it to the battlefield tapped under your control", where "it"
    /// is a card that has just gone to a graveyard or into exile: the
    /// delayed trigger [`Effect::Earthbend`] leaves behind. `target` is
    /// [`TargetSpec::EventObject`]; nothing is targeted. A card that is no
    /// longer in a graveyard or in exile stays where it is (CR 603.7c).
    ReturnToBattlefieldTapped {
        /// The card (`EventObject`).
        target: TargetSpec,
    },
    /// "Transform this creature" (CR 701.27a): the source turns over to its
    /// other face where it stands. Only a permanent represented by a
    /// transforming double-faced card does (CR 701.27d) — a token copy or a
    /// clone of one turns over nothing. It is the same object, and every
    /// effect on it goes on applying (CR 712.15). An ability that finds its
    /// source already transformed since it was put on the stack does nothing
    /// (CR 701.27g).
    TransformSource,
    /// "Transform [this] at the beginning of the next upkeep" (Archangel
    /// Avacyn): a delayed trigger that fires in the next upkeep whoever's
    /// turn it is, and does nothing if the permanent has left or has already
    /// transformed since it was created (CR 701.27g).
    TransformSourceAtNextUpkeep,
    /// Exile the source, then return it to the battlefield as the given face
    /// (Sheoldred's flip, the Ojers' dies triggers, saga final chapters). Not
    /// "transform this", which is [`Effect::TransformSource`]: the same
    /// permanent turning over, where this is a new object that enters.
    ExileSelfReturnAsFace {
        /// The face to return as (0 = front).
        face: u8,
        /// Under whose control the card comes back: its owner's (`true`) or
        /// that of the player who controls the resolving ability (`false`).
        ///
        /// The same field, and the same question, as [`Effect::Blink`]'s and
        /// [`Effect::GraveyardToBattlefield`]'s. The card that returns is a
        /// new object (CR 400.7), so a control effect that held the one that
        /// was exiled is gone with it, and the new one enters under the
        /// control the sentence names. Sheoldred's `{4}{B}` and the Ojers'
        /// dies triggers print "under its owner's control" and take `true`;
        /// Fable of the Mirror-Breaker III, Welcome to … III and Journey to
        /// Eternity print "under your control" and take `false`, and so does
        /// The True Scriptures III, whose "return it to the battlefield"
        /// names nobody: the player the effect instructs puts it there
        /// (CR 110.2a), the Saga's controller (CR 603.3a).
        ///
        /// Only control is chosen here. The owner never changes (CR 108.3).
        owner_control: bool,
    },
    /// Each player in `who` chooses a matching permanent they control to
    /// sacrifice. With `You` and `Filter::This`, sacrifice the source even
    /// when the ability targets a different object (Rekindling Phoenix).
    SacrificeFilter {
        /// Who sacrifices.
        who: PlayerRel,
        /// What may be sacrificed.
        filter: &'static Filter,
    },
    /// Every player sacrifices all permanents they control matching `filter`
    /// (City in a Bottle, Golgothian Sylex).
    SacrificeAll {
        /// Which permanents are sacrificed by their controllers.
        filter: &'static Filter,
    },
    /// Roll a `sides`-sided die and put each target into its owner's library
    /// beneath the top X cards, where X is the result (Underdark Rift: `d10`).
    RollDiePutTargetIntoLibraryBeneathTop {
        /// Number of sides on the die (`10` for a d10).
        sides: u8,
    },
    /// Put each target into its owner's library beneath this many cards.
    PutTargetIntoLibraryBeneathTop {
        /// Number of cards to leave above each target.
        count: Amount,
    },
    /// "Sacrifice a [filter]. If you sacrifice a [`if_it_was`] this way,
    /// [then]." (Serendib Djinn: a land, and 3 damage to you if it was an
    /// Island.) You choose one permanent you control matching `filter` and
    /// sacrifice it; nothing to choose, nothing happens (CR 609.3). `then`
    /// runs only when the sacrificed permanent, as it last existed on the
    /// battlefield (CR 608.2h), matched `if_it_was`.
    SacrificeOneThen {
        /// What is sacrificed.
        filter: &'static Filter,
        /// What it must have been for `then` to happen.
        if_it_was: &'static Filter,
        /// What happens if it was.
        then: &'static [Effect],
    },
    /// Each player in `who` returns a permanent they control matching the
    /// filter to its owner's hand (their choice; the Ravnica bounce lands —
    /// "when this land enters, return a land you control to its owner's
    /// hand").
    ///
    /// **Nothing here targets.** The card does not print the word, so
    /// CR 115.1 does not apply: the permanent is picked while the ability
    /// resolves (CR 608.2d), hexproof and ward never answer, and nothing
    /// triggers on becoming a target. That is not a detail of the wording —
    /// a bounce land can return a hexproof creature's land, and a targeted
    /// spelling would let a single protected permanent make the whole
    /// ability do nothing.
    ///
    /// **Its owner's hand, never the chooser's**, which CR 400.3 supplies
    /// whatever the card says: a Forest borrowed off another battlefield
    /// goes home rather than joining the borrower's hand.
    ///
    /// Not [`CostPart::ReturnToHand`], which is the same movement bought at
    /// a different moment: a cost is paid while an ability is activated and
    /// an unpayable one means the ability is never announced, while this
    /// happens on resolution and a player with nothing to return simply
    /// does nothing (CR 608.2d "as much as possible"). Quirion Ranger
    /// prints the first sentence and Azorius Chancery the second.
    ///
    /// Mandatory, because the printed sentence is. "You may return …" is
    /// this effect inside a [`Effect::MayDo`], which is where the word
    /// belongs — a flag here would put the decision on the rule instead of
    /// on the card.
    ///
    /// [`CostPart::ReturnToHand`]: crate::CostPart::ReturnToHand
    ReturnChosenToHand {
        /// Who chooses and returns.
        who: PlayerRel,
        /// What may be returned.
        filter: &'static Filter,
    },
    /// "Untap up to N [permanents]" with no "target" (Treachery, Frantic
    /// Search): the controller picks them as the effect resolves, any
    /// controller's, so a permanent with shroud is as good as any.
    UntapChosen {
        /// What may be untapped.
        filter: &'static Filter,
        /// The most that may be.
        count: u8,
    },
    /// Remove all counters from all permanents; the source enters with
    /// that many +1/+1 counters (Thief of Blood).
    DrainAllCountersIntoSelf,
    /// Shuffle your graveyard into your library (Spirit Water Revival's
    /// waterbend outcome).
    ShuffleGraveyardIntoLibrary,
    /// Each player in `who` shuffles their hand, their graveyard, or both
    /// into their library (Timetwister: "each player shuffles their hand
    /// and graveyard into their library"). The cards move together, then
    /// each of those players shuffles; a commander among them may go to
    /// the command zone instead (CR 903.9b).
    ShuffleIntoLibrary {
        /// Whose cards, and whose library.
        who: PlayerRel,
        /// The hand goes in.
        hand: bool,
        /// The graveyard goes in.
        graveyard: bool,
    },
    /// Each player in `who` shuffles their library ("you may have that
    /// player shuffle", Natural Selection, inside a `MayDo`).
    ShuffleLibrary {
        /// Whose library.
        who: PlayerRel,
    },
    /// "You may …": the controller is asked, and `effects` run only on a
    /// yes — a choice an effect offers, announced while the effect is
    /// applied (CR 608.2d).
    ///
    /// A block rather than a flag on each effect, because the printed word
    /// covers a whole clause — Ondu Cleric's "you may gain life equal to
    /// the number of Allies you control" is one decision, not one per
    /// operation the clause expands into.
    ///
    /// It is not decoration. Every card here that printed it was written as
    /// if the ability were mandatory, and each has a board where the
    /// automatic answer is the wrong one: a +1/+1 counter on a creature
    /// about to be sacrificed for having the greatest power, life gained
    /// while a "whenever you gain life" trigger is pointed the other way.
    /// The whole point of a "may" is that the player is allowed to decline,
    /// so the engine has to ask.
    MayDo {
        /// What happens on a yes.
        effects: &'static [Effect],
    },
    /// Let the first player named by `player` decide whether to perform the
    /// nested instructions. Their decision does not change the resolving
    /// ability's controller or the meaning of "you" in those instructions.
    MayDoFor {
        /// The player who decides; no question is asked if nobody is named.
        player: PlayerRel,
        /// Instructions performed on acceptance.
        effects: &'static [Effect],
    },
    /// Register a delayed trigger for the next spell matching `filter`
    /// this controller casts during the current turn. The event spell is
    /// available to the triggered instructions as `EventObject`.
    WhenNextSpellCastThisTurn {
        /// Which spell consumes the delayed trigger.
        filter: &'static Filter,
        /// The delayed trigger's instructions.
        effects: &'static [Effect],
    },
    /// The exact spell which triggered this ability enters with additional
    /// +1/+1 counters if it resolves as a permanent spell.
    EventSpellEntersWithP1P1 {
        /// Additional counters on entry.
        n: u32,
    },
    /// Have the named creature explore: reveal its controller's top library
    /// card, put a revealed land into their hand, otherwise put a +1/+1
    /// counter on the creature and optionally put the revealed card into
    /// that player's graveyard.
    Explore {
        /// The creature that explores.
        target: TargetSpec,
    },
    /// Add fixed mana which remains in the pool until the combat phase ends.
    AddCombatMana {
        /// Mana color.
        color: ManaColor,
        /// Number of mana units.
        amount: u16,
    },
    /// Optionally behold a matching permanent you control or a matching card
    /// in your hand (CR 701.4), then perform the supplied instructions.
    MayBehold {
        /// The quality of the card or permanent to behold.
        filter: &'static Filter,
        /// Instructions performed only after a successful behold.
        then: &'static [Effect],
    },
    /// "You may …. Do this only once each turn." (The Reaper, King No More.)
    ///
    /// What is limited is the optional action. A yes uses the turn's one go;
    /// a no and a countered ability do not, so the ability triggers and asks
    /// again. Once its controller has taken the action it does not trigger
    /// for the rest of the turn (CR 603.2h; below rules revision 6 it still
    /// did, and did nothing), and one that was already on the stack asks
    /// nothing as it resolves. Neither does one whose action has become
    /// impossible (CR 608.2d): the card to put onto the battlefield has left
    /// the graveyard. The limit is kept per object, so a source that left the
    /// battlefield and came back is a new object with a fresh turn (CR
    /// 400.7), and per player, so a source that changed sides offers the
    /// action to its new controller.
    ///
    /// "If you haven't added mana with this ability this turn, you may add …"
    /// (Carpet of Flowers) is the same limit said as a condition: written with
    /// [`Self::AddMana`] first, an amount of 0 asks nothing and spends nothing.
    MayDoOnceEachTurn {
        /// What happens on a yes.
        effects: &'static [Effect],
    },
    /// "When you do, …": creates a reflexive triggered ability
    /// (CR 603.12). It is written as the **last** op of a list that
    /// resolves off the stack, directly after the action it waits for. It
    /// checks that action against what this resolution has already done,
    /// and creates nothing when the action did not happen.
    ///
    /// Two nearby shapes looked like this one and are not.
    /// - It is not a [`crate::ability::Trigger`]. CR 603.7a says the
    ///   ability "won't trigger until it has actually been created". Brokers
    ///   Hideout's half, written as a leaves-the-battlefield trigger, fired
    ///   on a bounce in response. CR 603.12's Manticore example rules that
    ///   reading out.
    /// - It is not the rest of the action's own list, or an `If…` beside
    ///   it. Those run inside the same resolution. They put nothing on the
    ///   stack, give nobody priority, and cannot choose a target after the
    ///   action. Eden's "another target permanent card" may take a card its
    ///   own mill has just put into the graveyard.
    ///
    /// `lints::every_reflexive_sits_where_it_can_trigger` holds the
    /// placement. The engine counts any departure of the source by effect
    /// as the sacrifice, and that is exact only in that shape.
    Reflexive {
        /// The event, checked against this resolution's earlier events.
        when: ReflexiveEvent,
        /// What the triggered ability does when it resolves.
        effects: &'static [Effect],
        /// Its target. It is chosen as the ability is put on the stack
        /// (CR 603.3d, which applies CR 601.2c), not while the resolution
        /// that created it runs. It is `Option<TargetSpec>` and not a
        /// [`TargetReq`] because that is what a synthetic trigger carries.
        /// The spec says how many: exactly one object, or
        /// [`TargetSpec::ObjectOfEachOpponent`]'s up to one per opponent
        /// (The Balrog of Moria), asked opponent by opponent as the printed
        /// path asks it.
        target: Option<TargetSpec>,
    },
    /// Branch on whether the spell was kicked (paid its additional cost).
    IfKicked {
        /// Effects when kicked.
        then: &'static [Effect],
        /// Effects otherwise.
        otherwise: &'static [Effect],
    },
    /// Branch on any [`crate::Condition`] — "draw a card **if you control
    /// an artifact**", "add {B}{B}{B}{B}{B} **instead if** there are seven
    /// or more cards in your graveyard".
    ///
    /// The general form of the six neighbours around it, and the reason it
    /// is worth having beside them: a `Condition` is already the vocabulary
    /// an activation gate and an intervening `if` are written in, and every
    /// sentence added there was readable in those two positions and
    /// unsayable in an effect list. Threshold gated Barbarian Ring's
    /// activation and could not make Cabal Ritual's mana bigger; the same
    /// count, the same seat, two different answers.
    ///
    /// The condition is read **as this effect runs**, not when the ability
    /// was put on the stack: CR 608.2 resolves an instruction in the order
    /// it is written, so a card whose earlier half filled the graveyard
    /// asks the later half about the graveyard it just filled.
    ///
    /// `otherwise` is a list and not an `Option`, because "add {U}, or {B}
    /// instead" and "draw a card if you control an artifact" are the same
    /// shape with an empty else — and an `Option` would put the difference
    /// in the type rather than in the card.
    IfCondition {
        /// The sentence asked.
        condition: crate::Condition,
        /// Effects when it holds.
        then: &'static [Effect],
        /// Effects when it does not.
        otherwise: &'static [Effect],
    },
    /// "Flip a coin. If you win the flip, … If you lose the flip, …"
    /// (CR 705): the ability's controller flips once, from the game's
    /// seeded generator, and the one branch the flip names runs (CR 705.2:
    /// the flip is won or lost only by the player who flipped). Either list
    /// may be empty: Mijae Djinn does nothing when it wins.
    /// Flip a coin for opposite life changes; the winner decides whether to repeat
    /// with the stake multiplied. The entire contest is one resolving instruction.
    FlipCoinLifeExchangeRepeat {
        /// The other player in the contest.
        opponent: PlayerRel,
        /// Life gained and lost on the first flip.
        initial: Amount,
        /// Factor applied before each repeated flip.
        multiplier: u32,
    },
    /// Flip once and run the corresponding win or loss branch.
    FlipCoin {
        /// Effects when the controller wins the flip.
        won: &'static [Effect],
        /// Effects when the controller loses it.
        lost: &'static [Effect],
    },
    /// "…if this is the first time this ability has resolved this turn. If
    /// it's the second time, …. If it's the third time, …." (Omnath, Locus
    /// of Creation.) The nth effect runs as this ability resolves for the
    /// nth time this turn, and a resolution past the end of the list does
    /// nothing.
    ///
    /// The count is the ability's own, kept per object and ability index in
    /// the turn's tally (`GameState::ability_fires` in the engine), so a
    /// source that left the battlefield and came back starts over
    /// (CR 400.7). It is counted as this effect runs, which is the ability
    /// resolving when the effect is the whole of it, as Omnath's is.
    NthResolutionThisTurn {
        /// One effect per resolution, the first time first.
        effects: &'static [Effect],
    },
    /// The source gains the prepared marker (Emeritus of Woe's
    /// re-prepare trigger).
    BecomePrepared,
    /// Give this exact permanent the saddled designation until end of turn.
    BecomeSaddled,
    /// The targeted permanent becomes prepared if it has a prepare spell.
    BecomeTargetPrepared,
    /// "… target … if it's [filter]": the effects run only when the first
    /// target, as it is when this runs, matches `filter` (Prismatic Ending:
    /// "Exile target nonland permanent if its mana value is less than or
    /// equal to the number of colors of mana spent to cast this spell").
    ///
    /// The condition is not a targeting restriction: the target is chosen
    /// by the requirement alone (CR 601.2c), before the costs are paid
    /// (CR 601.2h) that converge counts, and a target that fails `filter`
    /// is still a legal one — the spell resolves and does nothing to it.
    IfTargetMatches {
        /// What the target has to be.
        filter: &'static crate::Filter,
        /// Effects when it is.
        then: &'static [Effect],
    },
    /// "… that creature if it [filter]": the effects run only when the
    /// event object, as it is when this runs, matches `filter`. Written for
    /// a delayed trigger's "that creature" ([`TargetSpec::EventObject`],
    /// [`Self::AtNextEndStep`]): Berserk's "destroy that creature if it
    /// attacked this turn", Nettling Imp's "destroy it … if it didn't attack
    /// this turn". An event object that has left its zone is none, so the
    /// effects do not run (CR 603.7c), whatever `filter` says.
    IfEventObjectMatches {
        /// What the event object has to be.
        filter: &'static crate::Filter,
        /// Effects when it is.
        then: &'static [Effect],
    },
    /// Branch when at least N creatures died this turn (Emeritus of
    /// Woe's re-prepare condition).
    IfCreaturesDiedAtLeast {
        /// Threshold.
        n: u32,
        /// Effects when the condition holds.
        then: &'static [Effect],
    },
    /// Branch: "if this is the `times`th time this ability has resolved this
    /// turn" (Nissa, Resurgent Animist: "Then if this is the second time
    /// this ability has resolved this turn, …"). The engine counts every
    /// resolution of an ability of one object in its per-turn record, this
    /// one included, and the branch runs when the count is exactly `times`:
    /// a third resolution is not the second. The object is the source as it
    /// is now (CR 400.7), so a Nissa that left and came back is a new object
    /// whose abilities start counting again.
    IfResolvedTimesThisTurn {
        /// The count at which the branch runs.
        times: u32,
        /// Effects when it does.
        then: &'static [Effect],
    },
    /// Branch: "if this ability has been activated `n` or more times this
    /// turn" (Dragon Whelp). A count of **activations**, not resolutions:
    /// an ability is activated once it is put on the stack and its costs
    /// are paid (CR 602.2), so four stacked activations have all been
    /// activated before the first of them resolves, and that one already
    /// sees four. The engine counts an ability's activations only when its
    /// effects carry this branch, in the per-turn tally of that ability of
    /// that object; a source that left and came back is a new object whose
    /// count starts again (CR 400.7).
    IfActivatedThisTurnAtLeast {
        /// The count from which the branch runs, this activation included.
        n: u8,
        /// Effects when it does.
        then: &'static [Effect],
    },
    /// Branch: you didn't lose life this turn (Luminarch Ascension).
    IfNotLostLifeThisTurn {
        /// Effects when the condition holds.
        then: &'static [Effect],
    },
    /// Branch: you control a `filter`-matching permanent with the
    /// greatest cmc among `filter`-matching permanents (or tied; Padeem).
    IfControlGreatestCmc {
        /// The comparison class.
        filter: &'static Filter,
        /// Effects when the condition holds.
        then: &'static [Effect],
    },
    /// Branch: the source has no counters of this kind left.
    ///
    /// "**If** there are no depletion counters on this land, sacrifice it"
    /// — the second half of the sentence whose first half is the mana, and
    /// an ordinary effect rather than a trigger or a state-based action,
    /// because that is how the card prints it. The ability removes a
    /// counter as a cost ([`crate::CostPart::RemoveCounterSelf`]), makes its
    /// mana, and then asks this; a land activated for the last time is
    /// therefore in the graveyard before anybody gets priority back
    /// (CR 605.3b).
    ///
    /// Counted over every `//! Oracle:` header on 2026-09-16, the pool
    /// prints the sentence on exactly **six** cards: the five Mercadian
    /// Masques depletion lands and Gemstone Mine, which says "mining"
    /// where they say "depletion" and is otherwise the same card. That is
    /// why the kind is a parameter and the "no" is not: Magic prints the
    /// comparison against zero and no other, so a threshold field would be
    /// a number no card has ever written.
    ///
    /// The source must still be there for the condition to hold. "There
    /// are no counters on this land" presupposes the land, and a permanent
    /// that has already left has no counters in exactly the way an empty
    /// set does not — reading the absent object as zero would sacrifice
    /// something twice.
    IfNoCountersOnSelf {
        /// Which counter has to have run out.
        kind: CounterKind,
        /// Effects when it has (`&[Effect::SacrificeSelf]`, on all six).
        then: &'static [Effect],
    },
    /// Branch on the event object's power (Tribute to the World Tree):
    /// `then` when power >= `n`, else `otherwise`.
    IfEventPowerAtLeast {
        /// Threshold.
        n: i16,
        /// Effects when power >= n.
        then: &'static [Effect],
        /// Effects otherwise.
        otherwise: &'static [Effect],
    },
    /// Twice X (Heliod's Intervention lifegain mode) — helper amount.
    GainLifeDoubleX,
    /// Search your library for matching cards (server-side filtered).
    ///
    /// One [`Find`] per card the search may produce, in the order the card
    /// text names them: Cultivate's "put one onto the battlefield tapped and
    /// the other into your hand" is two finds with different destinations,
    /// and Rampant Growth is one. A single `dest`/`tapped` pair used to be
    /// the whole vocabulary here, which is why every card that fetches two
    /// lands was inexpressible.
    ///
    /// A filtered search reveals finds going to hand or library top.
    /// The search begins even when nothing is found. "You **may** search your library" is asked
    /// before it begins: [`Self::MayDo`] around this effect
    /// ([`Self::MayDoFor`] around [`Self::SearchLibraryOf`] for another
    /// player), so whoever declines has not searched and shuffles nothing.
    SearchLibrary {
        /// What to find.
        filter: &'static Filter,
        /// Where each found card goes, positionally. `finds.len()` is how
        /// many cards may be found.
        finds: &'static [Find],
        /// Whether you may find fewer than `finds.len()` ("up to"). Older
        /// definitions also write "you may" with it, which begins the search
        /// unasked.
        optional: bool,
    },
    /// Search your library for one matching card and reveal it without
    /// moving it or shuffling. Later instructions can use its name.
    RevealLibrarySearch {
        /// What to find.
        filter: &'static Filter,
        /// Whether finding no card is allowed.
        optional: bool,
    },
    /// Each player in the relation who cast a spell this turn with the same
    /// name as a card revealed earlier in this resolution loses life once.
    PlayersWhoCastRevealedNameThisTurnLoseLife {
        /// Which players are checked.
        who: PlayerRel,
        /// Life lost by each qualifying player.
        amount: Amount,
    },
    /// Find up to two basic lands sharing a land subtype, enter them tapped,
    /// then shuffle. A single basic land may be found by itself.
    SearchSharedLandType,
    /// Search for one card, put it onto the battlefield if its mana value is
    /// at most `value`, otherwise offer the generic difference and put it in
    /// its owner's graveyard if unpaid. Follow with an explicit shuffle.
    SearchWithManaDifference {
        /// Search quality.
        filter: &'static Filter,
        /// Mana value of the previously sacrificed object.
        value: Amount,
    },
    /// Each living player searches their own library for one matching card.
    /// Choices precede every placement (APNAP); an explicit shuffle follows.
    EachPlayerSearchBeforeShuffle {
        /// Required quality; finding no card is permitted in a hidden zone.
        filter: &'static Filter,
        /// Destination and entry modifications for the one found card.
        find: &'static Find,
    },
    /// Search without the implicit shuffle: the effect list must place its
    /// explicit shuffle after intervening instructions (Gamble).
    SearchLibraryBeforeShuffle {
        /// What to find.
        filter: &'static Filter,
        /// Where each card goes.
        finds: &'static [Find],
        /// Whether fewer cards may be found.
        optional: bool,
    },
    /// Scry N.
    Scry {
        /// How many.
        amount: Amount,
    },
    /// Surveil N (CR 701.25a).
    ///
    /// Its own variant rather than a flag on [`Self::Scry`], because the two
    /// differ in where the cards a player does *not* keep end up — and a
    /// graveyard is a public zone somebody else's card reads. Delirium,
    /// threshold, escape and every "whenever a creature card is put into a
    /// graveyard" trigger can see a surveil and can never see a scry.
    ///
    /// No `SurveilFor`: every one of the reference corpus's 228 surveil
    /// lines is the controller's own library, and a card that made somebody
    /// else surveil would be putting cards into *their* graveyard, which is
    /// a different sentence rather than a parameter.
    Surveil {
        /// How many.
        amount: Amount,
    },
    /// The controller looks at and arranges the top cards of the named
    /// player's library (Jace's +2). The controller makes the choice.
    ScryFor {
        /// Whose library.
        player: PlayerRel,
        /// How many.
        amount: Amount,
    },
    /// Exile all cards from a player's library, then they shuffle their
    /// hand into their library (Jace's ultimate).
    ExileLibraryAndShuffleHand {
        /// Who.
        player: PlayerRel,
    },
    /// All objects matching a filter get P/T set to computed values until
    /// a duration ends (Karn's animation).
    SetPTFilter {
        /// Which objects.
        filter: &'static Filter,
        /// New power (may be computed, e.g. `TargetCmc`).
        power: Amount,
        /// New toughness.
        toughness: Amount,
        /// How long.
        duration: crate::static_ability::Duration,
    },
    /// Mill cards.
    Mill {
        /// How many.
        amount: Amount,
        /// Who.
        target: PlayerRel,
    },
    /// "Its controller adds an additional {R}" (Gauntlet of Might, Wild
    /// Growth): `amount` mana of `color` in the pool of each player `who`
    /// names, which need not be the ability's controller. A trigger on a
    /// permanent tapped for mana names the permanent's controller as
    /// `PlayerRel::ControllerOfEvent`: the tapped permanent is the event's
    /// object, and only its controller can have activated its mana ability
    /// (CR 602.2).
    ///
    /// Mana like [`Self::AddMana`]'s in every other way: a triggered ability
    /// with no target that makes it is a mana ability (CR 605.1b).
    AddManaFor {
        /// Whose pool.
        who: PlayerRel,
        /// Which type.
        color: ManaColor,
        /// How much.
        amount: u16,
    },
    /// Add mana of a type the triggering activation produced, chosen by
    /// and added to the player who activated it (Mana Flare).
    AddManaLikeEvent {
        /// How much additional mana of one chosen type.
        amount: u16,
    },
    /// Add mana to your pool.
    ///
    /// Prefer the constructors — [`Effect::mana`], [`Effect::mana_choice`],
    /// [`Effect::mana_of_any_color`] — which read like the printed line.
    AddMana {
        /// Which colors are available.
        source: ManaSource,
        /// How much (dynamic amounts evaluate on resolution: Harabaz Druid
        /// produces one per Ally).
        amount: Amount,
        /// How the amount is distributed among the available colors.
        distribution: ManaDistribution,
        /// What the mana may be spent on, if restricted.
        restriction: Option<ManaRestriction>,
    },
    /// Add a subtype-granting note — placeholder for M2 (changeling etc.).
    GrantSubtype {
        /// Subtype.
        subtype: SubtypeId,
    },
    /// Put counters on each legal object target in the current group, or on
    /// the source if there is no object target requirement. A player target
    /// alone leaves the counters on the source.
    AddCounter {
        /// Counter kind.
        kind: CounterKind,
        /// How many.
        amount: Amount,
    },
    /// Put any number up to `amount` counters on the source, without this
    /// instruction increasing its total above `maximum` (including any
    /// multiplying replacements). An already greater total is unchanged.
    AddCountersUpTo {
        /// Counter kind.
        kind: CounterKind,
        /// Largest amount the controller may choose.
        amount: Amount,
        /// Largest resulting total this instruction may produce.
        maximum: u16,
    },
    /// Put one linked counter on the target land, setting its basic land
    /// type while any counter of this kind remains.
    MarkLandWithCounter {
        /// Counter to place and remember for this source incarnation.
        kind: CounterKind,
        /// The new basic land type.
        subtype: SubtypeId,
    },
    /// Create a recurring own-upkeep cleanup for this source incarnation.
    ScheduleLinkedCounterCleanup {
        /// The linked counter kind.
        kind: CounterKind,
        /// The recurring cleanup instructions, using the captured incarnation.
        effects: &'static [Effect],
    },
    /// Remove every counter of the given kind from one still-eligible land.
    CleanLinkedCounters {
        /// The linked counter kind.
        kind: CounterKind,
    },
    /// Take `n` counters of `kind` off the source (Living Artifact: "you
    /// may remove a vitality counter from this Aura. If you do, you gain 1
    /// life").
    ///
    /// The instruction [`crate::CostPart::RemoveCounterSelf`] is as a cost,
    /// for the sentence that pays it as the ability resolves: "you may
    /// [do something]. If you do, [effect]" makes the action a cost paid on
    /// resolution (CR 118.12), so it is written as the head of an
    /// [`Self::MayDo`] list, with what "if you do" gives after it. A player
    /// can't choose an impossible option (CR 608.2d), so the question is
    /// asked only while the source is on the battlefield with `n` of them;
    /// a yes always removes them.
    RemoveCounterSelf {
        /// Counter kind.
        kind: CounterKind,
        /// How many.
        n: u16,
    },
    /// Remove all counters of this kind from the exact source incarnation.
    RemoveAllCountersSelf {
        /// Counter kind.
        kind: CounterKind,
    },
    /// Put counters on matching permanents. `Filter::This` always names the
    /// ability's source here, even when another instruction targets an object.
    AddCounterFilter {
        /// Which objects.
        filter: &'static Filter,
        /// Counter kind.
        kind: CounterKind,
        /// How many per object.
        amount: Amount,
    },
    /// Double the number of counters of a kind on every permanent a filter
    /// matches (Bristly Bill's "double the number of +1/+1 counters on each
    /// creature you control").
    ///
    /// CR 701.10e: each gets as many of those counters as it already has,
    /// and that is *putting* counters, so a Doubling Season has its say
    /// (Bristly Bill's ruling) — the counters go through the same door as
    /// [`Self::AddCounterFilter`]'s.
    DoubleCountersFilter {
        /// Which permanents.
        filter: &'static Filter,
        /// Which counters.
        kind: CounterKind,
    },
    /// Return the specified objects to their owners' hands. The reference
    /// can also name a card in a graveyard, including the card that just died.
    ReturnToHand {
        /// What.
        target: TargetSpec,
    },
    /// Return all objects matching a filter to their owners' hands.
    ReturnAllToHand {
        /// What.
        filter: &'static Filter,
        /// Only objects controlled by opponents (Cyclonic Rift style).
        opponents_only: bool,
    },
    /// "Exile all [permanents]" (Farewell): every permanent `filter`
    /// matches as this resolves. Nothing is targeted (CR 115.1a names a
    /// target by the word), so hexproof and protection do not stop it.
    ExileAll {
        /// What.
        filter: &'static Filter,
        /// Whether each permanent is exiled with a link to this source, so a
        /// later ability can return those cards (Worldgorger Dragon). Ordinary
        /// exile sweeps leave this false and create no such relationship.
        linked: bool,
    },
    /// Starting with the controller, each player votes for a matching permanent
    /// the controller does not control. Exile every permanent with the most
    /// votes, including every permanent tied for the most. These are votes
    /// during resolution, not targets.
    ExileMostVotedNotControlledByYou {
        /// What each vote may name, in addition to the controller restriction.
        filter: &'static Filter,
    },
    /// Exile every attacking creature the chosen player controls. That player
    /// may then search for up to one basic land per creature actually exiled,
    /// put their finds onto the battlefield tapped, and shuffle.
    ExileAttackingForThenMaySearchBasicLands {
        /// The player whose attackers are exiled and who may search.
        player: PlayerRel,
    },
    /// "Choose a creature you control. It gains indestructible until end of
    /// turn." (Final Showdown): as this resolves its controller chooses one
    /// permanent they control that `filter` matches (CR 608.2d), and `then`
    /// happens to it — the chosen permanent is what `Filter::This` names
    /// inside `then`. A choice and not a target (CR 115.1a), so hexproof
    /// does not stop it; with nothing to choose, `then` does nothing
    /// (CR 609.3).
    ///
    /// `then` is run as a nested list with the choice as its object, and a
    /// nested list that stops for a question hands the rest of itself back
    /// to the outer one, which does not know the choice — so `then` holds
    /// only effects that ask nothing (`lints::chosen_then_fault`).
    ChooseYoursThen {
        /// What may be chosen, among the permanents its controller controls.
        filter: &'static Filter,
        /// What happens to the chosen one.
        then: &'static [Effect],
    },
    /// Destroy all objects matching a filter (wraths).
    DestroyAllThenForEachDestroyed {
        /// Permanents destroyed simultaneously.
        filter: &'static Filter,
        /// Whether regeneration is prohibited for this destruction.
        no_regen: bool,
        /// Run once per successful destruction after all destruction
        /// replacements settle. `EventPlayer` is that permanent's original
        /// controller; `EventObject` retains its battlefield identity.
        effects: &'static [Effect],
    },
    /// Destroy every permanent matching the filter.
    DestroyAll {
        /// What.
        filter: &'static Filter,
        /// "They can't be regenerated" (CR 701.19c) — see
        /// [`Effect::Destroy::no_regen`].
        no_regen: bool,
    },
    /// Destroy matching permanents whose mana value equals a computed amount.
    /// Evaluate it once, using source LKI when the source paid a sacrifice cost.
    DestroyAllWithManaValue {
        /// Which permanents may be destroyed.
        filter: &'static Filter,
        /// The common mana value.
        value: Amount,
    },
    /// "…and all other permanents with the same name as that permanent"
    /// (Maelstrom Pulse): destroy every permanent other than the object
    /// `target` names that shares its name.
    ///
    /// The name is the target's **current** one, read as this resolves, so
    /// it goes before the effect that destroys the target: a Clone copying
    /// a Llanowar Elves is named Llanowar Elves only while it is on the
    /// battlefield. A nameless permanent (a face-down one, CR 708.2a) shares
    /// a name with nothing (CR 201.2a), so it sweeps nothing. The sweep
    /// targets nothing but the one permanent, so hexproof or protection on
    /// the others does not stop it.
    DestroyOthersNamedLike {
        /// The permanent whose name is swept.
        target: TargetSpec,
    },
    /// Regenerate a permanent (CR 701.19a): the next time it would be
    /// destroyed this turn, instead remove all damage marked on it, its
    /// controller taps it, and if it is attacking or blocking it is
    /// removed from combat.
    ///
    /// A **count** on the object rather than a flag, because each
    /// resolution creates its own shield and a creature regenerated twice
    /// survives being destroyed twice.
    ///
    /// [`TargetSpec::ThisObject`] is the self case — "Regenerate this
    /// creature" names no target (CR 115.1), so Thrun and Lotleth Troll do
    /// not go through the targeting machinery while Yavimaya Hollow's
    /// "regenerate target creature" does. One variant rather than a
    /// `RegenerateSelf` beside it, because `spec_object` already answers
    /// both from the same field.
    Regenerate {
        /// Which permanent gets the shield.
        target: TargetSpec,
    },
    /// "Regenerate enchanted creature" (Regeneration): a regeneration shield
    /// (CR 701.19a) on every permanent `filter` matches as this resolves,
    /// targeting nothing — the Aura's own ability names its host through
    /// `Filter::AttachedToBySource`.
    RegenerateAll {
        /// What.
        filter: &'static Filter,
    },
    /// Exile all cards from a player's graveyard (Bojuka Bog).
    ExileGraveyard {
        /// Whose graveyard.
        player: PlayerRel,
    },
    /// Put a graveyard card on top of its owner's library (Volrath's).
    GraveyardToTop {
        /// What (`CardInGraveyard`).
        target: TargetSpec,
    },
    /// Put the legal cards of the second target group onto the first targeted
    /// player's library in the resolving controller's chosen order.
    TargetedGraveyardToTop,
    /// Return each specified graveyard card to its owner's hand (Archaeomancer).
    GraveyardToHand {
        /// What (`CardInGraveyard`).
        target: TargetSpec,
    },
    /// "Return to your hand all [filter] cards in your graveyard" (Garna,
    /// the Bloodflame). No target: every matching card in the controller's
    /// graveyard as the effect resolves.
    GraveyardAllToHand {
        /// Which cards.
        filter: &'static Filter,
    },
    /// Put a graveyard card onto the battlefield (reanimation).
    GraveyardToBattlefield {
        /// What: a `CardInGraveyard` the spell or ability targeted, or an
        /// `EventObject` for the card that just died (Journey to Eternity's
        /// "return it to the battlefield", which names no target).
        target: TargetSpec,
        /// Under whose control it arrives.
        ///
        /// Every reanimation spell in this pool prints "under your control"
        /// and takes the `false`; undying (CR 702.93a), persist
        /// (CR 702.79a) and Luminous Broodmoth print "under its **owner's**
        /// control". The two differ only while somebody else is controlling
        /// the creature that dies — which is exactly the moment a player
        /// would notice, because a stolen creature with undying comes home.
        owner_control: bool,
        /// "…with a +1/+1 counter on it" (undying) or "-1/-1" (persist).
        ///
        /// A rider on one sentence rather than a second effect, for the
        /// reason [`Effect::Destroy::no_regen`] is one: the card prints a
        /// single clause and splitting it would make two doors where the
        /// rules have one. It goes through `replacement::put_counters`, so
        /// a counter doubler has its say (CR 614.16).
        counters: Option<(CounterKind, u16)>,
    },
    /// Assimilate a creature card: return it under your control with a +1/+1
    /// counter, as a Borg artifact creature with no other creature types.
    Assimilate {
        /// Creature card in a graveyard.
        target: TargetSpec,
    },
    /// Create a token, then place counters on every token created this way.
    CreateTokenThenCounters {
        /// Definition of the token(s) to create.
        token: &'static TokenDef,
        /// Counters put on every token created this way.
        kind: CounterKind,
        /// Count read after creation, without targeting the new tokens.
        amount: Amount,
    },
    /// Create a token with a static ability scaling its power and toughness.
    CreateTokenPtPerCount {
        /// The token.
        token: &'static TokenDef,
        /// What to count.
        filter: &'static Filter,
        /// Power per match.
        p: i16,
        /// Toughness per match.
        t: i16,
    },
    /// Create a token under your control.
    CreateToken {
        /// What.
        token: &'static TokenDef,
    },
    /// Create N tokens under your control (Aang and Katara).
    CreateTokenN {
        /// What.
        token: &'static TokenDef,
        /// How many.
        amount: Amount,
    },
    /// Create tokens with entry state and a separate temporary haste effect.
    CreateTokenModified {
        /// Token's copiable characteristics.
        token: &'static TokenDef,
        /// Count before token-creation replacements.
        amount: Amount,
        /// Enter tapped, before entering triggers observe the new object.
        tapped: bool,
        /// Grant haste to exactly the created objects until end of turn.
        haste: bool,
    },
    /// "Create [amount] [token]s that are tapped and attacking" (Den of the
    /// Bugbear's Goblin, Dalkovan Encampment's Warriors): the tokens enter
    /// tapped and, during a combat of their controller's turn, attacking
    /// (CR 508.4): for each one its controller chooses which defending
    /// player or planeswalker it attacks (asked only with more than one
    /// option). Put onto the battlefield attacking, they never "attacked":
    /// no attack trigger hears them (CR 508.3a) and no declaration
    /// requirement or restriction applies to them (CR 508.4c). Outside
    /// combat, or under a player who is not attacking, they only enter
    /// tapped (CR 506.3b). `sacrifice_at_next_end_step`: "Sacrifice them at
    /// the beginning of the next end step", one delayed trigger per token,
    /// each naming exactly that token.
    CreateTokenAttacking {
        /// The token.
        token: &'static TokenDef,
        /// How many, before token-creation replacements.
        amount: Amount,
        /// Sacrifice each at the beginning of the next end step.
        sacrifice_at_next_end_step: bool,
    },
    /// "Whenever you attack this turn, [effects]" (Dalkovan Encampment): a
    /// delayed triggered ability (CR 603.7) of this ability's controller,
    /// with this ability's source, that triggers each time that player
    /// declares one or more attacking creatures for the rest of the turn
    /// (once per declaration, as `Trigger::OneOrMoreAttack` reads one), and
    /// lapses with the turn.
    WheneverYouAttackThisTurn {
        /// What the delayed trigger does.
        effects: &'static [Effect],
    },
    /// "Then exile this artifact and those creature cards" (Sword of the
    /// Ages): the source and every card a `CostPart::SacrificeX` of this
    /// ability sacrificed, each from the graveyard it went to and only while
    /// it is still that card there (CR 400.7); a token sacrificed is gone.
    ExileSourceAndSacrificed,
    /// "The next spell you cast this turn has improvise" (Archway of
    /// Innovation): the controller's next spell cast this turn is cast with
    /// improvise (CR 702.126a); it is spent by that cast whether or not an
    /// artifact was tapped, and lapses with the turn. Instances are
    /// redundant (CR 702.126c).
    NextSpellThisTurnHasImprovise,
    /// "The next time you would draw a card this turn, instead look at the
    /// top X cards of your library, put all but one of them on the bottom
    /// of your library in a random order, then draw a card" (Aladdin's
    /// Lamp). A replacement effect of the controller's next draw this turn
    /// (CR 614.1a, 614.11); `count` is read as the effect resolves and
    /// kept as `Modifier::NextDrawFromTop`. The draw it ends with is a new
    /// draw other replacements may modify (the card's ruling).
    NextDrawLooksAtTop {
        /// How many cards are looked at (X).
        count: crate::Amount,
    },
    /// Create a token under the first target's controller (Crib Swap).
    CreateTokenForTargetController {
        /// What.
        token: &'static TokenDef,
    },
    /// Amass N (CR 701.47): put N +1/+1 counters on an Army you control, or
    /// create `token` first if you control none.
    ///
    /// `subtype` is the type the mechanic names — "amass Orcs 1" makes the
    /// Army an Orc Army in addition to its other types (CR 701.47a), whether
    /// it was just created or was already on the battlefield. The token comes
    /// from the card rather than the engine because the rules kernel does not
    /// know the token registry, and because a token without a registry entry
    /// has no art key.
    Amass {
        /// The Army token to create when you control no Army.
        token: &'static TokenDef,
        /// The creature type the Army also becomes.
        subtype: SubtypeId,
        /// How many counters.
        amount: Amount,
    },
    /// Put the source on top of its owner's library (Sensei's Divining Top).
    PutSourceOnTopOfLibrary,
    /// Create a token that's a copy of a target permanent (Rite of
    /// Replication, Progenitor Mimic).
    CreateTokenCopyOf {
        /// What to copy (first target when set, else the source).
        target: Option<TargetSpec>,
        /// Extra copies when the spell was kicked (Rite of Replication: 4
        /// bonus tokens for a total of 5).
        kicked_bonus: u8,
    },
    /// Populate (CR 701.36): choose a creature token you control as this
    /// resolves and create a token that's a copy of it; none, no token
    /// (701.36b). A choice and not a target, so shroud does not stop it
    /// (Nesting Dovehawk).
    Populate,
    /// "Create a token that's a copy of target …, except …" with the
    /// exceptions as copy modifications (CR 707.9), and, when
    /// `sacrifice_at_next_end_step`, "Sacrifice it at the beginning of the
    /// next end step" as a delayed trigger that follows the token and no
    /// other object (Kiki-Jiki, Mirror Breaker; Reflection of Kiki-Jiki).
    /// Reads the first target.
    CreateTokenCopyOfTarget {
        /// The "except" clauses, applied to the copiable values before the
        /// token is made.
        mods: &'static [crate::ability::CopyMod],
        /// "Sacrifice it at the beginning of the next end step."
        sacrifice_at_next_end_step: bool,
    },
    /// "Create a token that's a copy of it, except …" where "it" is the
    /// source card itself (eternalize and embalm, CR 702.129a, 702.128a):
    /// the card was exiled to pay the cost, and the copy takes its copiable
    /// values there (CR 707.2) with `mods` applied (CR 707.9).
    CreateTokenCopyOfSource {
        /// The "except" clauses.
        mods: &'static [crate::ability::CopyMod],
    },
    /// Create a token that's a copy of the creature the source is attached
    /// to (Helm of the Host).
    CreateTokenCopyOfEquipped {
        /// Extra copies when the spell was kicked.
        kicked_bonus: u8,
        /// Copy modifications ("isn't legendary", "gains haste").
        mods: &'static [crate::ability::CopyMod],
    },
    /// Create a token that's a copy of the first creature token you
    /// control (populate; no-op if none).
    CreateTokenCopyOfFirstToken,
    /// The controller chooses a card to put under its owner's library.
    /// `PlayerRel::You` keeps the choice private. With `PlayerRel::Chosen`
    /// the targeted player reveals the card first (CR 701.20a), even
    /// when the controller targeted themselves.
    ///
    /// The choice is optional ("you may choose"), and `then` is what the
    /// card says happens "if you do": run after the card is bottomed, and
    /// skipped when nothing was chosen or nothing could be (Vendilion
    /// Clique's "then draws a card").
    BottomCardFromHand {
        /// Whose hand.
        player: PlayerRel,
        /// Which cards may be chosen.
        filter: &'static Filter,
        /// "If you do, …": only once a card has gone to the bottom.
        then: &'static [Effect],
    },
    /// Copy the spell with the stated modifications. Its controller may
    /// choose new targets for the copy (CR 707.10).
    CopyTargetSpell {
        /// Copy modifications.
        mods: &'static [crate::ability::CopyMod],
    },
    /// "Copy target activated or triggered ability you control. You may
    /// choose new targets for the copy." (Vantress Visions.) The first
    /// target is an ability on the stack (`TargetSpec::AbilityOnStack`).
    ///
    /// The copy is put on the stack under your control with every decision
    /// made for the original: its mode, targets, X and what paid its costs
    /// (CR 707.10), and the same source (CR 707.10b). It is neither
    /// activated nor triggered (CR 707.10), so nothing that watches for
    /// either sees it. Its controller may then leave any number of its
    /// targets unchanged and change the rest to legal ones (CR 707.10c),
    /// one target at a time as `ChooseNewTargets` asks.
    CopyTargetAbility,
    /// Copy the exact event spell or activated ability, even after it left
    /// the stack; its controller may choose new targets (CR 707.10c).
    CopyEventSpellOrAbility,
    /// Each target permanent copies the event spell's copiable values until
    /// end of turn, retaining the spell incarnation if it left the stack.
    TargetsCopyEventSpellUntilEndOfTurn,
    /// Copies of the spell a cast trigger refers to (storm or replicate).
    /// The trigger captures the count at casting; the interpreter retains
    /// one instruction as each copy's target choice suspends and resumes.
    /// The trigger source retains the original spell incarnation,
    /// even if it leaves the stack before this trigger resolves (CR 608.2h).
    /// Each copy preserves announced choices, with optional new targets
    /// (CR 707.10c). This engine-generated instruction is not a card effect.
    CopyThisSpell {
        /// Number of copies, frozen by the cast trigger in its event amount.
        amount: Amount,
    },
    /// The exact source permanent becomes a copy of the first target.
    BecomeCopyOfTarget {
        /// Whether the source regains its own characteristics at cleanup.
        until_eot: bool,
        /// Exceptions that join the resulting copiable values.
        mods: &'static [crate::ability::CopyMod],
    },
    /// Replace one eligible rules word with another on the first target.
    ChangeTextWord {
        /// The word family; both distinct words are chosen on resolution.
        kind: crate::TextWordKind,
    },
    /// Attach the source (equipment/aura) to a target permanent.
    AttachSelf {
        /// To what.
        target: TargetSpec,
    },
    /// Look at the top N cards of your library and put them back in any
    /// order.
    ReorderTopLibrary {
        /// How many.
        count: u8,
    },
    /// Look at the top N cards of a player's library and put them back in
    /// any order (Natural Selection: "target player's library"). The
    /// ability's controller looks and orders; the first player `who`
    /// names is the library.
    ReorderTopLibraryOf {
        /// Whose library.
        who: PlayerRel,
        /// How many.
        count: u8,
    },
    /// Shockland entry: you may pay N life; if you don't, the source
    /// enters tapped (yes/no choice).
    PayLifeOrEnterTapped {
        /// Life to pay.
        amount: u16,
    },
    /// Offer a generic mana payment and run `effect` for each refusal.
    /// `EachOpponent`, `EachPlayer` and `EachOtherPlayer` ask in turn
    /// order from the active player. Each payer remains `EventPlayer`
    /// throughout their fallback, even when it asks another question.
    /// Other relations, including `Opponent`, ask only the first matching seat.
    PlayerMayPayOr {
        /// Who decides.
        player: PlayerRel,
        /// Generic mana to pay, evaluated when the ability resolves.
        mana: Amount,
        /// What happens when they don't pay.
        effect: &'static Effect,
    },
    /// A player may pay life; declining or being unable to pay runs `effect`.
    /// The amount is evaluated on resolution, including a ward source's power.
    PlayerMayPayLifeOr {
        /// Who pays.
        player: PlayerRel,
        /// Life cost, evaluated when resolving.
        life: Amount,
        /// Unpaid consequence.
        effect: &'static Effect,
    },
    /// Optional nonmana payment; run the effect only when it was paid.
    /// Naming an object pays the cost; choosing none declines it.
    PlayerMayPayCostThen {
        /// Player who may pay.
        player: PlayerRel,
        /// One optional nonmana cost, chosen at resolution.
        cost: &'static CostPart,
        /// Effect performed only after successful payment.
        effect: &'static Effect,
    },
    /// Optional simultaneous sacrifice of exactly the printed number;
    /// declining or being unable to pay runs the fallback.
    PlayerMaySacrificeNOr {
        /// Who pays.
        player: PlayerRel,
        /// Eligible permanents controlled by that player.
        filter: &'static Filter,
        /// Exact number sacrificed together.
        count: u8,
        /// Consequence when the full payment is not made.
        effect: &'static Effect,
    },
    /// Optional simultaneous sacrifice of exactly the printed number;
    /// runs `effect` only when the full payment is made (Leviathan).
    PlayerMaySacrificeNThen {
        /// Who pays.
        player: PlayerRel,
        /// Eligible permanents controlled by that player.
        filter: &'static Filter,
        /// Exact number sacrificed together.
        count: u8,
        /// Consequence when the full payment is made.
        effect: &'static Effect,
    },
    /// Sacrifice one matching permanent you control, then run an effect if
    /// its characteristics immediately before the sacrifice match `check`.
    SacrificeAndIf {
        /// Eligible permanents.
        filter: &'static Filter,
        /// Characteristics tested before the sacrificed permanent leaves.
        check: &'static Filter,
        /// Consequence when a matching permanent was actually sacrificed.
        effect: &'static Effect,
    },
    /// Optional nonmana payment with a fallback if declined.
    PlayerMayPayCostOr {
        /// Who decides.
        player: PlayerRel,
        /// What they may pay. One part, named by the object that pays it.
        cost: &'static CostPart,
        /// What happens when they don't pay.
        effect: &'static Effect,
    },
    /// "That player may choose any number of tapped blue creatures they
    /// control and pay {4} for each creature chosen this way. If the player
    /// does, untap those creatures." (Magnetic Mountain): the player `who`
    /// names chooses any number of their tapped permanents the filter
    /// matches, then is asked to pay `each` once per chosen permanent, all
    /// at once; paid, they untap; declined or unpaid, nothing happens.
    UntapChosenPayingEach {
        /// Who chooses and pays.
        who: PlayerRel,
        /// What may be chosen (tapped, controlled by that player).
        filter: &'static Filter,
        /// The price per chosen permanent.
        each: ManaCost,
    },
    /// "Sacrifice this enchantment unless you pay {G} for each wind counter
    /// on it. If you pay, …" (Cyclone): [`Effect::PlayerMayPayThenElse`]
    /// with a coloured price repeated `times` (evaluated as this resolves),
    /// the whole of it paid at once. A price of nothing (`times` 0) is paid.
    PlayerMayPayManaAndLifeEachThenElse {
        /// Player offered the complete price.
        player: PlayerRel,
        /// Mana paid for each repetition.
        mana: ManaCost,
        /// Life paid for each repetition.
        life: u32,
        /// Number of repetitions, determined at resolution.
        times: Amount,
        /// Consequence after complete payment.
        paid: &'static [Effect],
        /// Consequence after refusal or inability to pay.
        unpaid: &'static [Effect],
    },
    /// Offer a mana price in APNAP order; the first payment prevents the effects.
    AnyPlayerMayPayManaOr {
        /// Full price offered independently to each player.
        cost: ManaCost,
        /// Consequence if nobody pays.
        effects: &'static [Effect],
    },
    /// A repeated mana-only price, paid as one payment.
    PlayerMayPayManaEachThenElse {
        /// Player offered the payment.
        player: PlayerRel,
        /// The price of one.
        each: ManaCost,
        /// How many of it.
        times: Amount,
        /// Effects after successful payment.
        paid: &'static [Effect],
        /// Effects if payment is declined or cannot be completed.
        unpaid: &'static [Effect],
    },
    /// Offer a generic mana payment and execute exactly one outcome.
    /// The paid branch requires successful payment; refusal or failure runs unpaid.
    PlayerMayPayThenElse {
        /// Player offered the payment.
        player: PlayerRel,
        /// Generic mana amount to pay.
        mana: Amount,
        /// Effects after successful payment.
        paid: &'static [Effect],
        /// Effects if payment is declined or cannot be completed.
        unpaid: &'static [Effect],
    },
    /// "You may pay {1}. If you do, you gain 1 life." (Crystal Rod and its
    /// four siblings, Soul Net, Mana Vault's upkeep untap.)
    ///
    /// The mirror of [`Effect::PlayerMayPayOr`], and a variant of its own
    /// rather than a flag on it, because the two run their effect on
    /// opposite answers and a flag read the wrong way round is a card that
    /// hands out its reward for nothing. The question and the payment are
    /// the same ones: a yes-or-no put as the ability resolves (CR 608.2d),
    /// paid in mana that the player may make right then (CR 605.3a).
    PlayerMayPayThen {
        /// Who decides and pays.
        player: PlayerRel,
        /// Generic mana to pay, evaluated when the ability resolves.
        mana: Amount,
        /// What happens when they pay.
        effects: &'static [Effect],
    },
    /// "Sacrifice this unless you pay {U}" (Phantasmal Forces), "this deals
    /// 8 damage to you unless you pay {G}{G}{G}{G}" (Force of Nature): the
    /// tax of [`Effect::PlayerMayPayOr`] with a price that has colour in it.
    ///
    /// A variant of its own and not a second field on that one, because
    /// the two prices are known at different times. That one's is an
    /// [`Amount`] of generic mana, evaluated as the ability resolves (Esper
    /// Sentinel's is its own power); this one's is printed, colour and all,
    /// and a `ManaCost` holds it exactly. "Unless" is the same question
    /// the other way round (CR 118.12a), asked and paid as the tax is.
    PlayerMayPayManaOr {
        /// Who decides.
        player: PlayerRel,
        /// The printed price.
        cost: ManaCost,
        /// What happens when they don't pay.
        effect: &'static Effect,
    },
    /// "You may pay {W}{W}. If you do, you gain 1 life" (Farmstead): the
    /// price of [`Effect::PlayerMayPayThen`] with colour in it, for the
    /// reason [`Effect::PlayerMayPayManaOr`] is not a field on the tax.
    PlayerMayPayManaThen {
        /// Who decides and pays.
        player: PlayerRel,
        /// The printed price.
        cost: ManaCost,
        /// What happens when they pay.
        effects: &'static [Effect],
    },
    /// Create a continuous effect (Giant Growth style): applies `modifier`
    /// on `layer` to `filter` for `duration`. `filter = This` binds to the
    /// first target.
    CreateContinuousEffect {
        /// The layer it applies in.
        layer: crate::static_ability::Layer,
        /// Which objects are affected (`This` = first target).
        filter: &'static Filter,
        /// What changes.
        modifier: crate::static_ability::Modifier,
        /// How long it lasts.
        duration: crate::static_ability::Duration,
    },
    /// Give control of the source to the named player. If several players
    /// qualify, its controller chooses one on resolution (Loxodon Peacekeeper).
    ChangeController {
        /// Who gains control.
        new_controller: PlayerRel,
    },
    /// Each player gains control of all creatures they own (Homeward
    /// Path).
    AllCreaturesToOwner,
    /// Choose left or right. Each player receives the nonland permanents
    /// of that neighbour, except the source (Aminatou −6).
    ControlRotation,
    /// Phase all matching permanents out in one simultaneous operation.
    PhaseOutFilter(&'static Filter),
    /// Phase out all specified permanents (Clever Concealment).
    PhaseOut {
        /// All legal targets in this group when targeted, the source when absent.
        target: Option<TargetSpec>,
    },
    /// Phase a target permanent out until the source leaves the battlefield,
    /// optionally tapping it as it phases in this way (Oubliette, CR 610.4).
    PhaseOutUntilSourceLeaves {
        /// Whether to tap the permanent as it phases in when the source leaves.
        tap_on_phase_in: bool,
    },
    /// Exile a target with a link to the source, so that a later ability of
    /// the source can find it among the cards "exiled with" it (CR 607.2a),
    /// for as long as `until` says.
    ///
    /// `None` is an exile with no end of its own. The card stays until an
    /// effect of the source brings it back (Safe Haven and Endless Sands,
    /// [`Effect::ReturnLinkedToBattlefield`]) or for good (Skyclave
    /// Apparition). `Some` is an "until" sentence (CR 610.3): the return is
    /// the second half of the same effect and not a triggered ability, so
    /// it happens the moment the event does, uses no stack, and puts the
    /// card back under its owner's control (CR 610.3c). If the event has
    /// already happened when the exile would, the card does not move
    /// (CR 610.3a, 610.3b).
    ///
    /// Spelled [`Effect::exile_linked`] and [`Effect::exile_until`].
    ExileLinked {
        /// What.
        target: TargetSpec,
        /// The event that ends the exile, when the sentence names one.
        until: Option<ExileUntil>,
    },
    /// Exile every target, each **exiled with** the source (CR 406.6):
    /// "Exile up to two target cards from a single graveyard" (Unlicensed
    /// Hearse), whose power and toughness count them
    /// (`PtCount::ExiledWithThis`). Nothing brings them back, which is what
    /// keeps it apart from [`Effect::ExileLinked`]'s "until …" exile and its
    /// rider, which a leaving host and a new monarch both read.
    ExileTargetsWithSource,
    /// Choose a matching card from your hand and exile it with a link to
    /// this source (CR 406.6, 607.2a).
    ExileChosenFromHandWithSource(&'static Filter),
    /// Return everything exiled with a link to the source to the
    /// battlefield under its owner's control.
    ReturnLinkedToBattlefield,
    /// "Put/Return a [filter] card exiled with this permanent onto the
    /// battlefield under your control" (Tomb of the Dusk Rose, Northampton
    /// Farm), optionally returning each other card exiled with this
    /// permanent to its owner's hand (`other_to_hand`: Northampton Farm).
    ReturnChosenLinkedToBattlefield {
        /// Quality of the exiled card returned to the battlefield.
        filter: &'static Filter,
        /// Whether every other card exiled with this source is returned to
        /// its owner's hand afterwards.
        other_to_hand: bool,
    },
    /// Each owner of cards still in exile with the linked ability creates
    /// one X/X token. X is the sum of those cards' mana values across all
    /// owners (Skyclave Apparition, CR 607.2a and 607.3).
    CreateTokenFromLinked {
        /// The token to create, with power and toughness overridden by X.
        token: &'static TokenDef,
    },
    /// Hideaway N (CR 702.75a): privately inspect, exile one face down, random bottom rest.
    Hideaway(u8),
    /// Exile the top library card face down, linked to this rules acquisition.
    ExileTopFaceDownLinked,
    /// Play each card exiled by the linked ability now, without its mana cost (CR 607.3).
    MayPlayLinkedExile,
    /// Copy a card exiled with this source and cast the copy without paying
    /// its mana cost; the original stays in exile (CR 607.2a, 707.12).
    MayCopyCastLinkedExile,
    /// Return linked exiled cards to their owners' named zone.
    ReturnLinkedExile {
        /// Hand or graveyard; the owner of each card receives it.
        to: crate::ZoneRef,
    },
    /// Sacrifice this exact permanent during resolution; continue only on success.
    SacrificeSelfThen {
        /// Instructions that follow the actual sacrifice.
        then: &'static [Effect],
    },
    /// Sacrifice the source permanent (evoke).
    SacrificeSelf,
    /// "Sacrifice that creature": the ability's controller sacrifices the
    /// object the spec names, and only a permanent they control
    /// (CR 701.21a) that is still on the battlefield and phased in. Dragon
    /// Whelp's delayed "sacrifice this creature" names the Whelp as
    /// [`TargetSpec::EventObject`], so a Whelp that left and came back is
    /// a new object and is not sacrificed (CR 603.7c, 400.7), which
    /// [`Effect::SacrificeSelf`] would not know.
    SacrificeObject {
        /// Which permanent.
        target: TargetSpec,
    },
    /// Create the delayed triggered ability this card prints as a sentence of
    /// its own, for your next upkeep (CR 603.7): Pact of Negation's "at the
    /// beginning of your next upkeep, pay …".
    ///
    /// [`Self::AtNextUpkeep`] with the ability on the card's list and not
    /// inside this effect, so that on the stack it is that ability of that
    /// card and every reader finds its sentence and its effects where it
    /// finds any printed ability's. Listed, it does not trigger on its own:
    /// the card is an instant, and a printed trigger functions on the
    /// battlefield.
    AtNextUpkeepPrinted {
        /// Where the ability stands in the card's list.
        ability: u32,
    },
    /// The controller gets an emblem with the given abilities
    /// (planeswalker ultimates).
    CreateEmblem {
        /// The emblem's abilities.
        abilities: &'static [crate::ability::AbilityDef],
    },
    /// A player becomes the monarch (CR 726): `You` for Palace Jailer, and
    /// `ControllerOfTarget` for the monarch's own "its controller becomes
    /// the monarch", which the engine resolves with the creature that dealt
    /// the damage as its first object.
    BecomeMonarch(PlayerRel),
    /// Resolves the inherent speed trigger, increasing speed below 4 by one.
    IncreaseSpeed,
    /// A relative player may search their library for a basic land onto
    /// the battlefield tapped, then shuffle (Path to Exile).
    OptionalBasicLandSearchFor {
        /// Who may search.
        player: PlayerRel,
    },
    /// A search [`Effect::SearchLibrary`] cannot say: somebody else's
    /// library, somebody else doing the searching, or a mana-value bound
    /// that only the resolution knows.
    ///
    /// A sibling rather than three more fields on `SearchLibrary`, which
    /// thirty-odd card files and a reader write as a literal. Every search
    /// that fits `SearchLibrary` keeps writing it.
    ///
    /// - Boseiju, Who Endures and Assassin's Trophy: "**that player** may
    ///   search **their** library for …, put it onto the battlefield" —
    ///   `library: ControllerOfTarget`, `owner_searches: true`, inside a
    ///   [`Self::MayDoFor`] of the same player.
    /// - Bribery: "search **target opponent's** library for a creature card
    ///   and put that card onto the battlefield **under your control**. Then
    ///   that player shuffles." — `library: Chosen`, `owner_searches: false`.
    /// - Eldritch Evolution, Neoform, Birthing Pod: "a creature card with
    ///   mana value X or less, where X is 2 plus the sacrificed creature's
    ///   mana value" — `mana_value`, read as the search begins.
    ///
    /// Whoever searches, the library searched is the one shuffled
    /// afterwards, and a find that goes to a hand goes to the searcher's.
    SearchLibraryOf {
        /// Whose library is searched.
        library: PlayerRel,
        /// Whether that library's owner searches it and gets what they find
        /// (true), or you search it and what you find is yours to control
        /// (false). With `library: You` the two are the same.
        owner_searches: bool,
        /// What to find.
        filter: &'static Filter,
        /// A mana-value bound read at resolution, on top of `filter`.
        mana_value: Option<ManaValueBound>,
        /// Where each found card goes, positionally, as for `SearchLibrary`.
        finds: &'static [Find],
        /// Whether fewer than `finds.len()` may be found ("up to"); "may" is
        /// a question before the search, as for `SearchLibrary`.
        optional: bool,
    },
    /// "Search your library for up to `count` `filter` cards", where the
    /// count is a number only the resolution knows (Nylea's Intervention:
    /// "up to X land cards, reveal them, put them into your hand, then
    /// shuffle"). Every card found goes where `find` says.
    ///
    /// A sibling for the reason [`Self::SearchLibraryOf`] is one:
    /// `SearchLibrary`'s `finds` is a count written into the card, one
    /// [`Find`] per card, and no slice can be X long. Always "up to": a
    /// search for a number of cards the searcher did not choose is not a
    /// sentence any printing uses. A reveal follows the rule every search
    /// follows (narrower than "a card", ending in a hidden zone).
    SearchLibraryUpTo {
        /// What to find.
        filter: &'static Filter,
        /// How many at most, read as the search begins.
        count: Amount,
        /// Where each card found goes (a reference, so the engine can hand
        /// it to the search as the one-element list every search reads).
        find: &'static Find,
    },
    /// "Search your library for up to `up_to` `filter` cards with different
    /// names and reveal them. An opponent chooses `chosen` of those cards.
    /// Put the chosen cards into your graveyard and the rest into your hand.
    /// Then shuffle." (Realms Uncharted: land cards, up to four, two chosen.)
    ///
    /// Different names are a property of the answer, and the search offers
    /// one card per name so that every answer has it: two copies of a card
    /// in a library are the same card to every rule this sentence reads.
    /// With several opponents the controller names the one who chooses, as
    /// CR 700.2e has them do for a mode another player chooses. Finding
    /// `chosen` or fewer leaves nothing to choose: every card found is
    /// chosen.
    SearchOpponentSplits {
        /// What to find.
        filter: &'static Filter,
        /// How many at most.
        up_to: u8,
        /// How many of those the opponent sends to the graveyard.
        chosen: u8,
    },
    /// Apply a modifier to matching objects, optionally restricted to the
    /// named controllers. Changes to characteristics or control fix the set
    /// on resolution. Rules such as attack requirements keep matching new
    /// objects as well (CR 611.2c).
    ModifyFilter {
        /// Which objects are affected.
        filter: &'static Filter,
        /// Whose permanents, when the sentence names a player.
        controlled_by: Option<PlayerRel>,
        /// Characteristic or rule change applied to each member.
        modifier: super::Modifier,
        /// How long the change lasts.
        duration: super::Duration,
    },
    /// All objects matching a filter get computed P/T modifiers, and
    /// optionally keywords, until a duration ends (Toxic Deluge: `-X/-X`
    /// on all creatures; Overrun: `+3/+3` and trample on your team).
    ///
    /// `Filter::This` here means the *source*, as it does in every other
    /// filter position — see [`Effect::PumpTarget`] for the targeted case.
    PumpFilter {
        /// Which objects are pumped.
        filter: &'static Filter,
        /// Whose permanents, when the printed sentence names a player
        /// rather than the board — "creatures **target player** controls
        /// get -2/-2".
        ///
        /// `None` is every object the filter matches, which is what "all
        /// creatures" means. It is a field here rather than a [`Filter`]
        /// variant because a filter is evaluated against an object and the
        /// two things it is told, `you` and `this`, are the ability's
        /// controller and its source: the seat a spell *chose* is neither,
        /// and is not a characteristic of anything. The same argument
        /// [`TargetSpec::AnyTarget`] already makes about players.
        controlled_by: Option<PlayerRel>,
        /// Power modifier (may be negative/X-driven).
        power: Amount,
        /// Toughness modifier (may be negative/X-driven).
        toughness: Amount,
        /// Keywords granted for the same duration ([`KeywordSet::EMPTY`]
        /// for a plain pump).
        keywords: KeywordSet,
        /// How long.
        duration: crate::static_ability::Duration,
    },
    /// Each object matching a filter gets +N/+N, where N is the number of
    /// `keywords` it has, plus one for protection when `count_protection` is
    /// set. The objects are bound now; the count is read once, as the effect
    /// resolves (Akroma, Vision of Ixidor). Multiple protection abilities
    /// count as the single listed ability "protection", not once per variant.
    PumpFilterPerKeyword {
        /// Which objects are pumped.
        filter: &'static Filter,
        /// The keyword abilities to count on each object.
        keywords: KeywordSet,
        /// Whether any protection ability contributes one to the count.
        count_protection: bool,
        /// How long the pump lasts.
        duration: crate::static_ability::Duration,
    },
    /// The spell's or ability's targets get P/T modifiers, and optionally
    /// keywords, until a duration ends (Giant Growth, Titanic Growth,
    /// Brute Force; with keywords, Might of Old Krosa or Rush of Blood).
    ///
    /// Distinct from [`Effect::PumpFilter`] because "the target" is not a
    /// characteristic and no `Filter` can name it. It applies to *every*
    /// target in the current group, leaving a separate second or third
    /// group alone. A spell with one `TargetReq` for two creatures pumps both,
    /// and it takes [`Amount`]s, so `+X/+X` is expressible where
    /// [`Effect::CreateContinuousEffect`]'s fixed [`crate::Modifier`] is
    /// not.
    PumpTarget {
        /// Power modifier (may be negative/X-driven).
        power: Amount,
        /// Toughness modifier (may be negative/X-driven).
        toughness: Amount,
        /// Keywords granted for the same duration ([`KeywordSet::EMPTY`]
        /// for a plain pump).
        keywords: KeywordSet,
        /// How long.
        duration: crate::static_ability::Duration,
    },
    /// Apply a pump to one explicit target instance, preserving its binding
    /// when another instance becomes illegal (Agony Warp's two clauses).
    PumpTargetSlot {
        /// Source, first target instance, or second target instance.
        slot: TargetSlot,
        /// Power modifier.
        power: Amount,
        /// Toughness modifier.
        toughness: Amount,
        /// Keywords granted alongside the pump.
        keywords: KeywordSet,
        /// How long the changes last.
        duration: crate::static_ability::Duration,
    },
    /// The first target gains protection from a colour the controller
    /// chooses on resolution. An untargeted ability grants it to its source.
    ProtectionFromChosenColor {
        /// How long.
        duration: crate::static_ability::Duration,
    },
    /// "Tap all creatures your opponents control" (Cryptic Command): every
    /// permanent `filter` matches as this resolves becomes tapped (CR
    /// 701.26a). Nothing is targeted (CR 115.1a names a target by the
    /// word), so hexproof and protection do not stop it, and a permanent
    /// already tapped stays as it is.
    TapAll {
        /// What.
        filter: &'static Filter,
    },
    /// "Tap all lands target player controls" (Mana Short): [`Self::TapAll`]
    /// over the permanents a player in `who` controls as this resolves. The
    /// player may be the target; the permanents are not (CR 115.1a), so
    /// hexproof and protection on them do not stop it.
    TapAllOf {
        /// Whose permanents.
        who: PlayerRel,
        /// Which of them.
        filter: &'static Filter,
    },
    /// "That player loses all unspent mana" (Mana Short): each player in
    /// `who` loses what is in their mana pool (CR 106.4, and CR 106.13 for
    /// the same words on Drain Power), all of it — mana an effect lets stay
    /// as steps end included, because it is this effect that empties the
    /// pool, not the end of a step (CR 500.5).
    LoseUnspentMana {
        /// Whose pool.
        who: PlayerRel,
    },
    /// "Untap enchanted creature" (Instill Energy): every permanent `filter`
    /// matches as this resolves becomes untapped, [`Self::TapAll`]'s mirror,
    /// targeting nothing.
    UntapAll {
        /// What.
        filter: &'static Filter,
    },
    /// "Exile the top card of that player's library. Until end of turn, you
    /// may cast that card." (Ragavan, Nimble Pilferer): the top card of each
    /// library `who` names goes to its owner's exile face up, and the
    /// controller may cast it this turn, paying its costs (a
    /// `PlayPermission` in the engine, cast only: a land exiled this way is
    /// not played). Nothing is targeted, and an empty library exiles
    /// nothing.
    ExileTopMayCast {
        /// Whose library: the owner's relation to you.
        who: PlayerRel,
        /// Grant permission only if the card is a nonland after exiling it.
        nonland_only: bool,
    },
    /// Optionally discard any subset of the hand, then draw that many cards.
    DiscardAnyThenDraw,
    /// Discover with a computed bound captured once when this effect begins.
    DiscoverAmount {
        /// Full represented mana-value bound; never truncated.
        mana_value: Amount,
    },
    /// Return a creature and link its exact incarnation to this source's rules.
    /// The separate printed `LinkedCreatureLeaves` observer watches this link.
    GraveyardToBattlefieldLinked {
        /// Creature card to return under the resolving controller's control.
        target: TargetSpec,
    },
    /// "Return a [filter] card from [whose] graveyard to the battlefield under
    /// its owner's control" (Reincarnation's delayed trigger): the
    /// controller chooses the card as this resolves, from the graveyard of the
    /// player `whose` names. Nothing is targeted (CR 115.1); with a match
    /// there, one must be chosen.
    ReturnFromGraveyardOf {
        /// Whose graveyard.
        whose: PlayerRel,
        /// What may be returned.
        filter: &'static Filter,
    },
    /// "When this creature dies this turn, …" (Golden Guardian): a delayed
    /// triggered ability (CR 603.7) watching this ability's source as the
    /// object it is now, as [`Effect::WhenTargetDiesThisTurn`] watches a
    /// target. Its event object is the card that died, so
    /// [`Effect::ReturnSourceFromGraveyard`] in `effects` returns it.
    WhenSourceDiesThisTurn {
        /// What the delayed trigger does.
        effects: &'static [Effect],
    },
    /// "Choose a [filter] at random. Destroy that [permanent]" (Metzali,
    /// Tower of Triumph: "a creature at random that attacked this turn"):
    /// one permanent the filter matches, picked by the game's seeded
    /// generator, is destroyed. Nothing is targeted; with none, nothing
    /// happens.
    DestroyRandom {
        /// What may be picked.
        filter: &'static Filter,
    },
    /// "Reveal that many cards from the top of your library. You may put a
    /// creature card and/or a land card from among them onto the battlefield.
    /// Put the rest on the bottom in a random order" (Ojer Kaslem, Deepest
    /// Growth): the controller reveals `count` cards, may choose up to one
    /// card for each filter in `picks` (each card for one filter only), puts
    /// those onto the battlefield at once, and the rest on the bottom at
    /// random.
    RevealTopPutOntoBattlefield {
        /// How many cards are revealed.
        count: Amount,
        /// One optional pick per filter, in this order.
        picks: &'static [&'static Filter],
    },
    /// "Whenever [the target] is dealt damage by [a source the filter
    /// matches] this turn, …" (Glyph of Life: "Choose target Wall creature.
    /// Whenever that creature is dealt damage by an attacking creature this
    /// turn, you gain that much life"): a delayed triggered ability
    /// (CR 603.7) of this ability's controller that triggers each time the
    /// first target, as the object it is now, is dealt damage this turn by a
    /// source the filter matches as it deals it. "That much" is
    /// [`Amount::EventAmount`].
    WheneverTargetDealtDamageThisTurn {
        /// Which sources count.
        by: &'static Filter,
        /// What the delayed trigger does.
        effects: &'static [Effect],
    },
    /// "Choose a player who cast one or more [spell] spells this turn. [This]
    /// deals damage to that player equal to half the damage dealt by one of
    /// those spells this turn, rounded down" (Backdraft): the controller
    /// chooses the player (asked only with more than one), then one of that
    /// player's spells the filter matched as cast this turn (asked only with
    /// more than one), and the source deals half the damage that spell dealt
    /// this turn, rounded down.
    DealHalfOfSpellDamage {
        /// Which spells.
        spell: &'static Filter,
    },
    /// "Attach target Aura attached to a creature or land to another
    /// permanent of that type" (Enchantment Alteration): the controller
    /// chooses, as this resolves, another permanent that shares a type in
    /// `types` with the permanent the first target is attached to and that
    /// the Aura could enchant, and attaches the Aura to it (CR 701.3). Only
    /// the Aura is targeted; with no such permanent nothing moves.
    MoveTargetAuraToAnother {
        /// The types "of that type" may be.
        types: baylee_core::types::TypeSet,
    },
    /// "Exchange life totals with target opponent" (Mirror Universe,
    /// CR 701.12c): you and the player `with` names each gain or lose the
    /// life needed to equal the other's previous total. With nobody named,
    /// or when either change can't happen (a player who can't lose life, a
    /// life total that can't change), nothing happens: the whole exchange or
    /// none of it (CR 701.12a).
    ExchangeLifeTotals {
        /// The other player.
        with: PlayerRel,
    },
    /// Give the matching permanents to `to` indefinitely. `Filter::This`
    /// names the source even when the recipient is targeted.
    GainControlAll {
        /// What changes hands.
        filter: &'static Filter,
        /// Who gains control.
        to: PlayerRel,
    },
    /// "For each creature that died this way, put a creature card from the
    /// graveyard of the player who controlled that creature the last time it
    /// became blocked by that Wall onto the battlefield under its owner's
    /// control" (Glyph of Reincarnation): for each creature this resolution
    /// put into a graveyard from the battlefield, the player who controlled it
    /// as it last became blocked by the reference object (the first target)
    /// gives one card the filter matches from their graveyard; the
    /// controller chooses those cards after every death, and they all enter
    /// at once, each under its owner's control.
    ReturnPerBlockedDeath {
        /// What may be returned.
        filter: &'static Filter,
    },
    /// "Destroy all Auras attached to them" (Gauntlets of Chaos): every Aura
    /// attached to any of this resolution's targets, of either instance.
    DestroyAurasOnTargets,
    /// "Choose a player with the most life or tied for most life" (The Black
    /// Gate): the controller chooses one of the players `among` names, asked
    /// only when there is more than one, and the rest of the resolution
    /// reads that player as [`PlayerRel::Chosen`]. Nothing is targeted
    /// (CR 115.1); with nobody to choose, nobody is chosen.
    ChoosePlayerFrom {
        /// Who may be chosen.
        among: PlayerRel,
    },
    /// "Target creature can't be blocked by creatures [that player] controls
    /// this turn" (The Black Gate): each target becomes unblockable by
    /// creatures the player `by` names controls, until end of turn — the
    /// player as this resolves, not whoever later fits the words. A
    /// restriction on the declaration of blockers (CR 509.1b).
    CantBeBlockedByPlayerThisTurn {
        /// Whose creatures can't block.
        by: PlayerRel,
    },
    /// "Return all [filter] [player] owns to their hand" (Hurkyl's Recall:
    /// "return all artifacts target player owns to their hand"): every
    /// permanent matching the filter whose owner `owner` names, whoever
    /// controls it, goes to its owner's hand. Nothing else is targeted.
    ReturnAllOwnedToHand {
        /// Which permanents.
        filter: &'static Filter,
        /// Whose.
        owner: PlayerRel,
    },
    /// "Choose up to `keep` [filter], then destroy the rest" (Mount Doom):
    /// the controller chooses up to `keep` permanents the filter matches,
    /// any controller's and none targeted, and then every other one the
    /// filter matches is destroyed at once.
    DestroyAllExceptChosen {
        /// What is chosen from and destroyed.
        filter: &'static Filter,
        /// How many may be kept.
        keep: u8,
    },
    /// Each player in `who` discards `count` cards of their choice (CR
    /// 701.9a): Recall's "Discard X cards". `count` is read as the effect
    /// begins; a hand with fewer cards discards what it has.
    DiscardCount {
        /// Who discards.
        who: PlayerRel,
        /// How many cards each of them discards.
        count: Amount,
    },
    /// "… If [condition], [do more] and repeat this process" (Grist, the
    /// Hunger Tide's +1): do `effects`, and do them again for as long as
    /// `condition` holds of what the pass just done did — an
    /// [`Amount::ThisWay`] inside `condition`, or inside `effects`, counts
    /// only the current pass. Grist writes the loyalty counter as an
    /// `IfCondition` at the end of `effects` with the same condition.
    RepeatWhile {
        /// One pass.
        effects: &'static [Effect],
        /// Asked after each pass; the process repeats while it holds.
        condition: crate::Condition,
    },
    /// Do `effects` `times` times, one after another, as if the list had
    /// been printed that many times: Recall's "return a card from your
    /// graveyard to your hand for each card discarded this way". `times` is
    /// read once, as the effect begins (CR 608.2c reads an instruction when
    /// it is followed); zero does nothing.
    Repeat {
        /// How many times.
        times: Amount,
        /// What is done each time.
        effects: &'static [Effect],
    },
    /// "Put any number of cards from your hand on the bottom of your
    /// library" (Valakut Awakening): the controller chooses any number of
    /// the cards in their hand, none included, and they go to the bottom in
    /// the order chosen (the owner orders cards put into a library together,
    /// CR 401.4). [`Amount::ThisWay`]'s `PutIntoLibraryFromHand` counts them.
    PutAnyFromHandOnBottom,
    /// "If a permanent dealt damage this way would die this turn, exile it
    /// instead" (Spikefield Hazard): [`Effect::ExileIfDiesThisTurn`] for
    /// each permanent the resolving source has dealt damage to so far in
    /// this resolution, and for nothing it only aimed at. A target whose
    /// damage was prevented was not dealt damage (CR 615.1).
    ExileDamagedThisWayIfDies,
    /// Remove all counters of one kind from every permanent matching a filter.
    RemoveAllCountersFilter {
        /// Which permanents lose counters.
        filter: &'static Filter,
        /// Which counter kind is removed completely.
        kind: CounterKind,
    },
    /// "Remove all counters from target permanent" (Vampire Hexmage), or from
    /// a targeted player: every counter of every kind, actual reductions only.
    RemoveAllCountersTarget,
    /// The named players get `amount` rad counters (Nuclear Fallout, CR 729).
    Rad {
        /// Recipients relative to the resolution.
        who: PlayerRel,
        /// Number of rad counters.
        amount: Amount,
    },
    /// "You may cast that card, and mana of any type can be spent to cast
    /// that spell" (Tinybones, the Pickpocket): [`Self::MayCastTarget`] where
    /// mana of any type may pay colored costs of the spell.
    MayCastTargetAnyMana,
    /// "You may put [a card matching `filter`] from your hand onto the
    /// battlefield. If an Equipment is put onto the battlefield this way,
    /// attach it to this creature" (The Invincible Iron Man).
    MayPutFromHandOntoBattlefieldAttachIfEquipment {
        /// What cards in hand may be put onto the battlefield.
        filter: &'static Filter,
    },
    /// "[effect] unless [player] gets `poison` poison counters" (The Serpent
    /// Society): each matching player chooses whether to get `poison` poison
    /// counters; if any player doesn't (or no player matches), `effect` runs.
    PlayerMayGetPoisonOr {
        /// Player who may choose to get poison counters.
        player: PlayerRel,
        /// Number of poison counters.
        poison: Amount,
        /// Fallback effect if the player declines.
        effect: &'static Effect,
    },
    /// "Whenever one or more [creatures matching `filter`] deal combat damage
    /// to a player this turn, [effects]" (Aphelia, Viper Whisperer): registers
    /// a delayed triggered ability for the rest of the turn (CR 603.7) whose
    /// `EventPlayer` / `DamagedPlayer` is the player dealt combat damage.
    WheneverOneOrMoreDealCombatDamageToPlayerThisTurn {
        /// Which creatures' combat damage counts.
        filter: &'static Filter,
        /// What the delayed trigger does.
        effects: &'static [Effect],
    },
    /// "Until your next turn, whenever a creature attacks you or a
    /// planeswalker you control, [effects]" (Tamiyo, Seasoned Scholar +2):
    /// registers a delayed triggered ability until the start of the
    /// controller's next turn (CR 603.7) whose `EventObject` is the attacking
    /// creature.
    WheneverCreatureAttacksYouOrYourPlaneswalkerUntilYourNextTurn {
        /// What the delayed trigger does.
        effects: &'static [Effect],
    },
    /// "You may exile `count` [filter] cards from your graveyard. If you do,
    /// [then]" (Emeritus of Ideation): if the controller's graveyard holds at
    /// least `count` matching cards, asks them to choose `count` (or 0 to
    /// decline); if `count` are exiled, runs `then`.
    MayExileFromYourGraveyardThen {
        /// Exact number of cards to exile if chosen.
        count: u8,
        /// What cards in your graveyard qualify.
        filter: &'static Filter,
        /// What happens if `count` cards are exiled this way.
        then: &'static [Effect],
    },
    /// For each token created earlier in this resolution, register a delayed
    /// triggered ability that triggers when the resolving source leaves the
    /// battlefield and runs `effects` with `TargetSpec::EventObject` bound to
    /// that token (Stangg, Dance of Many).
    WhenSourceLeavesBattlefieldForCreatedTokens {
        /// What the delayed trigger does for each created token.
        effects: &'static [Effect],
    },
    /// For each token created earlier in this resolution, register a delayed
    /// triggered ability that triggers when that token leaves the battlefield
    /// and runs `effects` with the resolving source as its source (Stangg,
    /// Dance of Many).
    WhenCreatedTokenLeavesBattlefield {
        /// What the delayed trigger does when the created token leaves.
        effects: &'static [Effect],
    },
    /// "You may remove any number of `kind` counters from this creature. If
    /// you do, create that many `token` tokens" (Tetravus): stamps each
    /// created token with `Rider::CreatedBy(source)`.
    MayRemoveCountersSelfCreateTokens {
        /// Counter kind to remove from the source.
        kind: CounterKind,
        /// Token to create for each counter removed.
        token: &'static TokenDef,
    },
    /// "You may exile any number of tokens created with this creature. If you
    /// do, put that many `kind` counters on this creature" (Tetravus).
    MayExileTokensCreatedWithThisForCounters {
        /// Counter kind to place on the source for each token exiled.
        kind: CounterKind,
    },
    /// "Exile [this spell] with `n` `kind` counters on it" (All Hallow's Eve).
    ExileSourceWithCounters {
        /// Counter kind placed on the exiled card.
        kind: CounterKind,
        /// Number of counters placed on the exiled card.
        n: u16,
    },
    /// Move the source card from exile to its owner's graveyard (All Hallow's Eve).
    MoveSourceToOwnerGraveyard,
    /// "Each player returns all [filter] cards from their graveyard to the
    /// battlefield" under their own control (All Hallow's Eve).
    EachPlayerGraveyardToBattlefield {
        /// Which cards in each player's graveyard are returned.
        filter: &'static Filter,
    },
    /// "Starting with you, each player may put a [filter] card from their
    /// hand onto the battlefield. Repeat this process until no one puts a
    /// card onto the battlefield" (Eureka).
    EachPlayerMayPutFromHandOntoBattlefieldRepeatUntilNone {
        /// Which cards in hand may be put onto the battlefield.
        filter: &'static Filter,
    },
    /// Tawnos's Coffin: exile target creature and all Auras attached to it,
    /// note the counters on that creature, and schedule the delayed return
    /// when the source leaves the battlefield or becomes untapped.
    TawnossCoffinExile,
    /// Tawnos's Coffin delayed trigger resolution: return the exiled creature
    /// tapped under its owner's control with the noted counters, and if so,
    /// return the exiled Auras attached to it under their owners' control.
    ReturnTawnossCoffinExile,
    /// Takklemaggot's death trigger resolution: the dead enchanted creature's
    /// controller chooses a creature this card could enchant; if they do,
    /// return this card from the graveyard to the battlefield under your
    /// control attached to that creature; otherwise return it as a non-Aura
    /// enchantment that loses "enchant creature" and deals 1 damage to that
    /// player at the beginning of their upkeep.
    TakklemaggotDeath,
    /// "If you both own and control this [permanent] and a creature named
    /// `partner_name`, exile them, then meld them into `melded`" (Hanweir Battlements, CR 701.42a).
    MeldWithNamed {
        /// Physical front-face name of the card carrying the meld ability.
        source_name: &'static str,
        /// Exact English name of the meld partner creature.
        partner_name: &'static str,
        /// The melded back-face characteristics and abilities.
        melded: &'static TokenDef,
    },
    /// "Venture into the dungeon" (Dungeon Descent, CR 701.49).
    VentureIntoTheDungeon,
    /// Internal resolution instruction for a mutating creature spell.
    MergeMutatingSpell,
    /// Draw, reveal, and offer exactly one of those cards as a free cast now.
    DungeonDrawThree,
    /// Exile two library cards and offer their ordinary-cost plays now.
    DungeonExileTwo,
    /// Oubliette: choose three distinct permanents, then sacrifice together.
    DungeonSacrificeThree,
    /// Each player may discard (true) or sacrifice (false) rather than lose two life.
    DungeonTax {
        /// Whether the optional payment is a discard.
        discard: bool,
    },
    /// Reveal the hand of each player matching `who` (Inquisition, Amnesia, Rag Man).
    RevealHand {
        /// Whose hand is revealed.
        who: PlayerRel,
    },
    /// Each player matching `who` reveals `count` cards at random from their
    /// hand (Wand of Ith).
    RevealRandomFromHand {
        /// Whose hand is revealed from at random.
        who: PlayerRel,
        /// How many cards are revealed at random.
        count: Amount,
    },
    /// Each player discards any cards in their hand that were revealed earlier
    /// in this resolution (Wand of Ith).
    DiscardRevealedThisWay,
    /// Each player matching `who` discards all cards in their hand matching
    /// `filter` (Amnesia).
    DiscardMatching {
        /// Whose hand is filtered and discarded from.
        who: PlayerRel,
        /// Which cards in hand are discarded.
        filter: &'static Filter,
    },
    /// Each player matching `who` discards `count` cards matching `filter` at
    /// random from their hand (Rag Man).
    DiscardRandomMatching {
        /// Whose hand is discarded from at random.
        who: PlayerRel,
        /// Which cards in hand are eligible.
        filter: &'static Filter,
        /// How many matching cards are discarded at random.
        count: Amount,
    },
    /// "For each [filter], destroy it unless any player pays `life` life"
    /// (Cleansing).
    DestroyEachUnlessAnyPlayerPaysLife {
        /// Which permanents are subject to destruction.
        filter: &'static Filter,
        /// Life paid by any player to save one permanent.
        life: u16,
    },
    /// "You and target player each flip a coin. This source deals `damage`
    /// damage to each player whose coin comes up tails. Repeat this process
    /// until both players' coins come up heads on the same flip" (Mana Clash).
    FlipCoinsDamageTailsRepeatUntilBothHeads {
        /// Damage dealt to each player whose flip is tails.
        damage: Amount,
    },
    /// Each player matching `who` may discard up to `max` cards from their hand
    /// (Mind Bomb).
    DiscardUpToForPlayers {
        /// Which players may discard (in APNAP order).
        who: PlayerRel,
        /// Maximum number of cards each player may discard.
        max: u8,
    },
    /// "Change the target of target spell or ability with a single target to
    /// target player if it targets you" (Reflecting Mirror).
    ChangeTargetToPlayerIfTargetsYou,
    /// "When that creature leaves the battlefield this turn, [effects]"
    /// (War Barge, Runesword): registers a delayed triggered ability for the
    /// rest of the turn watching the first target's current battlefield
    /// incarnation.
    WhenTargetLeavesBattlefieldThisTurn {
        /// What the delayed trigger does when the target leaves.
        effects: &'static [Effect],
    },
    /// "When this permanent leaves the battlefield this turn, [effects]":
    /// registers a delayed triggered ability for the rest of the turn watching
    /// the resolving source's current battlefield incarnation.
    WhenSourceLeavesBattlefieldThisTurn {
        /// What the delayed trigger does when the source leaves.
        effects: &'static [Effect],
    },
    /// "A creature dealt damage by the targeted creature this turn can't be
    /// regenerated" (Runesword).
    TargetDamagedCreaturesCantRegenerateThisTurn,
    /// "If a creature dealt damage by the targeted creature would die this
    /// turn, exile that creature instead" (Runesword).
    ExileCreaturesDamagedByTargetIfTheyDieThisTurn,
    /// "Choose two target blocking creatures controlled by the same player. If
    /// each of those creatures could block all creatures that the other is
    /// blocking, remove both of them from combat. Each one then blocks all
    /// creatures the other was blocking" (Sorrow's Path).
    SwapBlockers,
    /// "This creature deals `amount` damage to each opponent and each
    /// planeswalker it has dealt damage to this game" (The Fallen).
    DealDamageToEachOpponentAndPlaneswalkerDamagedThisGame {
        /// Damage dealt to each qualifying recipient.
        amount: Amount,
    },
    /// In APNAP order, any player may sacrifice `count` matching permanents or
    /// have the source deal `damage` damage to them; if a player does, run
    /// `effects` (Worms of the Earth).
    AnyPlayerMaySacrificeOrTakeDamageThen {
        /// What permanents a player may sacrifice.
        filter: &'static Filter,
        /// How many matching permanents must be sacrificed.
        count: u8,
        /// Damage the source deals to the player if they choose damage instead.
        damage: u16,
        /// Effects that run if a player sacrifices or takes the damage.
        effects: &'static [Effect],
    },
    /// Until end of turn, whenever a player matching `by` taps a permanent
    /// matching `filter` for mana, run `effects` with that player as
    /// `EventPlayer` and that permanent as `EventObject` (High Tide).
    WheneverTappedForManaThisTurn {
        /// Whose mana-tapping triggers this delayed ability.
        by: PlayerRel,
        /// Which permanents qualify when tapped for mana.
        filter: &'static Filter,
        /// Effects to run when triggered.
        effects: &'static [Effect],
    },
    /// Until end of turn, when the targeted creature attacks and isn't
    /// blocked, run `effects` with that creature as `EventObject`
    /// (Delif's Cone, Delif's Cube).
    WhenTargetAttacksAndIsntBlockedThisTurn {
        /// Effects to run when the target attacks and isn't blocked this turn.
        effects: &'static [Effect],
    },
    /// The event object deals `amount` damage to `target` (Farrel's Mantle:
    /// "enchanted creature deals damage equal to its power + 2 to another
    /// target creature").
    EventObjectDealsDamage {
        /// How much damage the event object deals.
        amount: Amount,
        /// Who or what receives the damage.
        target: TargetSpec,
    },
    /// Sacrifice the event object. If it was sacrificed, its last battlefield
    /// incarnation deals `amount` damage to each creature that was blocking it
    /// immediately before the sacrifice (Ib Halfheart, Goblin Tactician).
    SacrificeEventDealDamageToEachBlocker {
        /// Damage dealt to each captured blocker.
        amount: Amount,
    },
    /// The source deals `amount` damage divided evenly, rounded down, among
    /// all permanents on the battlefield matching `filter` (Dwarven Catapult:
    /// "deals X damage divided evenly, rounded down, among all creatures
    /// target opponent controls").
    DealDamageEvenlyToFilter {
        /// Total damage before division.
        amount: Amount,
        /// Which permanents share the damage evenly.
        filter: &'static Filter,
    },
    /// `player` may mill `count` cards; if they don't, run `effect`
    /// (Deep Spawn: "sacrifice it unless you mill two cards").
    PlayerMayMillOr {
        /// Who decides whether to mill.
        player: PlayerRel,
        /// How many cards must be milled (library must have at least `count`).
        count: u8,
        /// Effect to run if `player` declines or cannot mill `count` cards.
        effect: &'static Effect,
    },
    /// For each permanent on the battlefield matching `filter`, run `effects`
    /// with that permanent as `EventObject` and its controller as `EventPlayer`
    /// (Heroism: "For each attacking red creature, its controller may pay…").
    ForEachMatching {
        /// Which permanents are iterated in battlefield order.
        filter: &'static Filter,
        /// Effects to run per matching permanent.
        effects: &'static [Effect],
    },
    /// Each player may tap any number of untapped white creatures they control,
    /// chooses up to two Plains for each creature tapped this way, then
    /// destroys all Plains not chosen this way by any player (Raiding Party).
    RaidingParty,
    /// The next time the first target creature would deal damage this turn,
    /// prevent that damage; if `gain_life` is true, you gain life equal to the
    /// damage prevented this way (Awe Strike).
    PreventNextDamageFromTarget {
        /// Whether you gain life equal to the damage prevented this way.
        gain_life: bool,
    },
    /// Creatures target player controls don't untap during that player's next
    /// untap step (Blinding Beam).
    TargetPlayersCreaturesDontUntapNextUntap,
    /// Each player matching `who` adds `amount` of `color` mana (Blinkmoth Urn).
    AddManaAmountFor {
        /// Who receives the mana.
        who: PlayerRel,
        /// Mana color added.
        color: ManaColor,
        /// Amount of mana added (evaluated per player when `who` is relative).
        amount: Amount,
    },
    /// Exchange control of the triggering event object and the first target
    /// permanent (Confusion in the Ranks).
    ExchangeControlOfEventAndTarget,
    /// Unattach all Equipment from the first target creature (Disarm).
    UnattachAllEquipmentFromTarget,
    /// Each selected player skips their next combat phase (CR 506, CR 614.10).
    SkipNextCombatPhase {
        /// Whose next combat phase is skipped.
        player: PlayerRel,
    },
    /// Target/event player chooses draw step, main phase, or combat phase and
    /// skips each instance of the chosen step or phase this turn (Fatespinner).
    ChoosePhaseToSkipThisTurn,
    /// Flip a coin until you lose a flip or choose to stop; if you lose a flip,
    /// this spell has no effect; if you win one or more flips, deal 3 damage to
    /// target creature; if you win two or more flips, deal 6 damage to each
    /// opponent; if you win three or more flips, draw nine cards and untap all
    /// lands you control (Fiery Gambit).
    FlipCoinsUntilLossOrStopCumulative,
    /// `new_controller` gains control of the permanent this Aura is attached to
    /// indefinitely (Fractured Loyalty).
    AttachedGainControlBy {
        /// Who gains control of the enchanted permanent.
        new_controller: PlayerRel,
    },
    /// Each player matching `player` reveals the top card of their library; if
    /// it matches `filter`, that player may put it onto the battlefield (Gate
    /// to the Aether).
    RevealTopPlayerMayPutOntoBattlefield {
        /// Whose library is revealed and who may put the card onto the battlefield.
        player: PlayerRel,
        /// Filter the revealed top card must match to be put onto the battlefield.
        filter: &'static Filter,
    },
    /// Reveal cards from the top of your library until you reveal a land card;
    /// this source deals damage equal to the number of nonland cards revealed
    /// this way to `target` (doubled if the revealed land card was a Mountain);
    /// put the revealed cards on the bottom of your library in any order
    /// (Goblin Charbelcher).
    RevealUntilLandDealDamage {
        /// Who or what receives the damage.
        target: TargetSpec,
    },
    /// "Pay [cost]. If you don't, you lose the game." It is "pay" and not
    /// "you may pay": a pool that covers it pays it. Otherwise its controller
    /// is warned and may make the mana (CR 605.3a), and the question is never
    /// automatable, because a standing "no" is a standing loss.
    PayManaOrLose {
        /// The mana cost to pay.
        cost: ManaCost,
    },
    /// [`Self::ChangeTextWord`] "until end of turn" (Whim of Volrath): the
    /// word stands changed until the cleanup step (CR 514.2).
    ChangeTextWordThisTurn {
        /// The word family; both distinct words are chosen on resolution.
        kind: crate::TextWordKind,
    },
    /// "The top [filter] card of your graveyard" (Corpse Dance): names the card
    /// the rest of this resolution acts on by where it lies in the pile (CR
    /// 404.2). Nothing is targeted (CR 115.1), so the spell cannot lose it and
    /// a card with hexproof is no obstacle; what follows reads the card as it
    /// reads a target. With no such card, what follows has nothing to act on.
    TopOfYourGraveyard {
        /// What the card must be.
        filter: &'static Filter,
    },
    /// Note the actual mana types paid for this activation on its source's
    /// current incarnation, replacing only the mana mixture of this acquisition.
    NoteActivationMana,
    /// The same linked exile, and its controller may cast that exact card
    /// incarnation for as long as it remains exiled (CR 400.7, 607.3).
    ExileChosenFromHandWithSourceAndCast(&'static Filter),
    /// The exact permanent that caused the trigger gets P/T modifiers, and
    /// optionally keywords, without becoming a target (Battle Cry's "it").
    PumpEventObject {
        /// Power modifier (may be negative/X-driven).
        power: Amount,
        /// Toughness modifier (may be negative/X-driven).
        toughness: Amount,
        /// Keywords granted for the same duration.
        keywords: KeywordSet,
        /// How long the changes last.
        duration: crate::static_ability::Duration,
    },
    /// Exile the card that just died, with counters on its new exile
    /// incarnation. Only its immediate graveyard successor may move (CR
    /// 400.7); a card that has moved on again is not affected.
    ExileEventFromGraveyardWithCounters {
        /// Counter kind placed on the exiled card.
        kind: CounterKind,
        /// Number of counters placed on the exiled card.
        n: u16,
    },
    /// Exile each targeted object and put `n` counters of `kind` on each card
    /// that reaches exile (Zethi, Arcane Blademaster / Chun-Li).
    ExileTargetsWithCounters {
        /// Which targets to exile.
        target: TargetSpec,
        /// Counter kind placed on each exiled card.
        kind: CounterKind,
        /// Number of counters placed on each exiled card.
        n: u16,
    },
    /// Choose one card in exile whose owner stands in `owner` to the
    /// resolving controller and remove `n` counters of `kind` from it. This
    /// is a choice during resolution, not a target (CR 115.10a).
    RemoveCountersFromChosenExile {
        /// Relation the chosen card's owner must satisfy.
        owner: PlayerRel,
        /// Counter kind to remove.
        kind: CounterKind,
        /// Exact number of counters to remove.
        n: u16,
    },
    /// Put counters on each token created earlier in this resolution that is
    /// still on the battlefield. This names no targets and follows the actual
    /// tokens, including additional tokens made by a creation replacement.
    AddCounterCreatedTokens {
        /// Counter kind.
        kind: CounterKind,
        /// How many per token.
        amount: Amount,
    },
    /// Return a graveyard card with entry state and continuous modifiers.
    /// The modifiers are registered for the exact new object version before
    /// entry, so replacement effects and entry triggers see them (CR 611.2e).
    GraveyardToBattlefieldModified {
        /// What: a `CardInGraveyard` or the card named by `EventObject`.
        target: TargetSpec,
        /// Under its owner's control rather than the resolving controller's.
        owner_control: bool,
        /// Whether it enters tapped.
        tapped: bool,
        /// Entry counters, subject to the ordinary counter replacements.
        counters: Option<(CounterKind, u16)>,
        /// Indefinite changes applying to the returned incarnation only.
        modifiers: &'static [crate::Modifier],
    },
    /// "The next spell you cast this turn costs {1} less to cast for each
    /// [amount]" (Mutated Cultist): one additive generic-mana reduction for
    /// the controller's next cast this turn, spent whether or not it reduces
    /// a symbol. Colored symbols are never reduced (CR 118.7a).
    NextSpellThisTurnCostsLess(Amount),
    /// For each card matching `filter` in the selected player's graveyard,
    /// create a token copy with the listed copiable-value exceptions. The
    /// originals stay in the graveyard; the snapshot is taken before any token
    /// enters, so entries cannot change which cards are copied.
    CreateTokenCopiesOfGraveyard {
        /// Whose graveyard is read.
        player: PlayerRel,
        /// Which cards are copied.
        filter: &'static Filter,
        /// The "except" clauses applied to every copy.
        mods: &'static [crate::ability::CopyMod],
    },
    /// A player may pay life; only a successful payment runs `effects`.
    /// The amount is evaluated once, when the choice is offered.
    PlayerMayPayLifeThen {
        /// Who pays.
        player: PlayerRel,
        /// Life cost, evaluated when resolving.
        life: Amount,
        /// What the payment buys.
        effects: &'static [Effect],
    },
    /// Sacrifice the exact permanent whose continuous effect granted this
    /// ability. Unlike [`crate::CostPart::SacrificeGrantor`], this happens
    /// while the ability resolves and may be observed by a reflexive trigger.
    SacrificeGrantor,
    /// "Remove up to N counters from target permanent" (Glissa Sunslayer).
    /// The controller distributes the total over any kinds present; choosing
    /// none is legal. This does not silently become removal of every counter.
    RemoveUpToCountersTarget {
        /// Maximum total counters to remove.
        maximum: u16,
    },
    /// Reveal up to `count` cards from the top of your library. You may move
    /// one matching card to `found`; every other revealed card moves to
    /// `otherwise`. All cards are revealed before any of them moves.
    RevealTopFind {
        /// Destination and entry details for the optional selected card.
        found: Find,
        /// Maximum number of cards revealed.
        count: u8,
        /// What the selected card must match.
        filter: &'static Filter,
        /// Destination for every card not selected.
        otherwise: SearchDest,
    },
    /// In active-player order, each player chooses one permanent they control
    /// for each filter, then sacrifices every other permanent they control.
    /// A permanent may satisfy more than one filter (Cataclysm).
    ///
    /// This variant stays at the enum's end: the derived variant hash is part
    /// of replay identity.
    KeepOneOfEachAndSacrificeRest {
        /// The kinds to keep, in the order the choices are made.
        filters: &'static [&'static Filter],
    },
    /// Madness's triggered ability (CR 702.35a): its owner may cast the
    /// exact exiled incarnation for its madness cost as this ability resolves.
    /// Internal keyword machinery, not a card-authored instruction.
    Madness,
    /// The exact permanent that granted this ability deals damage, rather
    /// than the creature that received and activated it (Blazing Torch,
    /// Ninja's Kunai). Its identity is captured before costs can move it.
    /// Appended to preserve replay identities.
    GrantorDealsDamage {
        /// How much.
        amount: Amount,
        /// To what.
        target: TargetSpec,
    },
    /// Look at the top `count` cards of your library, exile exactly one face
    /// down, and put the rest on the bottom in any order. `cast_types` grants
    /// a paid, indefinite cast permission for that exact exile incarnation,
    /// restricted to prospective spells with one of those types (Vivien,
    /// Champion of the Wilds). Appended to preserve replay identities.
    LookAtTopExileFaceDown {
        /// Maximum number of cards inspected.
        count: u8,
        /// Types the exiled card may be cast as while it remains exiled.
        cast_types: TypeSet,
    },
    /// "Choose a creature type" during spell or ability resolution
    /// (CR 205.3m, CR 608.2d). Remembered for the rest of this resolution for
    /// [`Filter::MatchesChosenTypeOfSource`] and [`Effect::BecomeChosenCreatureType`],
    /// and never altered by text-changing effects (CR 612.1, CR 612.3).
    /// Appended to preserve replay identities.
    ChooseCreatureType {
        /// One creature subtype forbidden by the text (for example `Wall`).
        exclude: Option<baylee_core::ids::SubtypeId>,
    },
    /// Affected permanent(s) become or gain the creature type chosen earlier in
    /// this resolution by [`Effect::ChooseCreatureType`] (CR 205.1b, CR 611.2c,
    /// Layer 4). `Filter::This` follows the targeted permanent (or the source
    /// when untargeted); `Filter::AttachedToBySource` follows the enchanted or
    /// equipped host (including last-known attachment); broader filters lock
    /// their affected set at resolution. Appended to preserve replay identities.
    BecomeChosenCreatureType {
        /// Which permanent(s) change creature type.
        filter: &'static Filter,
        /// `false` replaces existing creature types; `true` adds the chosen
        /// type in addition to existing types.
        additive: bool,
        /// How long the type-changing effect lasts.
        duration: super::Duration,
    },
    /// "Destroy all [filter] [who] controls" (Tsabo's Decree), evaluated under
    /// the resolution's rule context (including any resolution-chosen subtype).
    /// Appended to preserve replay identities.
    DestroyAllOf {
        /// Player(s) whose matching permanents are destroyed.
        who: PlayerRel,
        /// Which permanents controlled by `who` are destroyed.
        filter: &'static Filter,
        /// Whether destroyed permanents can't be regenerated.
        no_regen: bool,
    },
    /// "Shuffle all [filter] cards from [who]'s graveyard into their library"
    /// (Elvish Soultiller). Always shuffles `who`'s library even if zero cards
    /// match, honoring commander replacement (CR 903.9b) before the shuffle.
    /// Appended to preserve replay identities.
    ShuffleGraveyardMatchingIntoLibrary {
        /// Player whose graveyard is swept and whose library is shuffled.
        who: PlayerRel,
        /// Which graveyard cards are shuffled in.
        filter: &'static Filter,
    },
    /// "Target creature blocks this creature this combat if able" (Provoke,
    /// CR 702.39a, CR 509.1c). Binds the exact target incarnation and the exact
    /// source incarnation (CR 400.7) for this combat; does nothing if either
    /// has left the battlefield before resolution. Appended to preserve replay
    /// identities.
    MustBlockSourceIfAbleThisCombat,
    /// "`blocker` blocks `attacker` this combat / this turn if able" (CR 509.1c;
    /// Rampant Elephant, Trumpeting Armodon, Hunt Down). Records a pair-specific
    /// blocking requirement on the exact battlefield incarnations of `blocker`
    /// and `attacker` (CR 400.7). Appended to preserve replay identities.
    MustBlockIfAble {
        /// Which creature(s) gain the requirement to block.
        blocker: TargetSpec,
        /// Which creature(s) they must block if able.
        attacker: TargetSpec,
        /// `true` expires at end of combat; `false` lasts until end of turn.
        this_combat_only: bool,
    },
    /// "Choose a color" during spell or ability resolution (CR 105.4,
    /// CR 608.2d; Prismatic Strands). Stored on the resolution's
    /// `SubjectContext` for [`Filter::OfSourceChosenColor`] without requiring a
    /// permanent on the battlefield. Appended to preserve replay identities.
    ChooseColor,
    /// Generalized chosen-source damage prevention shield (CR 609.7, CR 615.7;
    /// Pilgrim of Justice, Samite Blessing, Charm Peddler, Shieldmage Advocate).
    /// `target: None` protects everything (`Shielded::Everything`);
    /// `target: Some(spec)` protects each resolved recipient (`Player` or exact
    /// `Object` incarnation). `next_only: true` prevents the next damage event
    /// from the chosen source (`all_but` unprevented, optional `gain_life`);
    /// `next_only: false` prevents all damage from the chosen source this turn.
    /// Appended to preserve replay identities.
    PreventFromChosenSource {
        /// Protected recipient(s), or `None` for any recipient.
        target: Option<TargetSpec>,
        /// Eligibility and damage-time source filter (CR 609.7a–b).
        sources: &'static Filter,
        /// Consume after the next matching damage event (`true`) or last until
        /// cleanup (`false`).
        next_only: bool,
        /// Restrict to combat damage (`true`) or any damage (`false`).
        combat_only: bool,
        /// Amount of that damage left unprevented (`0` prevents all).
        all_but: u8,
        /// Controller gains life equal to damage prevented this way (CR 615.5).
        gain_life: bool,
    },
    /// "The next time a `<sources>` would deal [combat] damage [to `<target>`]
    /// this turn, prevent that damage" (Circle of Solace, Trained Pronghorn;
    /// CR 615.7). Waits for the next matching source without choosing a source
    /// on resolution; if multiple matching sources deal damage simultaneously,
    /// prevents one source of the affected controller's choice (CR 616.1).
    /// Appended to preserve replay identities.
    PreventNextFromMatchingSources {
        /// Protected recipient(s), or `None` for any recipient.
        target: Option<TargetSpec>,
        /// Criterion the damage source must match when dealing damage.
        sources: &'static Filter,
        /// Restrict to combat damage (`true`) or any damage (`false`).
        combat_only: bool,
    },
    /// "Prevent all [combat] damage that `<sources>` would deal [to `<target>`]
    /// this turn" (Prismatic Strands; CR 615.1a). Creates a turn-long shield
    /// matching spells, abilities, and permanents alike (including objects
    /// entering later this turn, CR 611.2c). Appended to preserve replay
    /// identities.
    PreventAllDamageFromMatchingThisTurn {
        /// Protected recipient(s), or `None` for any recipient.
        target: Option<TargetSpec>,
        /// Criterion each damage source is tested against when dealing damage.
        sources: &'static Filter,
        /// Restrict to combat damage (`true`) or any damage (`false`).
        combat_only: bool,
    },
    /// Put one or more reflexive triggered abilities onto the stack when the
    /// resolving spell or ability finishes resolving (CR 603.12, CR 603.12a,
    /// CR 603.4). Appended to preserve replay identities.
    ReflexiveTrigger {
        /// What action earlier in this resolution gates the trigger (`Always`
        /// for unconditional "When …" reflexive triggers inside a branch).
        when: ReflexiveWhen,
        /// When `true`, fires at most once even if multiple objects matched
        /// ("when one or more …"); when `false`, fires once per matched
        /// occurrence ("whenever a … this way", CR 603.12a).
        once: bool,
        /// Both intervening-`if` checks use the count captured by the
        /// creating resolution for `ThisWay` (CR 603.4, The Royal Scions).
        condition: Option<&'static crate::Condition>,
        /// Target requirement chosen as the reflexive trigger goes onto the
        /// stack (CR 603.12, CR 603.3d).
        targets: Option<TargetReq>,
        /// Which object(s) from this resolution become the reflexive trigger's
        /// remembered `EventObject` / LKI binding (`TriggerRemember::None` uses
        /// the matched `when` object when one exists).
        remember: TriggerRemember,
        /// Instructions of the reflexive triggered ability.
        effects: &'static [Effect],
    },
    /// Register one or more delayed triggered abilities during resolution
    /// (CR 603.7a–h, CR 603.4). Appended to preserve replay identities.
    RegisterDelayedTrigger {
        /// Step, event, or observation that triggers the delayed ability, plus
        /// its duration and multiplicity.
        when: DelayedTriggerWhen,
        /// Optional intervening-`if` clause checked both when the delayed
        /// ability triggers and when it resolves (CR 603.4).
        condition: Option<&'static crate::Condition>,
        /// Target requirement chosen when the delayed ability goes onto the
        /// stack (CR 603.7d, CR 603.3d).
        targets: Option<TargetReq>,
        /// Remembered object(s) from the creating resolution bound onto the
        /// delayed trigger (`TargetSpec::EventObject` / LKI); for `OnTrigger`
        /// with `TriggerRemember::None`, the future triggering event's own
        /// object/player/amount are bound instead.
        remember: TriggerRemember,
        /// Instructions executed when the delayed triggered ability resolves.
        effects: &'static [Effect],
    },
    /// Tap every surviving target in the named target slot (`First` or
    /// `Second`) without touching the other slot (Arena, dual-target tap
    /// spells; CR 701.26a). Appended to preserve replay identities.
    TapTargetSlot(TargetSlot),
    /// Untap every surviving target in the named target slot (`First` or
    /// `Second`) without touching the other slot (CR 701.26b). Appended to
    /// preserve replay identities.
    UntapTargetSlot(TargetSlot),
    /// Create one or more token copies of a resolved or implicit object
    /// (`TargetSpec::Object`, `ThisObject`, `EventObject`, `CardInGraveyard`,
    /// etc.; CR 707.2, CR 707.9, CR 111.10) under `controller`'s control, with
    /// characteristic exceptions `mods`, optional tapped/attacking/haste riders,
    /// and optional delayed cleanup. Appended to preserve replay identities.
    CreateTokenCopy {
        /// Object to copy (chosen target(s), `ThisObject`, `EventObject`, etc.).
        target: TargetSpec,
        /// Player under whose control the token(s) enter the battlefield.
        controller: PlayerRel,
        /// Number of token copies to create per copied object.
        amount: Amount,
        /// Characteristic exceptions applied in Layer 1 (CR 707.9b).
        mods: &'static [crate::ability::CopyMod],
        /// Whether the token(s) enter tapped.
        tapped: bool,
        /// Whether the token(s) enter attacking (CR 508.4).
        attacking: bool,
        /// Grant haste until end of turn to each created token.
        haste_until_eot: bool,
        /// Delayed sacrifice or exile cleanup scheduled for the created token(s).
        cleanup: CopyCleanup,
    },
    /// Choose an untargeted battlefield permanent matching `filter` during
    /// resolution (prompting when more than one matches, doing nothing when
    /// none match) and create `amount` token copies of it under your control
    /// (Rite of Replication / Mythos of Illuna / untargeted `CopyPermanent`
    /// effects; CR 707.2, CR 707.9). Appended to preserve replay identities.
    ChooseAndCreateTokenCopy {
        /// Battlefield filter evaluated from the resolving controller.
        filter: &'static Filter,
        /// Number of token copies to create of the chosen permanent.
        amount: Amount,
        /// Characteristic exceptions applied in Layer 1 (CR 707.9b).
        mods: &'static [crate::ability::CopyMod],
        /// Whether the token(s) enter tapped.
        tapped: bool,
        /// Whether the token(s) enter attacking (CR 508.4).
        attacking: bool,
        /// Grant haste until end of turn to each created token.
        haste_until_eot: bool,
        /// Delayed sacrifice or exile cleanup scheduled for the created token(s).
        cleanup: CopyCleanup,
    },
    /// Make one or more battlefield permanents become copies of another object
    /// (Cytoshape, Sakashima's Will, Lazav, Mirrorweave, Mirage Mirror; CR 707.2,
    /// CR 707.9, CR 613.1a). Appended to preserve replay identities.
    BecomeCopy {
        /// Which target slot (`First` or `Second`) becomes a copy when
        /// `subject_filter` is `None` (when `First` has no targets, falls back
        /// to the resolving source permanent).
        subject: TargetSlot,
        /// When `Some(filter)`, every battlefield permanent matching `filter`
        /// (other than the copied original itself) becomes a copy instead of
        /// reading `subject` (Mirrorweave).
        subject_filter: Option<&'static Filter>,
        /// Which object supplies the copiable values when
        /// `original_is_second_target` is `false` (`Object` reads primary
        /// targets; `ThisObject` reads the source; `EventObject` reads the
        /// triggering/remembered object, including graveyard/exile/stack cards).
        original: TargetSpec,
        /// When `true`, reads the copied original from `second_targets`
        /// instead of `original`.
        original_is_second_target: bool,
        /// `true` for `Duration::UntilEndOfTurn`, `false` for
        /// `Duration::Indefinite`.
        until_eot: bool,
        /// Characteristic exceptions applied in Layer 1 (CR 707.9b).
        mods: &'static [crate::ability::CopyMod],
    },
    /// Copy a spell or stack ability `amount` times under `controller`'s
    /// control (Reverberate, Twincast, Strionic Resonator, Lithoform Engine;
    /// CR 707.10, CR 707.10c, CR 707.12). Appended to preserve replay
    /// identities.
    CopySpellOrAbility {
        /// Stack spell or ability to copy (`Spell`, `AbilityOnStack`,
        /// `SpellOrAbility`, `ThisObject`, or `EventObject`).
        target: TargetSpec,
        /// Controller of the created stack copies.
        controller: PlayerRel,
        /// Number of copies put onto the stack.
        amount: Amount,
        /// Characteristic exceptions applied when copying a permanent spell
        /// (CR 707.10f / CR 707.12).
        mods: &'static [crate::ability::CopyMod],
        /// Whether `controller` may choose new targets for each copy
        /// (CR 707.10c).
        may_choose_new_targets: bool,
    },
    /// Flip `count` coins sequentially (honoring `Modifier::FlipTwoCoinsIgnoreOne`
    /// per flip and emitting `GameEvent::CoinFlipped`, CR 705.1–2). Executes
    /// `per_win` after each won flip, stops early on the first lost flip when
    /// `stop_on_loss` is `true`, and executes `if_won_all` when `count >= 1`
    /// and every flip was won (Ral Zarek, Stitch in Time, Karplusan Minotaur,
    /// Two-Headed Giant). Appended to preserve replay identities.
    FlipCoins {
        /// Number of coins to flip.
        count: Amount,
        /// Stop flipping immediately upon losing a flip.
        stop_on_loss: bool,
        /// Instructions executed immediately for each won flip.
        per_win: &'static [Effect],
        /// Instructions executed after all `count` flips if `count >= 1` and
        /// zero flips were lost.
        if_won_all: &'static [Effect],
    },
    /// Flip a coin repeatedly until you lose a flip (or until `max_flips`
    /// flips have been made), executing `per_win` on each won flip and `after`
    /// once flipping ends (`Amount::CoinsWonThisResolution` holds the total
    /// flips won; Mana Screw, Krark's Thumb combos, Frenetic Sliver / Molten
    /// Birth / Squee's Revenge families; CR 705). Appended to preserve replay
    /// identities.
    FlipUntilLose {
        /// Optional safety or card-printed upper bound on total flips.
        max_flips: Option<u8>,
        /// Instructions executed immediately on each won flip.
        per_win: &'static [Effect],
        /// Instructions executed once after the losing (or final) flip.
        after: &'static [Effect],
    },
    /// Roll `count` `sides`-sided dice (honoring
    /// `Modifier::RollAdditionalDieIgnoreLowest` per CR 706.6 and journalling
    /// each non-ignored natural roll via `GameEvent::DiceRolled`), add signed
    /// `modifier` (clamped to `0..`), and store the total in the resolution's
    /// `Amount::LastDieRoll` (CR 706.1–6). Appended to preserve replay
    /// identities.
    RollDice {
        /// Number of dice to roll before CR 706.6 replacement modifiers.
        count: Amount,
        /// Number of faces on each die (`4`, `6`, `8`, `10`, `12`, `20`, etc.).
        sides: u8,
        /// Signed modifier added to the sum of the kept rolls (CR 706.2).
        modifier: i8,
    },
    /// Branch on the most recent [`Effect::RollDice`] result in this resolution:
    /// executes `then` when `min <= result <= max` (inclusive) and `otherwise`
    /// when outside that range, allowing AFR result tables to chain cleanly
    /// while exposing every nested branch to `Effect::branches` (CR 706.2).
    /// Appended to preserve replay identities.
    IfDieRollInRange {
        /// Inclusive lower bound.
        min: u8,
        /// Inclusive upper bound (`u8::MAX` for open-ended `N+` rows).
        max: u8,
        /// Instructions executed when the last die result is in `min..=max`.
        then: &'static [Effect],
        /// Instructions executed when the last die result is outside `min..=max`
        /// (chain another `IfDieRollInRange` here for multi-row AFR tables).
        otherwise: &'static [Effect],
    },
    /// Grant protection from the color chosen earlier in this resolution by
    /// [`Effect::ChooseColor`] (or the source's persistent chosen color) until
    /// end of turn to permanent(s) matching `filter` (Akroma's Blessing, Brave
    /// the Elements, Reverent Mantra, Glory; CR 702.16, CR 611.2c). `Filter::This`
    /// follows surviving target(s) (or the source when untargeted);
    /// `Filter::AttachedToBySource` follows the enchanted/equipped host; broader
    /// filters lock their affected battlefield set on resolution. Appended to
    /// preserve replay identities.
    GrantProtectionFromChosenColorUntilEot {
        /// Which permanent(s) gain protection from the chosen color until end of turn.
        filter: &'static Filter,
    },
    /// Execute `effects` once for each item in `domain` in deterministic APNAP
    /// player order (CR 101.4) or permanent order (CR 608.2h), with full
    /// re-entrant suspension so interactive choices inside `effects` pause and
    /// resume cleanly across iterations. Appended to preserve replay identities.
    RepeatEach {
        /// Players, matching permanents, or bounded iteration count.
        domain: RepeatDomain,
        /// Loop body executed on each pass.
        effects: &'static [Effect],
    },
    /// Untargeted resolution choice of `min..=max` objects/cards from
    /// `zone` (`Battlefield` or `Graveyard`) matching `filter` (CR 608.2d),
    /// binding chosen object(s) to `EventObject` (`Remembered`), optionally
    /// moving them via `movement`, and running `then` per chosen object.
    /// Appended to preserve replay identities.
    ChooseCard {
        /// Which player makes the choice.
        chooser: PlayerRel,
        /// Battlefield or graveyard source zone.
        zone: ChooseZone,
        /// Eligibility filter evaluated from the resolving controller.
        filter: &'static Filter,
        /// Minimum selection count (`0` for optional / "up to", clamped to
        /// available legal options per CR 608.2d / CR 609.3).
        min: u8,
        /// Maximum selection count.
        max: Amount,
        /// Optional zone movement applied to each chosen object.
        movement: ChooseMove,
        /// Optional follow-up instructions executed per chosen object with
        /// `EventObject` bound.
        then: &'static [Effect],
    },
    /// Look at (or reveal when `reveal_all` is `true`) the top `count` cards of
    /// `library`, optionally choose `min_pick..=max_pick` cards matching `filter`
    /// (revealing them when `reveal_chosen` is `true`, CR 701.20a), move chosen
    /// cards to `picked` and remaining cards to `rest`, and run `if_picked` if at
    /// least one card was chosen (with `EventObject` bound). Appended to preserve
    /// replay identities.
    PeekAndReveal {
        /// Whose library is inspected.
        library: PlayerRel,
        /// Number of top cards inspected.
        count: Amount,
        /// Publicly reveal all `count` top cards up front rather than looking privately.
        reveal_all: bool,
        /// Reveal chosen cards when `reveal_all` is `false`.
        reveal_chosen: bool,
        /// Filter selectable cards must match (`&Filter::Any` when unrestricted).
        filter: &'static Filter,
        /// Minimum cards to select (`0` for optional / "up to").
        min_pick: u8,
        /// Maximum cards to select (`u8::MAX` for all matching).
        max_pick: u8,
        /// Destination for selected cards.
        picked: PeekPickDest,
        /// Destination for unselected inspected cards.
        rest: PeekRestDest,
        /// Instructions executed when at least one card was selected.
        if_picked: &'static [Effect],
    },
    /// Player(s) matching `who` choose `min..=max` cards matching `filter` from
    /// their hand and reveal them without moving them (CR 701.20a, CR 701.20b),
    /// binding `EventObject` to the first revealed card and running `if_revealed`
    /// if at least one card was revealed. Appended to preserve replay identities.
    RevealFromHand {
        /// Whose hand cards are chosen and revealed from.
        who: PlayerRel,
        /// Eligible cards in hand.
        filter: &'static Filter,
        /// Minimum cards to reveal (`0` for "you may reveal" / "any number").
        min: u8,
        /// Maximum cards to reveal.
        max: Amount,
        /// Executed when at least one card is revealed.
        if_revealed: &'static [Effect],
    },
    /// Reveal the top `count` card(s) of `player`'s library in place (CR 701.20a,
    /// CR 701.20b), bind `EventObject` to the top revealed card, and branch to
    /// `if_matches` when at least one revealed card matches `filter` (or
    /// `otherwise` when cards were revealed and none matched). Appended to
    /// preserve replay identities.
    RevealTop {
        /// Whose library's top card(s) are revealed.
        player: PlayerRel,
        /// Number of top cards revealed.
        count: Amount,
        /// Filter tested against the revealed card(s).
        filter: &'static Filter,
        /// Executed when at least one revealed card matches `filter`.
        if_matches: &'static [Effect],
        /// Executed when cards were revealed and none matched `filter`.
        otherwise: &'static [Effect],
    },
    /// Goad the creature(s) `target` names until the resolving controller's
    /// next turn (CR 701.15a–d). Appended to preserve replay identities.
    Goad {
        /// Which creature(s) to goad (`TargetSpec::Object(&Filter::CREATURE)`
        /// for targeted goad, `TargetSpec::EventObject` for triggered event
        /// goad, `TargetSpec::Attached` for attached goad).
        target: TargetSpec,
    },
    /// Goad every creature on the battlefield matching `filter` (optionally
    /// narrowed to `controlled_by`) until the resolving controller's next turn
    /// (CR 701.15a–d — Disrupt Decorum, Marisi, Geode Rager). Appended to
    /// preserve replay identities.
    GoadAll {
        /// Creature filter evaluated from the resolving controller's side.
        filter: &'static Filter,
        /// Optional controller restriction (e.g. `TargetPlayerOrController`
        /// or `DefendingPlayer`).
        controlled_by: Option<PlayerRel>,
    },
    /// Exile up to `count` cards from the top of each `who` player's library and
    /// grant the resolving controller `permission` on each exiled card
    /// incarnation (CR 601.1a, CR 609.4). Appended to preserve replay identities.
    ExileTopWithPermission {
        /// Whose library top is exiled.
        who: PlayerRel,
        /// Number of top cards to exile (capped by remaining library size).
        count: Amount,
        /// Play or cast permission granted on each exiled card incarnation.
        permission: ExilePermission,
    },
    /// Exile the object(s) named by `target` (optionally linked with `until`
    /// per CR 610.3) and grant the resolving controller `permission` on each
    /// card incarnation that arrives in exile (CR 601.1a, CR 609.4). Appended
    /// to preserve replay identities.
    ExileWithPermission {
        /// Which object(s) to exile.
        target: TargetSpec,
        /// Optional temporary exile duration (such as `SourceLeavesBattlefield`).
        until: Option<ExileUntil>,
        /// Play or cast permission granted on each exiled card incarnation.
        permission: ExilePermission,
    },
    /// Grant the resolving controller `permission` on each card currently in
    /// exile linked to the resolving source incarnation (CR 607.2a, CR 609.4).
    /// Appended to preserve replay identities.
    GrantLinkedExilePermission {
        /// Play or cast permission granted on each linked exiled card incarnation.
        permission: ExilePermission,
    },
    /// Put this exact source card incarnation from your hand or command zone
    /// onto the battlefield tapped and attacking the defender recorded when
    /// [`crate::CostPart::ReturnUnblockedAttacker`] was paid (ninjutsu and
    /// commander ninjutsu, CR 702.49a, CR 702.49c, CR 702.49d). If that
    /// defender is no longer a legal combat defender, enters tapped and not
    /// attacking (CR 508.4a). Appended to preserve replay identities.
    PutNinjutsuOntoBattlefield,
    /// Myriad's resolution body (CR 702.116a): for each opponent other than the
    /// defending player recorded when this creature attacked, you may create a
    /// token copy of this creature tapped and attacking that opponent or a
    /// planeswalker they control, exiled at end of combat. Appended to preserve
    /// replay identities.
    Myriad,
    /// Exert this ability's source permanent if it is still on the battlefield
    /// (CR 701.43a–c): it doesn't untap during its controller's next untap step,
    /// and [`crate::Trigger::Exerted`] / [`ReflexiveEvent::ExertedThis`] observe
    /// the exertion. Appended to preserve replay identities.
    ExertSource,
    /// Manifest the top `count` card(s) of each `who` player's library one at
    /// a time (CR 701.40a–g): put each onto the battlefield face down under
    /// that player's control as a 2/2 colorless nameless creature with no Ward.
    /// Appended to preserve replay identities.
    ManifestTop {
        /// Which player(s) manifest from the top of their library.
        who: PlayerRel,
        /// Number of cards to manifest sequentially (CR 701.40e).
        count: Amount,
    },
    /// Manifest dread for the resolving controller (CR 701.62a–b): look at the
    /// top two cards of your library, manifest one of them, then put the
    /// remaining looked-at card(s) into your graveyard. Appended to preserve
    /// replay identities.
    ManifestDread,
    /// Turn the face-down permanent(s) named by `target` face up (CR 708.8),
    /// honoring CR 701.40g (a manifested permanent represented by an instant
    /// or sorcery card is revealed and remains face down without triggering
    /// `Trigger::TurnedFaceUp`). Appended to preserve replay identities.
    TurnFaceUp {
        /// Which face-down permanent(s) to turn face up.
        target: TargetSpec,
    },
    /// Bolster N (CR 701.39a): choose a creature you control with the least
    /// toughness or tied for least toughness among creatures you control
    /// (untargeted, ignoring marked damage per CR 120.6) and put N +1/+1
    /// counters on that creature. Appended to preserve replay identities.
    Bolster(Amount),
    /// Exile the card(s) named by `target` face up (if not already in exile)
    /// and make each a plotted card on the current turn (CR 702.170c–d).
    /// Appended to preserve replay identities.
    Plot {
        /// Which object(s) become plotted in exile.
        target: TargetSpec,
    },
    /// Exile the top `count` card(s) of each `who` player's library face up
    /// and make each a plotted card on the current turn (CR 702.170c–d).
    /// Appended to preserve replay identities.
    PlotTop {
        /// Which player(s) exile and plot from the top of their library.
        who: PlayerRel,
        /// Number of top library cards to exile and plot.
        count: Amount,
    },
    /// Backup N (CR 702.165a–d): put `count` +1/+1 counters on the targeted
    /// creature; if that is another creature (`target != source`), it also
    /// gains `keywords` and `grant_abilities` until end of turn in layer 6.
    /// Appended to preserve replay identities.
    Backup {
        /// Number of +1/+1 counters placed on the targeted creature.
        count: u8,
        /// Printed keywords below Backup granted to another targeted creature
        /// until end of turn.
        keywords: crate::KeywordSet,
        /// Printed abilities below Backup granted to another targeted creature
        /// until end of turn (`CR 702.165a`, `CR 702.165c–d`).
        grant_abilities: &'static [crate::AbilityDef],
    },
    /// Renown N's resolution effect (CR 702.112a–c): if this ability's source
    /// permanent is still on the battlefield and isn't renowned, put `N` +1/+1
    /// counters on it and it becomes renowned until it leaves the battlefield.
    /// Appended to preserve replay identities.
    BecomeRenowned(u8),
    /// Soulbond's resolution body (CR 702.95a–d): when `with_event_object` is
    /// `false`, you may pair this source creature with an unpaired creature
    /// you control; when `true`, you may pair this source creature with the
    /// entering event creature if both are still unpaired creatures under your
    /// control. Appended to preserve replay identities.
    SoulbondPair {
        /// `false` for soulbond's self-ETB trigger, `true` for soulbond's
        /// other-creature-ETB trigger.
        with_event_object: bool,
    },
    /// Deliver the promised [`crate::GiftKind`], a token or something else, to
    /// the chosen opponent (`PlayerRel::GiftRecipient`, CR 702.174b–j) and emit
    /// `GameEvent::GiftGiven` for `Trigger::GaveGift` (CR 702.174c). Appended
    /// to preserve replay identities.
    DeliverGift(crate::GiftKind),
    /// Incubate `count` for each player matching `who` (CR 701.53a–b,
    /// CR 111.10i): create a double-faced Incubator // Phyrexian token that
    /// enters the battlefield with `count` +1/+1 counters on it. Appended to
    /// preserve replay identities.
    Incubate {
        /// Which player(s) incubate.
        who: PlayerRel,
        /// Number of +1/+1 counters the Incubator token enters with.
        count: Amount,
    },
    /// Exploit's optional ETB sacrifice resolution effect (CR 702.110a–b): you
    /// may sacrifice a creature you control (including this permanent if still
    /// a controlled creature), emitting `GameEvent::CreatureExploited` for
    /// [`crate::Trigger::Exploited`]. Appended to preserve replay identities.
    Exploit,
    /// Craft's resolution effect (CR 702.167a–c, CR 712.11a–b): if the source
    /// card exiled to pay this ability's cost is still in exile and has a
    /// permanent back face, return it to the battlefield transformed under its
    /// owner's control and link the exiled material cards from
    /// [`crate::CostPart::CraftMaterials`] to that permanent. Appended to
    /// preserve replay identities.
    ReturnCraftedTransformed,
    /// Warp's next-end-step delayed trigger effect (CR 702.185a–b): exiles the
    /// exact permanent the warped spell became (`EventObject`); if it is a card
    /// that moves to exile this way, its owner may cast it from exile on a
    /// later turn for as long as it remains exiled. Appended to preserve replay
    /// identities.
    ExileWarped,
    /// Monstrosity N (CR 701.37a–c): if this ability's source permanent is on
    /// the battlefield and isn't already monstrous, put `N` +1/+1 counters on
    /// it, give it the monstrous designation until it leaves the battlefield,
    /// and emit `GameEvent::BecameMonstrous` with `count = N`. Appended to
    /// preserve replay identities.
    Monstrosity(Amount),
    /// Suspect the permanent(s) named by `target` (CR 701.60a–d): each matching
    /// permanent on the battlefield that isn't already suspected becomes
    /// suspected until it leaves the battlefield or becomes unsuspected.
    /// Appended to preserve replay identities.
    Suspect {
        /// Which permanent(s) become suspected.
        target: TargetSpec,
    },
    /// Cause the permanent(s) named by `target` to no longer be suspected
    /// (CR 701.60a): removes the suspected designation if present. Appended to
    /// preserve replay identities.
    Unsuspect {
        /// Which permanent(s) stop being suspected.
        target: TargetSpec,
    },
    /// "The Ring tempts you" (CR 701.54a–d): advances the controller's Ring
    /// emblem tier (`1..=4`), requires choosing a controlled creature as that
    /// player's Ring-bearer if they control at least one creature, and emits
    /// `GameEvent::RingTempted` (even if they control no creatures). Appended
    /// to preserve replay identities.
    RingTemptsYou,
    /// Firebending's resolution effect ("add N {R}. Until end of combat, you
    /// don't lose this mana as steps and phases end", CR 702.189a–b): adds
    /// combat-sustained `{R}` mana and emits `GameEvent::PlayerFirebent` for
    /// [`crate::Trigger::Firebends`]. Appended to preserve replay identities.
    Firebend(Amount),
    /// Mobilize N's resolution effect (CR 702.181a): create `amount` tapped and
    /// attacking 1/1 red Warrior creature tokens ([`crate::WARRIOR_1_1_RED`]),
    /// and sacrifice them at the beginning of the next end step. Appended to
    /// preserve replay identities.
    Mobilize(Amount),
    /// Detain the object(s) named by `target` (CR 701.35a): until your next
    /// turn, that permanent can't attack or block and its activated abilities
    /// can't be activated (including mana abilities). Appended to preserve
    /// replay identities.
    Detain {
        /// Which permanent(s) to detain (`TargetSpec::Object`, `ThisObject`,
        /// `EventObject`, etc.).
        target: TargetSpec,
    },
    /// Detain every battlefield permanent matching `filter` without targeting
    /// (CR 701.35a, e.g. Lavinia of the Tenth). Appended to preserve replay
    /// identities.
    DetainFilter {
        /// Permanents detained as this instruction resolves.
        filter: &'static Filter,
    },
    /// Endure N (CR 701.63a–b): if `amount` evaluates to 1 or more, the source
    /// permanent's controller creates an N/N white Spirit creature token
    /// ([`crate::SPIRIT_X_X_WHITE`]) unless the source permanent is still on
    /// the battlefield and they choose to put N +1/+1 counters on it. Appended
    /// to preserve replay identities.
    Endure(Amount),
    /// Clash with an opponent (CR 701.30a–d): if the resolving controller has
    /// multiple opponents, they choose one; each clashing player reveals the
    /// top card of their library simultaneously, decides in APNAP order whether
    /// to put that card on the bottom of their library, moves chosen cards
    /// simultaneously, and wins the clash iff they revealed a card with a
    /// strictly greater mana value than all other revealed cards. Executes
    /// `on_win` if the resolving controller won the clash, and `on_loss`
    /// otherwise. Appended to preserve replay identities.
    Clash {
        /// Instructions executed when the resolving controller wins the clash.
        on_win: &'static [Effect],
        /// Instructions executed when the resolving controller does not win.
        on_loss: &'static [Effect],
    },
    /// Create an additional combat phase after the current phase, optionally
    /// followed by an additional postcombat main phase (CR 500.8; Relentless
    /// Assault, Seize the Day, Aurelia, Fury of the Horde). Multiple extra
    /// phases created before the current phase ends occur in LIFO order (most
    /// recently created first, CR 500.8) while preserving any remaining normal
    /// phases of the turn afterwards. Appended to preserve replay identities.
    AdditionalCombatPhase {
        /// Whether an additional main phase immediately follows the created
        /// combat phase (`true` for "followed by an additional main phase").
        followed_by_main_phase: bool,
    },
    /// Awaken N's resolution body (CR 702.113a): put `count` +1/+1 counters on
    /// target land you control and make it a 0/0 Elemental creature with haste
    /// indefinitely while retaining its land type and subtypes ("It's still a
    /// land"). Appended to preserve replay identities.
    AwakenLand {
        /// Number of +1/+1 counters placed on the targeted land.
        count: u16,
    },
    /// Cipher's spell-resolution instruction (CR 702.99b): if the resolving
    /// spell is represented by a card, its controller may exile it encoded on a
    /// creature they control (`ChoicePrompt::CipherEncode`). Appended to
    /// preserve replay identities.
    Cipher,
    /// Cipher's combat-damage trigger body (CR 702.99b–c): while the encoded
    /// card remains in exile, the controller of the creature that dealt combat
    /// damage to a player may copy the encoded card and cast the copy without
    /// paying its mana cost. Appended to preserve replay identities.
    CipherCastEncoded,
    /// Champion's ETB trigger body (CR 702.72a): sacrifice this permanent
    /// unless you exile another permanent you control matching `filter`
    /// (`ChoicePrompt::Champion`), linking the exiled card to this incarnation
    /// for [`Self::ReturnChampioned`]. Appended to preserve replay identities.
    Champion {
        /// Quality of controlled permanent that may be championed.
        filter: &'static Filter,
    },
    /// Champion's LTB trigger body (CR 702.72a): return the card exiled by this
    /// permanent's [`Self::Champion`] ability to the battlefield under its
    /// owner's control. Appended to preserve replay identities.
    ReturnChampioned,
    /// Set the source permanent's level as a Class level ability resolves
    /// (CR 717.2a). Appended to preserve replay identities.
    SetClassLevel(u8),
    /// Deal damage simultaneously to a permanent and its controller.
    /// Appended to preserve replay identities.
    DamagePermanentAndController {
        /// Permanent receiving damage and determining which player receives damage.
        target: TargetSpec,
        /// Damage dealt to the permanent.
        permanent_amount: Amount,
        /// Damage dealt to the permanent's controller.
        controller_amount: Amount,
    },
    /// Repeat a sub-sequence of instructions with optional pre-check, optional
    /// post-condition, optional `"you may repeat this process"` prompt, and
    /// optional iteration cap (Kindle the Carnage, Dance with Calamity, Helm of
    /// Obedience; CR 608.2c). Capped by the engine's finite repeat safety bound.
    /// Appended to preserve replay identities.
    RepeatProcess {
        /// Instructions executed on each pass.
        effects: &'static [Effect],
        /// Optional maximum number of passes (`None` = bounded only by engine cap).
        max_times: Option<Amount>,
        /// Condition checked before each pass (`false` stops before running `effects`).
        pre_condition: Option<crate::Condition>,
        /// Condition checked after each pass (`false` stops after running `effects`).
        post_condition: Option<crate::Condition>,
        /// Whether the controller is asked `YesNo` before continuing (`"you may repeat"`).
        optional: bool,
        /// When `optional` is `true`, whether to also ask before the very first pass.
        optional_before_first: bool,
        /// When `true`, `Amount::ThisWay` inside `effects` / `post_condition`
        /// resets per pass; when `false`, `Amount::ThisWay` accumulates across passes.
        per_pass_this_way: bool,
    },
    /// Starting with the resolving controller and proceeding in turn order, each
    /// player votes among named `options` (`CR 701.38a–d`, Will of the council,
    /// Council's dilemma, Secret council), honoring [`crate::Modifier::AdditionalVotes`]
    /// (`CR 701.38c`) and resolving according to `outcome` while recording vote
    /// totals for [`Amount::VoteCount`]. Appended to preserve replay identities.
    Vote {
        /// Named ballot options in printed order.
        options: &'static [VoteOption],
        /// How vote totals determine which option effects run.
        outcome: VoteOutcome,
        /// When `true` (*Secret council*, `CR 701.38d`), ballots remain hidden
        /// from public views until every player has finished voting.
        secret: bool,
    },
    /// Starting with the resolving controller and proceeding in turn order, each
    /// player votes for an object in `zone` matching `filter` (`CR 701.38`),
    /// honoring [`crate::Modifier::AdditionalVotes`], then applies `action` to
    /// all objects tied for the most votes (or runs `if_no_votes` when zero
    /// votes were cast). Appended to preserve replay identities.
    VoteObjects {
        /// Zone holding candidate objects (`Battlefield` or controller's `Graveyard`).
        zone: crate::filter::ZoneRef,
        /// Filter candidate objects must match relative to the resolving controller.
        filter: &'static Filter,
        /// Whether voters may decline to vote (`UpTo$ True`, e.g. *Vault 11*).
        optional: bool,
        /// Whether ballots stay hidden until all players finish voting (`CR 701.38d`).
        secret: bool,
        /// Action performed on every object tied for the most votes (`>= 1` vote).
        action: VoteObjectAction,
        /// Effects executed when zero votes were cast for any object.
        if_no_votes: &'static [Effect],
    },
    /// Reduce the cost of spells cast by `who` matching `filter` by `generic`
    /// (evaluated on resolution per `CR 608.2h`) and/or `mana` (`colored_only`),
    /// either consumed on the next matching spell cast (`next_only: true`, e.g.
    /// *Kaza, Roil Chaser*, *Elminster*, *Peerless Samurai*) or active for all
    /// matching spells across `duration` (`next_only: false`, e.g. *Will, Scion
    /// of Peace*, *Rowan, Scion of War*, *Will Kenrith*). Appended to preserve
    /// replay identities.
    ReduceNextSpellCost {
        /// Player(s) whose matching spells receive the cost reduction.
        who: PlayerRel,
        /// Filter matching prospective spells on the stack.
        filter: &'static Filter,
        /// Generic mana reduction evaluated as this instruction resolves.
        generic: Amount,
        /// Colored/specific mana reduction (`ManaCost::ZERO` when generic-only).
        mana: ManaCost,
        /// When `true`, `mana` reduces colored pips only (`CR 118.7c`).
        colored_only: bool,
        /// When `true`, expires after `who` finishes casting one matching spell.
        next_only: bool,
        /// How long the reduction lasts (`UntilEndOfTurn`, `UntilYourNextTurn`, `Indefinitely`).
        duration: super::Duration,
    },
    /// Immediately play or cast (`cast_only`) `count` matching card(s) (or copies
    /// when `copy` is `true`) from `source` controlled by `controller` under
    /// `cost` during resolution (`CR 608.2g`), suspending and resuming any
    /// trailing `Effect`s in the instruction slice after the nested play(s)
    /// finish and recording played objects in `ThisWay`. Appended to preserve
    /// replay identities.
    Play {
        /// Where candidate card(s) are gathered from.
        source: PlaySource,
        /// Filter candidate card(s) / prospective spells must match.
        filter: &'static Filter,
        /// Player who chooses and plays/casts the card(s).
        controller: PlayerRel,
        /// How many cards from the candidate set may be played/cast.
        count: PlayCount,
        /// Mana cost regime (`WithoutPayingManaCost`, `Normal`, `AnyManaColor`, `Alternative`).
        cost: PlayCostMode,
        /// `true` restricts to casting spells (`CR 305.9`); `false` also permits land drops.
        cast_only: bool,
        /// `true` copies each chosen card in exile and casts the copy (`CopyCard$ True`).
        copy: bool,
        /// `true` puts `Rider::ExileInsteadOfGraveyard` on spells cast this way.
        exile_instead_of_graveyard: bool,
        /// `true` lets `controller` decline (`min = 0`); `false` requires playing if able.
        optional: bool,
    },
    /// The player `PlayerRel` names takes the initiative (CR 725.1–725.3).
    /// Even if that player already has the initiative, taking the initiative
    /// fires the inherent "Whenever you take the initiative, venture into
    /// Undercity" trigger (CR 725.2). Appended to preserve replay identities.
    TakeInitiative(PlayerRel),
    /// Venture into Undercity (CR 701.49d): if not currently in a dungeon,
    /// enter [`baylee_core::Dungeon::Undercity`] at its entrance room (`Secret
    /// Entrance`); if already in any dungeon, advance to the next room of that
    /// dungeon. Appended to preserve replay identities.
    VentureIntoUndercity,
    /// Undercity's final room ("Throne of the Dead Three"): reveal the top ten
    /// cards of your library, put a creature card from among them onto the
    /// battlefield with three +1/+1 counters on it, grant it hexproof until
    /// your next turn, then shuffle. Appended to preserve replay identities.
    DungeonThroneOfTheDeadThree,
    /// Set base power and toughness of matching permanents to resolution-time
    /// [`crate::PtCount`] values (CR 608.2h, CR 611.2c, layer 7b). Appended to
    /// preserve replay identities.
    SetPTByCountFilter {
        /// Permanents affected at resolution (`&Filter::This` for self/target).
        filter: &'static Filter,
        /// Base power expression evaluated as this resolves.
        power: crate::PtCount,
        /// Base toughness expression evaluated as this resolves.
        toughness: crate::PtCount,
        /// Duration of the layer-7b base P/T effect.
        duration: super::Duration,
    },
    /// Composable reveal-until-matching (or exile-until-matching when
    /// `exile_while_revealing` is `true`) library operation (`CR 701.20a`,
    /// `DigUntil.RememberFound`): turns over cards from the top of `library`
    /// (up to `max_revealed` when `Some`) until `count` cards matching `filter`
    /// are found or the library ends, places matched cards at `found` and
    /// remaining cards at `rest`, and — whenever at least one matching card was
    /// found — binds the found card(s) to [`TargetSpec::EventObject`] and
    /// `SubjectContext::found` (plus `Rider::Linked` when `found` is
    /// [`RevealUntilFound::ExileLinked`]) and executes `then`. Appended to
    /// preserve replay identities.
    RevealUntilThen {
        /// Whose library is revealed or exiled from.
        library: PlayerRel,
        /// Filter each card is tested against relative to the resolving controller.
        filter: &'static Filter,
        /// How many matching cards to stop at (`Amount::Fixed(1)` for single hit).
        count: Amount,
        /// Optional cap on total cards turned over (`None` = whole library).
        max_revealed: Option<Amount>,
        /// `true` exiles each card from top of library as it turns over; `false` reveals from the library first.
        exile_while_revealing: bool,
        /// Destination for matched card(s).
        found: RevealUntilFound,
        /// Destination for all other turned-over card(s) (and matched cards when `found` is `SameAsRest`).
        rest: RevealUntilRest,
        /// Effects executed when at least one matching card was found, with `EventObject` and `found` bound.
        then: &'static [Effect],
    },
    /// Sequentially execute `then` once for each object in `zone` matching
    /// `filter` (additionally restricted to `SubjectContext::found` when
    /// `only_found` is `true`), snapshotted in deterministic order when the
    /// loop begins (`CR 101.4`, `CR 608.2h`: controller APNAP + battlefield
    /// order on the battlefield; owner APNAP + zone order in non-battlefield
    /// zones). Skips snapshotted objects that left their zone mid-loop
    /// (`CR 400.7`), binds [`TargetSpec::EventObject`] and
    /// [`PlayerRel::EventPlayer`] on each pass, supports interactive `Pending`
    /// choices and nested loops, and restores outer event bindings afterward.
    /// Appended to preserve replay identities.
    RepeatEachObject {
        /// Zone whose objects are snapshotted when the loop begins.
        zone: ZoneSel,
        /// Filter each candidate object must match when snapshotted.
        filter: &'static Filter,
        /// When `true`, only objects recorded in `SubjectContext::found` earlier in this resolution are iterated.
        only_found: bool,
        /// Instructions executed sequentially for each snapshotted object.
        then: &'static [Effect],
    },
    /// Create `amount` tokens of `token` under `who`'s control with copiable
    /// base power and toughness set at creation time (`CR 111.3`, `CR 707.2`).
    /// A token that is no creature and prints neither has neither (CR 208.1).
    /// Appended to preserve replay identities.
    CreateTokenSized {
        /// Printed characteristics and abilities of the token.
        token: &'static TokenDef,
        /// Count before token-creation replacements.
        amount: Amount,
        /// Creation-time base power (`CR 111.3`).
        power: Amount,
        /// Creation-time base toughness (`CR 111.3`).
        toughness: Amount,
        /// Controller (and owner, `CR 111.2`) under whom the tokens are created.
        who: PlayerRel,
        /// Whether created tokens enter tapped.
        tapped: bool,
        /// Whether created tokens enter attacking (`CR 508.4`).
        attacking: bool,
        /// Whether created tokens gain haste until end of turn.
        haste_until_eot: bool,
        /// Optional delayed sacrifice or exile cleanup (`CR 603.7`).
        cleanup: CopyCleanup,
    },
    /// Distribute `amount` counters of `kind` as you choose among one or more
    /// target objects (`CR 601.2d`), announced before costs are paid (or as an
    /// ability goes on the stack) with at least one counter assigned per chosen
    /// target. Appended to preserve replay identities.
    PutCountersDivided {
        /// Counter type to distribute.
        kind: CounterKind,
        /// Total counters to distribute, evaluated at announcement time (`CR 601.2d`).
        amount: Amount,
    },
    /// Move `subject` onto the battlefield (or exile-then-return when `blink`
    /// is `true`) and atomically apply `modifiers` (for `duration`) and
    /// optional entry `counters` before ETB checks (`CR 611.2e`, `CR 614.12`),
    /// optionally attaching the resolving source permanent (`attach_source`)
    /// and registering a leaves-the-battlefield cleanup on the source
    /// (`when_source_leaves`) for *Animate Dead*, *Dance of the Dead*,
    /// *Necromancy*, *The Master, Transcendent*, *Enduring Curiosity*,
    /// *Abuelo's Awakening*, *Xu-Ifit*, and *Ghost Vacuum*. Appended to
    /// preserve replay identities.
    MoveAndModify {
        /// Object(s) to move onto the battlefield.
        subject: MoveSubject,
        /// Required origin zone (`Some(ZoneRef::Graveyard)` when reanimating
        /// from a graveyard, `None` when moving from whatever zone `subject`
        /// currently occupies).
        expected_origin: Option<crate::ZoneRef>,
        /// When `true`, exile `subject` from the battlefield first and return
        /// that exiled card immediately to the battlefield (*flicker* + modify).
        blink: bool,
        /// `true` puts the permanent onto the battlefield under its owner's
        /// control; `false` puts it under the resolving ability's controller.
        owner_control: bool,
        /// Whether the permanent enters tapped.
        tapped: bool,
        /// Face index to enter on (`None` = front face `0`, `Some(1)` = back/transformed).
        face: Option<u8>,
        /// Optional `(kind, amount)` counters placed on the entering permanent
        /// as it enters (`CR 122.6`, e.g. X `+1/+1` counters on *Abuelo's Awakening*).
        counters: Option<(CounterKind, Amount)>,
        /// Continuous modifiers bound to the entering permanent's exact
        /// incarnation before ETB triggers / replacement checks run.
        modifiers: &'static [crate::Modifier],
        /// How long `modifiers` apply (`Indefinitely`, `UntilEndOfTurn`,
        /// `WhileSourceOnBattlefield`, etc.).
        duration: super::Duration,
        /// When `true` and the resolving source is still on the battlefield,
        /// attach that source Aura/permanent to the entered permanent.
        attach_source: bool,
        /// Optional delayed action on the entered permanent when the resolving
        /// source leaves the battlefield (*Animate Dead* / *Necromancy*).
        when_source_leaves: Option<SourceLeaveAction>,
    },
    /// Generalized untargeted resolution choice of `min..=max` objects/cards
    /// from `zone` (`Battlefield`, `Graveyard`, `Hand`, `Exile`, `LinkedExile`,
    /// or `Found`) matching `filter` (`CR 608.2d`, `CR 609.3`), optionally
    /// revealing chosen cards (`reveal_chosen`, `CR 701.20a`), applying
    /// `movement` to chosen objects and `not_chosen_movement` to remaining
    /// eligible objects, executing `then` (when at least one object was chosen)
    /// with `SubjectContext::found` + [`TargetSpec::EventObject`] bound to the
    /// chosen object(s), and executing `for_unchosen` (when at least one
    /// eligible object was not chosen) with `SubjectContext::found` +
    /// [`TargetSpec::EventObject`] bound to the unchosen object(s). Appended
    /// beside [`Self::ChooseCard`] to preserve replay identities.
    ChooseCardEx {
        /// Which player makes the choice.
        chooser: PlayerRel,
        /// Zone or `Found` collection from which options are offered.
        zone: ChooseZone,
        /// Eligibility filter evaluated from the resolving controller (with
        /// [`Filter::ControlledByChooser`] bound to the choosing seat).
        filter: &'static Filter,
        /// Minimum selection count (`0` for optional / "up to", clamped to
        /// available legal options per `CR 608.2d` / `CR 609.3`).
        min: u8,
        /// Maximum selection count.
        max: Amount,
        /// Whether chosen card(s) are explicitly revealed (`CR 701.20a`).
        reveal_chosen: bool,
        /// Optional zone movement applied to each chosen object.
        movement: ChooseMove,
        /// Optional zone movement applied to each eligible unchosen object.
        not_chosen_movement: ChooseMove,
        /// Instructions executed when at least one object was chosen, with
        /// `SubjectContext::found` and `EventObject` bound to the chosen objects.
        then: &'static [Effect],
        /// Instructions executed when at least one eligible object was not
        /// chosen, with `SubjectContext::found` and `EventObject` bound to the
        /// unchosen objects.
        for_unchosen: &'static [Effect],
    },
    /// Separate eligible objects in `zone` matching `filter` (additionally
    /// narrowed to `SubjectContext::found` when `only_found` is `true`) into two
    /// piles (`CR 700.3`: `separator` names the first pile via
    /// `ChoicePrompt::FirstPile`, where either pile may be empty), then
    /// `pile_chooser` chooses one pile (`Pending::ChoosePile`), executing
    /// `chosen_pile` with `SubjectContext::found` + [`TargetSpec::EventObject`]
    /// bound to the chosen pile's objects and `unchosen_pile` with
    /// `SubjectContext::found` + [`TargetSpec::EventObject`] bound to the other
    /// pile's objects (*Liliana of the Veil*, *Jace, Architect of Thought*,
    /// *Unesh, Criosphinx Sovereign*, *Hostile Negotiations*, *Truth or Tale*).
    /// Appended to preserve replay identities.
    SeparateIntoTwoPiles {
        /// Which player separates the objects into two piles.
        separator: PlayerRel,
        /// Which player chooses one of the two piles.
        pile_chooser: PlayerRel,
        /// Zone whose objects are separated.
        zone: ZoneSel,
        /// Filter each candidate object must match.
        filter: &'static Filter,
        /// When `true`, only objects recorded in `SubjectContext::found`
        /// earlier in this resolution are separated.
        only_found: bool,
        /// Effects executed for the chosen pile (when non-empty) with
        /// `SubjectContext::found` and `EventObject` bound to its objects.
        chosen_pile: &'static [Effect],
        /// Effects executed for the unchosen pile (when non-empty) with
        /// `SubjectContext::found` and `EventObject` bound to its objects.
        unchosen_pile: &'static [Effect],
    },
    /// Choose one counter kind from `choices` on resolution and put `amount`
    /// counters of the chosen kind on `target` (`"put your choice of … counter
    /// on …"`, CR 122.1, CR 608.2d; *Elspeth Resplendent*, *Kayla's Command*,
    /// *Indominus Rex*). Appended to preserve replay identities.
    PutCounterChoice {
        /// Object(s) or player(s) receiving the chosen counter kind.
        target: TargetSpec,
        /// Eligible counter kinds offered to the resolving ability's controller.
        /// Empty: the kinds of counters already on the one object or player
        /// `target` names ("choose a counter on it, then put another counter of that
        /// kind on it", Dathon, His Heart Open). With none there is nothing
        /// to choose and nothing happens.
        choices: &'static [CounterKind],
        /// Number of counters of the chosen kind to place.
        amount: Amount,
    },
    /// Execute nested `effects` with the active target group temporarily
    /// swapped to the ability's second target group (`second_targets` and its
    /// player targets) and restore the outer target group afterward,
    /// preserving suspension safety across any nested `Pending` choice
    /// (*Aether Helix*, *Aether Tradewinds*, *Badlands Revival*, *Angrath's
    /// Fury*, *Assassin Gauntlet*). Appended to preserve replay identities.
    WithSecondTarget(&'static [Effect]),
    /// Execute nested `effects` with the active target group temporarily
    /// swapped to the ability's third target group (`third_targets` and its
    /// player targets) and restore the outer target group afterward,
    /// preserving suspension safety across any nested `Pending` choice
    /// (*Cone of Flame*). Appended to preserve replay identities.
    WithThirdTarget(&'static [Effect]),
    /// Attach permanent(s) in `object` slot (Equipment, Aura, or Fortification
    /// on the battlefield, enforcing `CR 301.5c`, `CR 303.4d`, `CR 701.3`, and
    /// `CR 702.16c`) to the permanent or player in the `to` slot (*Aura Finesse*, *Barret,
    /// Avalanche Leader*, *Cloud, Ex-SOLDIER*, *Amy Rose*). Appended to
    /// preserve replay identities.
    AttachSlot {
        /// Slot naming the attachment permanent(s) to move.
        object: TargetSlot,
        /// Slot naming a permanent on the battlefield or an enchantable player.
        to: TargetSlot,
        /// When `true`, ask the controller via `YesNoPrompt::MayDo` before
        /// attaching.
        optional: bool,
    },
    /// Apply a temporary continuous modifier to `target` (targeted or named
    /// permanent(s) or player(s), CR 611.2, `DB$ Effect` statics; *Abeyance*,
    /// *Orim's Chant*, *Academic Dispute*, *Veil of Summer*-likes) for
    /// `duration` (`UntilEndOfTurn`, `UntilYourNextTurn`,
    /// `WhileSourceOnBattlefield`, `Indefinitely`, etc.). Appended to preserve
    /// replay identities.
    AddTempModifier {
        /// Subject permanent(s) or player(s) affected by `modifier`.
        target: TargetSpec,
        /// Continuous modifier registered in its derived layer (`Modifier::layer`).
        modifier: crate::Modifier,
        /// How long the continuous effect lasts.
        duration: super::Duration,
    },
    /// Apply a global/filtered temporary continuous modifier matching `filter`
    /// (CR 611.2c, `DB$ Effect` global statics; *Silence*, *Determined*, *Veil
    /// of Summer*, board-wide temporary rules) for `duration` (`UntilEndOfTurn`,
    /// `UntilYourNextTurn`, `WhileSourceOnBattlefield`, `Indefinitely`, etc.).
    /// Locks affected permanents at resolution iff `modifier` changes
    /// characteristics or control; rules-modifying effects apply dynamically.
    /// Appended to preserve replay identities.
    AddGlobalTempModifier {
        /// Filter matching affected permanents (or `&Filter::Any` for player-scoped rules).
        filter: &'static Filter,
        /// Continuous modifier registered in its derived layer (`Modifier::layer`).
        modifier: crate::Modifier,
        /// How long the continuous effect lasts.
        duration: super::Duration,
    },
    /// Create a turn-long one-shot prevention shield preventing the next time
    /// `sources` would deal [combat] damage to `recipients` this turn, then
    /// immediately executing `then` with [`ThisWay::DamagePrevented`] bound to
    /// the amount of damage prevented (CR 615.5, CR 615.8; *Awe Strike* and
    /// prevention-with-rider spells). Does not trigger `then` when 0 damage is
    /// prevented (e.g., if damage can't be prevented). Appended to preserve
    /// replay identities.
    PreventNextDamageWithThen {
        /// Damage source(s) to prevent (`TargetSpec::Object`, `ThisObject`,
        /// `EventObject`, or `AnyTarget` for any source).
        sources: TargetSpec,
        /// Protected recipient(s) (`TargetSpec::AnyTarget` for anything,
        /// `Player(rel)`, `AnyPlayer`, `Object`, `ThisObject`, `EventObject`).
        recipients: TargetSpec,
        /// Restrict to combat damage (`true`) or any damage (`false`).
        combat_only: bool,
        /// Rider effects executed after damage commits with
        /// [`ThisWay::DamagePrevented`] bound to the prevented amount.
        then: DamageRider,
    },
    /// Generalized multi-permanent control change (`CR 613.1b`, `CR 611.2b–c`;
    /// *Broadcast Takeover*, *Ashiok, Sculptor of Fears*, *Call for Aid*).
    /// Registers timestamped Layer-2 `Modifier::GainControl` effects with
    /// `duration` for all matching battlefield permanents (supporting
    /// resolution-scoped `Filter::ControlledBy`), optionally untapping them
    /// (`untap`) and/or granting haste until end of turn (`haste_until_eot`).
    /// Appended to preserve replay identities.
    GainControlAllEx {
        /// Battlefield permanents whose control changes.
        filter: &'static Filter,
        /// Player who gains control (prompts `ChoosePlayer` if multiple seats match).
        to: PlayerRel,
        /// How long the control change lasts (`WhileSourceOnBattlefield`,
        /// `UntilEndOfTurn`, `Duration::Permanent` / `Indefinitely`, etc.).
        duration: super::Duration,
        /// Whether each affected permanent is untapped.
        untap: bool,
        /// Whether each affected permanent gains haste until end of turn.
        haste_until_eot: bool,
    },
    /// Generalized single-/target-subject control change (`CR 613.1b`,
    /// `CR 611.2b–c`; *Charisma*, *Contested War Zone*, *Fractured Loyalty*,
    /// *Blim, Comedic Genius*, *Flayer of Loyalties*). Supports `TargetSpec::Object`,
    /// `ThisObject`, `EventObject`, `Object(&Filter::AttachedToBySource)`,
    /// relative `PlayerRel::EventSourceController` / `ControllerOfEvent` /
    /// `EventPlayer` / `DamagedPlayer`, `WhileSourceOnBattlefield`,
    /// `UntilEndOfTurn`, `Duration::Permanent` / `Indefinitely`, optional
    /// untap, and optional haste until end of turn. Appended to preserve
    /// replay identities.
    GainControlEx {
        /// Permanent(s) whose control changes.
        target: TargetSpec,
        /// Player who gains control (prompts `ChoosePlayer` if multiple seats match).
        to: PlayerRel,
        /// How long the control change lasts (`WhileSourceOnBattlefield`,
        /// `UntilEndOfTurn`, `Duration::Permanent` / `Indefinitely`, etc.).
        duration: super::Duration,
        /// Whether each affected permanent is untapped.
        untap: bool,
        /// Whether each affected permanent gains haste until end of turn.
        haste_until_eot: bool,
    },
    /// Each player matching `who` (in APNAP order, CR 101.4) chooses any number
    /// of permanents they control matching `filter` (`min: 0`, `max: all`),
    /// then all chosen permanents are sacrificed simultaneously (CR 603.10a,
    /// CR 701.21a), populating `SubjectContext::found` and resolution LKI
    /// sacrifice accumulators (*Angelic Aberration*, *Bound*). Appended to
    /// preserve replay identities.
    SacrificeAnyNumber {
        /// Which player(s) may sacrifice any number of matching permanents.
        who: PlayerRel,
        /// Permanent filter evaluated from the resolving ability's controller.
        filter: &'static Filter,
    },
    /// Like [`Self::ChooseOne`], but filters out modes disallowed by
    /// `restriction` (`ModalRestriction::OncePerTurn` or
    /// `ModalRestriction::OncePerPermanent`, CR 700.2i, CR 400.7; *Henrika
    /// Domnathi*, *Demonic Pact*). Appended to preserve replay identities.
    ChooseOneRestricted {
        /// Inline resolution branches, indexed `0..choices.len()`.
        choices: &'static [Effect],
        /// Repeat-selection restriction scoped to the source permanent incarnation.
        restriction: ModalRestriction,
    },
    /// Dynamically evaluate `min` and `max` on resolution (clamping `max` to
    /// affordable energy, spendable floating generic mana, or payable life when
    /// `pay_cost` is `Some`, skipping the choice and `then` if `min > max`),
    /// prompt `chooser` via `Pending::ChooseNumber`, pay the chosen cost when
    /// `pay_cost` is `Some`, bind [`Amount::ResolutionChosenNumber`] for `then`
    /// and any subsequent effects in the same resolution, and execute `then`
    /// (*Galvanic Discharge*, *Aether Spike*, *Aether Refinery*, *Die Young*,
    /// *By Invitation Only*, *Expel the Interlopers*, *Choice of Damnations*).
    /// Appended beside [`Self::ChooseNumber`] to preserve replay identities.
    ChooseNumberEx {
        /// Which player chooses (and pays, when `pay_cost` is `Some`).
        chooser: PlayerRel,
        /// Minimum permitted choice, evaluated dynamically at resolution.
        min: Amount,
        /// Maximum permitted choice, evaluated dynamically at resolution and
        /// clamped to affordable resources when `pay_cost` is `Some`.
        max: Amount,
        /// Prompt classification mapped onto `NumberPrompt`.
        prompt: NumberChoiceKind,
        /// Optional variable resource cost paid equal to the chosen number.
        pay_cost: Option<VariablePayKind>,
        /// Follow-up instructions executed once the choice (and payment) succeeds.
        then: &'static [Effect],
    },
    /// Prompt the resolving controller via `Pending::ChooseCards` to select a
    /// legal permanent on the battlefield matching `recipient_filter` (excluding
    /// the permanent `attachment` is currently attached to when
    /// `must_change_recipient` is `true`, and enforcing Aura `Enchant` legality
    /// per `CR 303.4d` and Equipment/Fortification legality per `CR 301.5c` /
    /// `CR 301.6`), attach `attachment` to it (`CR 701.3a–b`), and run
    /// `then_if_moved` only when `attachment` actually became attached to a
    /// different permanent (*Aura Graft*, *Crown of the Ages*, *Breath of Fury*,
    /// *Armed and Armored*). Appended to preserve replay identities.
    MoveAttachment {
        /// Aura, Equipment, or Fortification permanent to attach/move.
        attachment: TargetSpec,
        /// Additional filter candidate host permanents must match.
        recipient_filter: &'static Filter,
        /// When `true`, excludes the permanent `attachment` is already attached to.
        must_change_recipient: bool,
        /// When `true`, offers `min = 0` so the controller may decline to attach.
        optional: bool,
        /// Instructions executed only if `attachment` actually attached (`CR 701.3b`).
        then_if_moved: &'static [Effect],
    },
    /// Search both your library and graveyard for one card, put it where
    /// `find` says, then shuffle (CR 701.23). Immediately after
    /// `SearchLibraryBeforeShuffle`, continues that same library search
    /// (CR 701.23h).
    SearchLibraryAndGraveyard {
        /// What may be found.
        filter: &'static Filter,
        /// Where the card goes.
        find: &'static Find,
    },
    /// Put each card `subject` names onto the battlefield attached to `host`
    /// (*Academy Researchers*, *Retether*, *Zur the Enchanter*, *Armored
    /// Skyhunter*, *Stonehewer Giant*). An Aura enters already attached and
    /// with nothing legal to enchant stays in the zone it was in (CR 303.4f–g);
    /// Equipment and Fortifications enter, then attach to a legal permanent
    /// (CR 301.5c, CR 301.6). `SubjectContext::found` is rebound to the cards
    /// that entered. Appended to preserve replay identities.
    PutOntoBattlefieldAttached {
        /// Card(s) to put onto the battlefield.
        subject: DefinedObjects,
        /// What each enters attached to.
        host: AttachHost,
        /// `true` puts each under its owner's control; `false` under the
        /// resolving ability's controller.
        owner_control: bool,
        /// Whether each enters tapped.
        tapped: bool,
    },
    /// Create `amount` copies of `token` attached to `host` (Role tokens,
    /// Equipment tokens). An Aura token with nothing legal to enchant is not
    /// created (CR 303.4g); an Equipment token enters and then attaches when
    /// it legally can (CR 301.5c). Created tokens are recorded in
    /// `SubjectContext::found`. Appended to preserve replay identities.
    CreateTokenAttached {
        /// The token created.
        token: &'static TokenDef,
        /// How many.
        amount: Amount,
        /// What each enters attached to.
        host: AttachHost,
    },
    /// Put each card `subject` names onto the battlefield attacking (CR 508.4;
    /// *Alesha, Who Smiles at Death*, *Kaalia of the Vast*, *Preeminent
    /// Captain*): its controller chooses the player, planeswalker or battle it
    /// attacks among those the attacking player could attack. Only during
    /// combat of its controller's own turn does it attack (CR 506.3b); it was
    /// never declared as an attacker, so "whenever ~ attacks" does not trigger
    /// and it never counts as having attacked (CR 508.3a, CR 508.4).
    /// `SubjectContext::found` is rebound to the cards that entered. Appended
    /// to preserve replay identities.
    PutOntoBattlefieldAttacking {
        /// Card(s) to put onto the battlefield.
        subject: DefinedObjects,
        /// `true` puts each under its owner's control; `false` under the
        /// resolving ability's controller.
        owner_control: bool,
        /// Whether each enters tapped ("tapped and attacking").
        tapped: bool,
    },
    /// [`Self::ChooseCardEx`] with two constraints on the chosen set: chosen
    /// `at_random` by the engine's seeded generator rather than by a player
    /// (uniform over legal candidates), and/or with `distinct_names` ("cards
    /// with different names", asked one card at a time when eligible cards
    /// share a name). Chosen cards are moved by `movement` and `then` runs
    /// with `SubjectContext::found` and `EventObject` bound to them. Appended
    /// to preserve replay identities.
    ChooseCardConstrained {
        /// Which player makes the choice (or, `at_random`, for whom it is made).
        chooser: PlayerRel,
        /// Zone or `Found` collection from which options are offered.
        zone: ChooseZone,
        /// Eligibility filter evaluated from the resolving controller.
        filter: &'static Filter,
        /// Minimum selection count (`0` for "up to"); ignored `at_random`,
        /// which always chooses as many as it can up to `max`.
        min: u8,
        /// Maximum selection count.
        max: Amount,
        /// Chosen uniformly at random from the game's seeded generator.
        at_random: bool,
        /// No two chosen cards may share a name.
        distinct_names: bool,
        /// Whether chosen card(s) are revealed (CR 701.20a).
        reveal_chosen: bool,
        /// Zone movement applied to each chosen object.
        movement: ChooseMove,
        /// Instructions executed when at least one object was chosen.
        then: &'static [Effect],
    },
    /// Search your library for up to `count` cards matching `filter` with
    /// different names, put them where `find` says, then shuffle (CR 701.23;
    /// *Three Dreams*, *Gifts Ungiven*-style searches). Appended to preserve
    /// replay identities.
    SearchLibraryDistinctNames {
        /// What may be found.
        filter: &'static Filter,
        /// The most cards found, read once as the search begins.
        count: Amount,
        /// Where every found card goes.
        find: &'static Find,
    },
    /// The resolving controller chooses up to `max` Auras, Equipment or
    /// Fortifications on the battlefield matching `filter` that can legally
    /// become attached to `to` and attaches them to it (CR 701.3a–b; *Nahiri,
    /// the Lithomancer*: "you may attach an Equipment you control to it";
    /// *Balan*-likes). Not targeting (CR 115.1). `optional` lets the player
    /// choose none; otherwise as many as possible up to `max` are chosen.
    /// Appended to preserve replay identities.
    AttachChosen {
        /// Attachments that may be chosen.
        filter: &'static Filter,
        /// The object or player they are attached to.
        to: TargetSpec,
        /// The most attachments chosen.
        max: Amount,
        /// Whether choosing none is allowed ("you may attach").
        optional: bool,
    },
    /// Each card `cards` names that is in its owner's hand is discarded by
    /// that player (CR 701.9a): "discard the revealed cards", "discard that
    /// card", a found or remembered card. A card no longer in a hand is not
    /// discarded. Appended to preserve replay identities.
    DiscardDefined {
        /// The card(s) to discard.
        cards: DefinedObjects,
    },
    /// "Put a counter of each kind on [this] on [target]" (`PutCounter` with
    /// `EachFromSource`): for each kind of counter on the resolving source,
    /// one counter of that kind on each object `target` names. Nothing is
    /// removed from the source. All kinds go onto one object in a single
    /// placement event, so counter replacements modify it (CR 122.6,
    /// CR 614.16). A source that has left uses its last known counters
    /// (CR 608.2h). Appended to preserve replay identities.
    PutEachCounterKindFromSource {
        /// Recipient object(s).
        target: TargetSpec,
    },
    /// Run `first`, remember the objects it actually affected, then run
    /// `then` with them remembered (`CR 608.2c`: later instructions refer to
    /// what earlier ones did; `CR 608.2h`: as those objects last existed).
    ///
    /// A filtered `PeekAndReveal` binds the picked cards, even when they
    /// stay on top. A lone `LookAtTopFind` binds only the card taken.
    /// An explicitly empty pick remembers nothing. Otherwise the journal supplies moves and
    /// creations, then, if empty, reveals, control changes, damage recipients,
    /// taps or counter increases, in that order. A pure damage or destruction
    /// instruction counts only its own result (CR 614.6). Each object is
    /// remembered as the incarnation it became (`CR 400.7`) with frozen
    /// last-known characteristics: controller, owner, mana value, power,
    /// toughness, card types and name as it last existed before it moved.
    ///
    /// `then` reads them through [`Filter::IsRemembered`],
    /// [`Filter::NotRemembered`], [`Filter::SharesCardTypeWithRemembered`],
    /// [`Filter::SharesNameWithRemembered`], [`PlayerRel::RememberedController`]
    /// and [`Amount::RememberedCount`] and its siblings. The memory is scoped:
    /// a capture nested in `then` remembers its own objects and the outer ones
    /// come back after it, and nothing is remembered once `then` is done.
    /// Either list may suspend on a choice. Appended to preserve replay
    /// identities.
    CaptureAffected {
        /// The instructions whose affected objects are remembered.
        first: &'static [Effect],
        /// The instructions that read what `first` affected.
        then: &'static [Effect],
    },
    /// Execute `effects` sequentially once for each object remembered by the
    /// innermost enclosing [`Self::CaptureAffected`] that matches `filter`
    /// (against its live incarnation when still current per `CR 400.7`, or
    /// against its frozen `CR 608.2h` LKI snapshot when it has moved on or
    /// ceased to exist), binding [`TargetSpec::EventObject`],
    /// [`PlayerRel::EventPlayer`], and LKI event stats on each pass, supporting
    /// suspended `Pending` choices and nested loops, and restoring outer event
    /// bindings afterward. Appended to preserve replay identities.
    ForEachRemembered {
        /// Filter each remembered object must satisfy.
        filter: &'static Filter,
        /// Instructions executed sequentially for each matching remembered object.
        effects: &'static [Effect],
    },
    /// Execute `effects` with `res.targets` and `res.target_players` bound to
    /// the deduplicated union of surviving legal targets across all target
    /// groups (`First`, `Second`, and `Third`, `CR 608.2b`), restoring outer
    /// target bindings afterward ("those creatures gain vigilance until end of
    /// turn", "untap those permanents"). Suspension-safe across `Pending`
    /// choices. Appended to preserve replay identities.
    WithAllTargets(&'static [Effect]),
    /// Untap every tapped matching permanent and tap every untapped one as a
    /// single simultaneous effect. The matching objects and their old tapped
    /// states are captured once, so nothing newly untapped is tapped again.
    /// Nothing is targeted (CR 115.1a, 701.26a–b). Appended to preserve replay
    /// identities.
    ToggleTapAll {
        /// What.
        filter: &'static Filter,
    },
    /// The first target deals damage to its own controller (Backlash). The
    /// target is the damage source, so its characteristics and lifelink apply
    /// (CR 120.3), rather than those of the spell or ability carrying this
    /// effect. An illegal or departed target deals nothing (CR 608.2b).
    /// Appended to preserve replay identities.
    TargetDealsDamageToController {
        /// How much; `Amount::TargetPower` reads the dealing target's power.
        amount: Amount,
    },
    /// Offer a life price in APNAP order; the first payment prevents the effects.
    /// Appended to preserve replay identities.
    AnyPlayerMayPayLifeOr {
        /// Full life price offered independently to each player who can pay it.
        life: u32,
        /// Consequence if nobody pays.
        effects: &'static [Effect],
    },
    /// Each player keeps one controlled permanent for each of `filters`, then
    /// sacrifices the unchosen permanents matching `rest`. A permanent may
    /// satisfy more than one filter. Appended to preserve replay identities.
    KeepOneOfEachAndSacrificeRestMatching {
        /// The kinds to keep, in the order the choices are made.
        filters: &'static [&'static Filter],
        /// The permanents in each player's keep-or-sacrifice set.
        rest: &'static Filter,
    },
    /// Deal damage that prevention effects cannot prevent, while leaving
    /// redirection and other replacement effects applicable (CR 615.12).
    /// Appended to preserve replay identities.
    DealDamageWithoutPrevention {
        /// Damage amount.
        amount: Amount,
        /// Initial damage recipients.
        target: TargetSpec,
    },
    /// Exchange control of the resolving source and the first target
    /// indefinitely (CR 701.12a–b). Both permanents must still be on the
    /// battlefield under different controllers; otherwise nothing changes.
    /// Appended to preserve replay identities.
    ExchangeControlOfSourceAndTarget,
    /// Prevent all damage from a chosen source this turn; its controller gains
    /// the prevented amount only when the source also matches a second filter
    /// at the moment damage would be dealt (CR 609.7, CR 615.5).
    /// Appended to preserve replay identities.
    PreventFromChosenSourceWithLifeCondition {
        /// Protected recipient(s), or `None` for any recipient.
        target: Option<TargetSpec>,
        /// Eligibility and damage-time source filter (CR 609.7a–b).
        sources: &'static Filter,
        /// Additional source criterion for gaining the prevented amount as life.
        gain_life_sources: &'static Filter,
    },
    /// Destroy the permanent whose ability an earlier counter effect in this
    /// resolution actually countered. A spell, an uncounterable ability, an
    /// ability whose source left the battlefield, and a nonpermanent source
    /// remember nothing this instruction can destroy (`CR 701.6`, `CR 701.7`).
    /// Appended to preserve replay identities.
    DestroyCounteredAbilitySource,
    /// Reveal up to `count` cards from the top of a library, move every card
    /// bearing this resolution's chosen name to `matched`, and move the rest
    /// to `otherwise`. The whole group is revealed before anything moves.
    /// Appended to preserve replay identities.
    RevealTopAllNamed {
        /// Library inspected and recipient of matching cards destined for hand.
        player: PlayerRel,
        /// Maximum number of cards revealed.
        count: u8,
        /// Destination of every card with the chosen name.
        matched: SearchDest,
        /// Destination of every other revealed card.
        otherwise: SearchDest,
    },
    /// The triggering event's (or watched delayed trigger's) object deals
    /// `amount` noncombat damage simultaneously to each battlefield permanent
    /// matching `filter` (excluding the event object itself when
    /// `exclude_event_object` is `true`) and to each player named by `players`,
    /// reading last-known characteristics (`event_object_identity`) when the
    /// event object has already left the battlefield (`CR 120.2b`, `CR 603.7`,
    /// `CR 608.2h`: *Arcbond*). Appended to preserve replay identities.
    EventObjectDealsDamageEach {
        /// Damage dealt to each recipient.
        amount: Amount,
        /// Battlefield permanents dealt damage.
        filter: &'static Filter,
        /// Players also dealt damage in the same simultaneous event, if any.
        players: Option<PlayerRel>,
        /// Exclude `res.event_object` from `filter` recipients ("each other …").
        exclude_event_object: bool,
    },
    /// Deterministically chooses one still-in-game player at random from
    /// `among` using `state.rng` and binds them as `PlayerRel::Chosen` for the
    /// remainder of the resolution (`CR 101.4`: *Ruhan of the Fomori*,
    /// *Knight Rampager*, *Raving Dead*). Appended to preserve replay
    /// identities.
    ChoosePlayerAtRandom {
        /// Candidate player relation relative to the controller.
        among: PlayerRel,
    },
    /// Each player matching `who` (in APNAP order, `CR 101.4`) chooses a
    /// permanent they control matching `filter` (if any) and puts `count`
    /// counters of `kind` on it (`CR 122.1`, `CR 608.2d`; Blight N: *Chaos
    /// Spewer*, *Dose of Dawnglow*, *High Perfect Morcant*, *Shadow Urchin*,
    /// *Sinister Gnarlbark*). Appended to preserve replay identities.
    PutCountersOnChosenControlled {
        /// Player(s) choosing one of their matching permanents.
        who: PlayerRel,
        /// Filter evaluated on permanents controlled by each choosing player.
        filter: &'static Filter,
        /// Counter kind placed on the chosen permanent.
        kind: CounterKind,
        /// Number of counters placed on the chosen permanent.
        count: Amount,
    },
    /// Keyword action `learn` (`CR 701.46a–b`, `CR 903.11`: *Enthusiastic Study*,
    /// *Eyetwitch*, *Professor of Symbology*, *Pop Quiz*, *Divide by Zero*): you
    /// may reveal a Lesson card you own from outside the game and put it into
    /// your hand, or discard a card to draw a card. Appended to preserve replay
    /// identities.
    Learn,
    /// Empower Jace N (`CR 701.71a`) with a dynamic [`Amount`]: if you don't
    /// control a Jace planeswalker token, first create `token`; then choose a
    /// Jace planeswalker token you control and put `amount` loyalty counters on
    /// it (*Protege's Awakening*, *Repurposed Enforcer*, *Overwrite the
    /// Multiverse*, *Violent Echoes*). Appended to preserve replay identities.
    Empower {
        /// Predefined blue Jace planeswalker token created when none is controlled.
        token: &'static TokenDef,
        /// Number of loyalty counters placed on the chosen controlled Jace token.
        amount: Amount,
    },
    /// Put the same number of each kind of counter held by `donor` (live if on
    /// the battlefield, or its last-known battlefield counters per `CR 122.8`
    /// and `CR 608.2h`) onto `target` (*The Ozolith*, *Star Pupil*, *Iron
    /// Apprentice*, *Resourceful Defense*, *Denry Klin, Editor in Chief*,
    /// *Zack Fair*). Appended to preserve replay identities.
    PutAllCountersFrom {
        /// Object (or LKI) whose counters are read.
        donor: CounterDonor,
        /// Recipient permanent(s) receiving those counters.
        target: TargetSpec,
    },
    /// Put the same number of each kind of counter held by `donor` (live or
    /// LKI, `CR 122.8`) onto each surviving battlefield token in
    /// `SubjectContext::found` created earlier in this resolution (*Ambitious
    /// Augmenter*). Appended to preserve replay identities.
    PutAllCountersFromIntoFound {
        /// Object (or LKI) whose counters are read.
        donor: CounterDonor,
    },
    /// Choose between `min` and `max` battlefield permanents matching `filter`
    /// with pairwise different projected powers (`CR 208.3`, asked one at a
    /// time when duplicate powers exist among eligible permanents), then run
    /// `then` with `SubjectContext::found` and `EventObject` bound to the
    /// chosen permanents (*Sigarda's Vanguard*, *Sigardian Zealot*). Appended
    /// to preserve replay identities.
    ChooseDistinctPowersOnBattlefield {
        /// Player making the choice.
        chooser: PlayerRel,
        /// Battlefield eligibility filter evaluated from the resolving controller.
        filter: &'static Filter,
        /// Minimum permanents required (clamped to distinct powers available).
        min: u8,
        /// Maximum permanents allowed.
        max: Amount,
        /// Follow-up instructions run over the chosen permanents.
        then: &'static [Effect],
    },
    /// Doubles the power and/or toughness of each permanent named by `subject`
    /// until `duration`, optionally granting `keywords` on the same timestamp
    /// (`CR 701.10b–c`, `CR 611.2c`; *Unnatural Growth*, *Zopandrel, Hunger
    /// Dominus*, *God-Eternal Rhonas*, *Tifa Lockhart*, *Grunn, the Lonely
    /// King*, *Junk Jet*, *Wolverine, Claws Out*).
    ///
    /// Per `CR 701.10b–c`, each affected permanent gets `+X/+0` (and/or `+0/+Y`)
    /// where `X` (`Y`) is that individual permanent's projected power
    /// (toughness) as the effect resolves, preserving signed direction when
    /// negative. Appended to preserve replay identities.
    DoublePT {
        /// Permanent(s) whose power and/or toughness are doubled.
        subject: DoublePtSubject,
        /// Whether to double power (`CR 701.10b`).
        double_power: bool,
        /// Whether to double toughness (`CR 701.10c`).
        double_toughness: bool,
        /// Keywords granted alongside the doubling on the same timestamp.
        keywords: KeywordSet,
        /// Lifetime of the registered continuous effect(s).
        duration: crate::static_ability::Duration,
    },
    /// Choose one of the five basic land types (Plains, Island, Swamp, Mountain, Forest).
    ChooseBasicLandType,
    /// Affected permanents become the basic land type chosen by `ChooseBasicLandType`.
    BecomeChosenBasicLandType {
        /// Which permanents gain the chosen basic land type (`TargetSpec::ThisObject`, targeted `res.targets`, or untargeted `TargetSpec::Object(filter)`).
        target: TargetSpec,
        /// Lifetime of the type-changing effect.
        duration: crate::static_ability::Duration,
    },
    /// Any player (in APNAP order) may pay `mana`; runs `effects` if paid (`on_payment == true`) or not paid (`on_payment == false`).
    AnyPlayerMayPayManaAmount {
        /// Mana cost any player may pay.
        mana: Amount,
        /// Whether `effects` runs when paid (`true`) or when no player pays (`false`).
        on_payment: bool,
        /// Effects to execute when the condition holds.
        effects: &'static [Effect],
    },
    /// Any player (in APNAP order) may pay `cost`; runs `effects` if paid (`on_payment == true`) or not paid (`on_payment == false`).
    AnyPlayerMayPayCost {
        /// Non-mana cost any player may pay (e.g. sacrifice, exile from graveyard, take damage).
        cost: AnyPlayerCost,
        /// Whether `effects` runs when paid (`true`) or when no player pays (`false`).
        on_payment: bool,
        /// Effects to execute when the condition holds.
        effects: &'static [Effect],
    },
    /// Counter the spell or ability that caused this trigger (`Rider::EventAbility` or `res.event_object`).
    CounterEventSpellOrAbility,
    /// Counter target spell matching stack/target, putting it into `dest` instead of its owner's graveyard.
    CounterTargetSpellTo(CounterDestination),
    /// Counter every spell or ability on the stack matching `scope` and `filter` (CR 701.5a).
    CounterAll {
        /// Whether to counter spells, abilities, or both.
        scope: CounterScope,
        /// Stack filter selecting spells/abilities to counter.
        filter: &'static Filter,
    },
    /// Register a delayed triggered ability at the start of the controller's next main phase adding X mana of any one color (where X is `TargetCmc`).
    DelayedManaAnyColorAtNextMain,
    /// Put the resolving source spell on the bottom of its owner's library (instead of the graveyard).
    PutSourceOnBottomOfLibrary,
    /// Destroy target permanent and all other permanents with the same name as it matching `filter`.
    DestroyTargetAndSameName {
        /// Filter applied to permanents sharing the target's name (and the target itself).
        filter: &'static Filter,
    },
    /// Destroy all permanents matching `filter` attached to the target permanent, optionally destroying the target as well.
    DestroyAllAttachedToTarget {
        /// Filter selecting attached permanents to destroy.
        filter: &'static Filter,
        /// Whether to also destroy the target permanent itself.
        destroy_target: bool,
    },
    /// Gain control of every permanent matching `filter` that is currently or was last-known attached to the target permanent.
    GainControlLtbAttached {
        /// Filter selecting attached permanents to gain control of.
        filter: &'static Filter,
        /// Lifetime of the control-changing effect.
        duration: crate::static_ability::Duration,
    },
    /// Make matching/targeted attacking creature(s) become blocked (CR 509.1h).
    BecomesBlocked(TargetSpec),
    /// Demonstrate (`CR 702.148a`): when you cast this spell, you may copy it;
    /// if you do, choose an opponent to also copy it (permanent copies become
    /// tokens). Appended to preserve replay identities.
    Demonstrate,
    /// Ripple `N` (`CR 702.63a`): when you cast this spell, you may reveal the
    /// top `N` cards of your library; you may cast any number of cards with the
    /// same name as this spell from among them without paying their mana costs,
    /// then put the rest on the bottom in a random order. Appended to preserve
    /// replay identities.
    Ripple(u8),
    /// If a target was chosen (`res.targets` non-empty), its controller may pay
    /// `{E}` equal to that target's mana value; only a successful payment runs
    /// `then` (*Jolted Awake*, `CR 608.2d`). Appended to preserve replay
    /// identities.
    MayPayEnergyEqualToTargetCmcThen {
        /// Instructions run when energy equal to the target's mana value is paid.
        then: &'static [Effect],
    },
    /// Return every surviving object remembered by the enclosing delayed
    /// trigger (`PendingTrigger::related_objects`) from the graveyard to the
    /// battlefield (`CR 603.7a`, `CR 400.7`; *Rescue from the Underworld*).
    /// Appended to preserve replay identities.
    ReturnDelayedObjectsToBattlefield {
        /// When `true`, return under owner's control; otherwise under controller's.
        owner_control: bool,
    },
    /// Watch the first targeted graveyard card for the rest of the turn; when
    /// you cast that exact card (`CR 400.7`), the resolving ability's source
    /// permanent gains all activated abilities of that card until `duration`
    /// (*Havengul Lich*). Appended to preserve replay identities.
    GrantActivatedAbilitiesWhenTargetCast {
        /// Duration of the stolen-abilities grant once the cast triggers.
        duration: crate::static_ability::Duration,
    },
    /// A player may waterbend `{mana}` (`CR 701.67a`); if they don't, run
    /// `effect` (*Waterbending Lesson*, *Ward—Waterbend {4}*).
    /// Appended to preserve replay identities.
    PlayerMayWaterbendOr {
        /// Who decides.
        player: PlayerRel,
        /// Generic waterbend mana to pay, evaluated when resolving.
        mana: Amount,
        /// Consequence when they don't waterbend `{mana}`.
        effect: &'static Effect,
    },
    /// Execute `effects` sequentially once for each living player matching
    /// `players` in APNAP order, binding [`PlayerRel::EventPlayer`] on each pass.
    ForEachPlayer {
        /// Players to iterate over.
        players: PlayerRel,
        /// Instructions run for each player.
        effects: &'static [Effect],
    },
    /// A player may pay one of several single-part costs; if they decline or
    /// can pay none, execute `otherwise`.
    PlayerMayPayOneOfCostsOr {
        /// Player making the choice and paying.
        player: PlayerRel,
        /// Candidate non-mana costs.
        costs: &'static [crate::CostPart],
        /// Effects executed if no listed cost is paid.
        otherwise: &'static [Effect],
    },
    /// Ask each player matching `players` to pick a mode (`0..branches.len()`),
    /// optionally secretly (`Prisoner's Dilemma`), then apply `aggregate`.
    PlayersChooseMode(MultiPlayerChoice),
    /// Snapshot all currently existing objects matching `filter` as remembered
    /// objects (CR 400.7 / CR 608.2h) while executing `then`.
    CaptureMatching {
        /// Filter evaluated at capture time.
        filter: &'static Filter,
        /// Instructions executed with those objects remembered.
        then: &'static [Effect],
    },
    /// Snapshot the resolving instruction's `targets` as remembered objects
    /// while executing `then` (*Torment of Venom*, *Unforge*).
    RememberTargetsThen {
        /// Instructions executed with targets remembered.
        then: &'static [Effect],
    },
    /// Exile all cards in `who`'s hand (*Wheel of Potential*).
    ExileHand {
        /// Player(s) whose hand is exiled.
        who: PlayerRel,
    },
    /// Grant `permission` to every currently remembered exiled card matching `filter`
    /// (*Wheel of Potential*).
    GrantRememberedExilePermission {
        /// Filter evaluated against each remembered exiled card.
        filter: &'static Filter,
        /// Exile play/cast permission granted.
        permission: crate::ExilePermission,
    },
    /// Each player discards a card in APNAP order; each opponent whose discarded card
    /// shares a card type with the card you discarded loses `damage` life (*Creeping Dread*).
    CreepingDread {
        /// Life lost by each qualifying opponent.
        damage: u16,
    },
    /// Exile the enchanted creature and all Auras attached to it; at the beginning of
    /// the next end step, return that card and if you do return those Auras attached to it
    /// (*Flickerform*).
    Flickerform,
    /// Internal delayed-trigger resolution body for [`Self::Flickerform`].
    FlickerformReturnFromRelated,
    /// Look at the top two cards of your graveyard; `chooser` chooses one of them to
    /// exile and puts the other into your hand (*Phyrexian Grimoire*).
    PhyrexianGrimoire {
        /// Opponent choosing which card is exiled.
        chooser: PlayerRel,
    },
    /// Exile the top card of your library; you may put it into your hand unless it shares
    /// a name with another card exiled this way; repeat until put into hand, duplicate
    /// name, or empty library (*Tainted Pact*).
    TaintedPact,
    /// Search your library for a card matching `filter` that can legally attach to
    /// `EventObject`, put it onto the battlefield attached to it, then shuffle
    /// (*Sovereigns of Lost Alara*).
    SearchLibraryAttachedToEvent {
        /// Filter on candidate cards (in addition to `can_attach`).
        filter: &'static Filter,
        /// Whether the player may fail to find / decline.
        optional: bool,
    },
    /// Immediate damage-rider op: put `amount` counters of `kind` on the
    /// object that would have been dealt damage (*Vigor*, *Soul-Scar Mage*).
    /// Appended to preserve replay identities.
    AddCounterDamagedObject {
        /// Counter kind placed on the damaged object.
        kind: CounterKind,
        /// Number of counters (typically `Amount::ThisWay(ThisWay::DamagePrevented)`).
        amount: Amount,
    },
    /// Immediate damage-rider op: the owner of the creature that would have
    /// been dealt damage shuffles it into their library (*Weeping Angel*).
    /// Appended to preserve replay identities.
    ShuffleDamagedObjectIntoLibrary,
    /// Immediate damage-rider op: deal `amount` damage from the prevention
    /// source to the damaging creature (`creature_source_takes_damage: true`,
    /// *Comeuppance*) or otherwise to the damaging source's controller
    /// (*Deflecting Palm*, *New Way Forward*, *Comeuppance* noncreature branch).
    /// Appended to preserve replay identities.
    DealDamageToEventSourceOrController {
        /// Damage dealt (typically `Amount::ThisWay(ThisWay::DamagePrevented)`).
        amount: Amount,
        /// When `true` and the damaging source is a creature on the
        /// battlefield, deal the damage to that creature instead of its controller.
        creature_source_takes_damage: bool,
    },
    /// Redirect the next `amount` damage that would be dealt to `from` this
    /// turn [from a chosen source matching `choose_source`] to `to` instead
    /// (*Outrider en-Kor*, *Carom*, *Ward of Piety*, *Razia, Boros Archangel*,
    /// *Harm's Way*; `CR 614.9`, `CR 615.7`). Appended to preserve replay
    /// identities.
    RedirectNextDamageTo {
        /// Recipient(s) whose damage is redirected.
        from: TargetSpec,
        /// Optional source filter chosen on resolution (*Harm's Way*).
        choose_source: Option<&'static Filter>,
        /// Finite amount of damage redirected before the shield expires.
        amount: Amount,
        /// Destination permanent or player (`TargetSpec::AnyTarget`, etc.).
        to: TargetSpec,
    },
    /// "The next time a source of your choice matching `sources` would deal
    /// [combat] damage to `target` this turn, prevent that damage" and
    /// immediately run `then` with `ThisWay::DamagePrevented` bound
    /// (*Deflecting Palm*, *New Way Forward*; `CR 609.7`, `CR 615.5`, `CR 615.8`).
    /// Appended to preserve replay identities.
    PreventNextFromChosenSourceWithThen {
        /// Protected recipient(s).
        target: TargetSpec,
        /// Source filter offered to the controller on resolution.
        sources: &'static Filter,
        /// Restrict to combat damage only.
        combat_only: bool,
        /// Immediate follow-up rider(s) executed when damage is prevented.
        then: DamageRider,
    },
    /// Change the face or orientation state of one or more objects
    /// (CR 701.27 Transform, CR 708 Turn face down/up, CR 710 Flip).
    /// Appended to preserve replay identities.
    SetState {
        /// Which object(s) to act on.
        subject: StateSubject,
        /// Transition to perform on each object.
        transition: StateTransition,
        /// Continuation run with failed object(s) in `found` when turning an object
        /// fails (e.g. CR 701.40g instant/sorcery cannot turn face up: *Etrata*).
        if_cant: &'static [Effect],
    },
    /// Extended meld instruction (CR 701.42a): supports non-creature partner types
    /// (Artifact for *Urza*, Land for *Titania*), attacking requirement (*Mishra*),
    /// and entering tapped and/or attacking. Appended to preserve replay identities.
    MeldPair {
        /// Physical front-face name of the card carrying the meld ability.
        source_name: &'static str,
        /// Exact English name of the meld partner permanent.
        partner_name: &'static str,
        /// Card type(s) required on the partner permanent (`CREATURE`, `ARTIFACT`, `LAND`).
        partner_types: TypeSet,
        /// Whether both source and partner must currently be attacking (*Mishra*).
        require_attacking: bool,
        /// Whether the melded permanent enters tapped.
        enters_tapped: bool,
        /// Whether the melded permanent enters attacking.
        enters_attacking: bool,
        /// The melded back-face characteristics and abilities.
        melded: &'static TokenDef,
    },
    /// Transform the source permanent into an Aura enchantment with `enchant`,
    /// optionally losing the resolving ability, attach it to `target`, and
    /// optionally grant its activator a priority special action (`CR 116.2a`)
    /// to pay `revert_cost` and end these continuous effects (Licids, animate-into-Aura).
    /// Appended to preserve replay identities.
    BecomeAura {
        /// Host to attach the newly animated Aura to.
        target: TargetSpec,
        /// `Enchant <quality>` ability granted in Layer 6 (`CR 702.5a`).
        enchant: TargetSpec,
        /// When `true`, suppresses only the resolving printed ability (`CR 113.10`).
        lose_this_ability: bool,
        /// Optional special-action mana cost for the activator to end the effect.
        revert_cost: Option<ManaCost>,
    },
    /// Lock dynamic Layer 7b power and/or toughness on `subject` (`CR 608.2h`,
    /// `CR 613.4b`), supporting `ThisObject` even on targeted abilities
    /// (*Halfdane*, *Riptide Mangler*, *Sentinel*, *Sworn Defender*), single-sided
    /// P or T (*Arni Brokenbrow*), signed offsets, and `EventObject` / targets.
    /// Appended to preserve replay identities.
    SetDynamicPT {
        /// Subject permanent(s) whose base power and/or toughness are set.
        subject: TargetSpec,
        /// New base power amount (`None` leaves base power unchanged).
        power: Option<Amount>,
        /// New base toughness amount (`None` leaves base toughness unchanged).
        toughness: Option<Amount>,
        /// Signed offset added to evaluated `power` (e.g. `-1` for *Sworn Defender*).
        power_offset: i16,
        /// Signed offset added to evaluated `toughness` (e.g. `+1` for *Sentinel*).
        toughness_offset: i16,
        /// Lifetime of the Layer 7b continuous effect.
        duration: crate::Duration,
    },
    /// Unattach the permanent(s) named by `target` from whatever permanent or
    /// player they are attached to (`CR 701.3d`; *Ogre Geargrabber*, *Unexpected
    /// Request*). Appended to preserve replay identities.
    Unattach {
        /// Attachment(s) to unattach.
        target: TargetSpec,
    },
    /// Attach permanent(s) named by `object` (including `EventObject` or
    /// multi-target `Object(...)`) to the permanent or player named by `to`
    /// (`CR 701.3a-b`; *Hammer of Nazahn*, *Sigarda's Aid*, *Kemba, Kha Enduring*,
    /// *Super-Soldier Serum*, *Archnemesis*, *Ogre Geargrabber*). Appended to
    /// preserve replay identities.
    AttachObject {
        /// Attachment permanent(s) to attach.
        object: TargetSpec,
        /// Recipient permanent or player.
        to: TargetSpec,
        /// Whether the controller may decline to attach (`YesNoPrompt::MayDo`).
        optional: bool,
    },
    /// Choose a recipient permanent matching `recipient_filter` (evaluated with
    /// `from` as `reference`) and move every battlefield attachment matching
    /// `attachments` currently attached to `from` that can legally attach to
    /// the chosen recipient, leaving illegal ones attached to `from` (*Glamer
    /// Spinners*, `CR 701.3b`, `CR 613.7m`). Appended to preserve replay identities.
    MoveAllAttachments {
        /// Which attachments currently attached to `from` to move (e.g. `&Filter::AURA`).
        attachments: &'static Filter,
        /// Current host permanent whose attachments are moved.
        from: TargetSpec,
        /// Filter candidate new hosts must match (with `reference = from`).
        recipient_filter: &'static Filter,
        /// When `true`, excludes `from` itself from recipient options.
        must_change_recipient: bool,
        /// When `true`, the controller may choose no new host.
        optional: bool,
    },
    /// Attach all battlefield permanents matching `filter` that are currently
    /// attached to `of` — or were attached to `of` as it last existed on the
    /// battlefield (`ltb_attachments`, `CR 603.10a`) — to `to` (*Rhuk, Hexgold
    /// Nabber*). Appended to preserve replay identities.
    AttachLtbAttachments {
        /// Permanent whose current or last-known attachments are gathered.
        of: TargetSpec,
        /// Filter matched against candidate attachments (e.g. `&Filter::EQUIPMENT`).
        filter: &'static Filter,
        /// New host to attach them to.
        to: TargetSpec,
        /// Whether the controller may decline to attach (`YesNoPrompt::MayDo`).
        optional: bool,
    },
    /// Like [`Self::AttachChosen`], but tracks which chosen attachment(s)
    /// actually changed attachment to `to` (`CR 701.3b`), binds `EventObject` /
    /// `found` to them, and executes `then_if_attached` only if at least one
    /// actually attached (*Unexpected Request*, *Magitek Scythe*). Appended to
    /// preserve replay identities.
    AttachChosenThen {
        /// Attachments that may be chosen.
        filter: &'static Filter,
        /// The object or player they are attached to.
        to: TargetSpec,
        /// Maximum number of attachments chosen.
        max: Amount,
        /// Whether choosing none is allowed.
        optional: bool,
        /// Instructions executed only if at least one attachment actually attached.
        then_if_attached: &'static [Effect],
    },
    /// Have `chooser` choose a legal permanent recipient matching
    /// `recipient_filter` for `attachment` (which may be a `TargetSpec` or
    /// `AttachmentSource::GrantedSource`), attach it, and execute `then_if_moved`
    /// if it actually moved (*Steam Vines*, *Kudzu*, *Nettlevine Blight*,
    /// *Aura Graft*). Appended to preserve replay identities.
    RelocateAttachment {
        /// Which attachment permanent to move.
        attachment: AttachmentSource,
        /// Player who chooses the new recipient.
        chooser: PlayerRel,
        /// Additional filter candidate recipients must match.
        recipient_filter: &'static Filter,
        /// When `true`, excludes the current host permanent.
        must_change_recipient: bool,
        /// When `true`, `chooser` may decline (`min = 0`).
        optional: bool,
        /// Instructions executed only if the attachment actually moved (`CR 701.3b`).
        then_if_moved: &'static [Effect],
    },
    /// Choose a player satisfying `filter` (chosen by `chooser`, or uniformly at
    /// random when `random` is `true`), optionally recording that player in
    /// resolution player-memory (`remember`), then execute `then` with
    /// `PlayerRel::Chosen` bound — or execute `if_none` when no legal candidate
    /// exists (`CR 608.2d`; *Boreas Charger*, *Gluntch, the Bestower*, *The
    /// Master, Gallifrey's End*, *Your Inescapable Doom*, *Territorial
    /// Hellkite*). Appended to preserve replay identities.
    ChoosePlayerEx {
        /// Player making the choice (ignored when `random` is `true`).
        chooser: PlayerRel,
        /// Candidate player filter evaluated at resolution.
        filter: PlayerFilter,
        /// When `true`, pick uniformly at random from candidates using `state.rng`.
        random: bool,
        /// When `true`, record the chosen player in resolution player-memory so
        /// subsequent [`PlayerFilter::NotYetRemembered`] steps exclude them.
        remember: bool,
        /// Instructions executed when zero candidates satisfy `filter`.
        if_none: &'static [Effect],
        /// Instructions executed when a player is chosen (`PlayerRel::Chosen` bound).
        then: &'static [Effect],
    },
    /// Choose a number in `min..=max` uniformly at random using `state.rng`,
    /// bind [`Amount::ResolutionChosenNumber`], and run `then` (*Hapato's Might*,
    /// *Murgish Cemetery*, *Saji's Torrent*, *Tibalt's Trickery*). Appended
    /// to preserve replay identities.
    ChooseNumberAtRandom {
        /// Inclusive minimum bound.
        min: Amount,
        /// Inclusive maximum bound.
        max: Amount,
        /// Instructions executed with `Amount::ResolutionChosenNumber` bound.
        then: &'static [Effect],
    },
    /// Simultaneous secret numeric choice among `players` (`CR 101.4`,
    /// `CR 107.1`; *Wheel of Misfortune*, *Goblin Game*, *Menacing Ogre*,
    /// *Expert-Level Safe*). Choices are collected in APNAP order without
    /// exposing earlier answers, then revealed simultaneously and dispatched to
    /// the configured outcome branches. Appended to preserve replay identities.
    SecretChooseNumbers(SecretNumberChoice),
    /// Secretly choose a number in `min..=max` (optionally excluding numbers
    /// already recorded on the source permanent), then have a player matching
    /// `guesser` guess a number in `min..=max`; run `on_correct` on a match or
    /// `on_wrong` otherwise with `PlayerRel::Chosen` = guesser and
    /// `Amount::ResolutionChosenNumber` = guessed number (*The Toymaker's
    /// Trap*). Appended to preserve replay identities.
    SecretNumberGuess {
        /// Inclusive lower bound.
        min: u8,
        /// Inclusive upper bound.
        max: u8,
        /// When `true`, record each chosen secret number on the source permanent
        /// and exclude already-used numbers; if none remain, do nothing.
        track_used_on_source: bool,
        /// Opponent/player domain that chooses the guess (chosen by controller
        /// if multiple opponents exist).
        guesser: PlayerRel,
        /// Instructions run when the guess matches the secret number.
        on_correct: &'static [Effect],
        /// Instructions run when the guess does not match.
        on_wrong: &'static [Effect],
    },
    /// Add the current [`Amount::ResolutionChosenNumber`] to the current
    /// resolution's running accumulator readable via
    /// [`Amount::ResolutionAccumulatedNumber`] (Join forces). Appended to
    /// preserve replay identities.
    AccumulateChosenNumber,
    /// Starting with the resolving controller, each living player in turn order
    /// may pay any amount (`0..=max_per_player`) of `kind`; repeat full passes
    /// until an entire pass sees zero payments, then run `then_per_player` once
    /// per player in turn order starting with controller with
    /// `PlayerRel::EventPlayer` = that player and
    /// `Amount::ResolutionChosenNumber` = that player's total paid (*Plague of
    /// Vermin*). Appended to preserve replay identities.
    RepeatEachPlayerPayUntilNone {
        /// Variable resource paid on each turn of the loop.
        kind: VariablePayKind,
        /// Maximum payable on each choice (clamped to affordable resources).
        max_per_player: Amount,
        /// Instructions executed once per player after payments finish.
        then_per_player: &'static [Effect],
    },
    /// Add mana to each player matching `who` (e.g. `PlayerRel::Chosen` for
    /// *Spectral Searchlight* and *Stadium Vendors*), letting each recipient
    /// choose the color(s) when `source` requires a color choice. Appended to
    /// preserve replay identities.
    AddManaChoiceFor {
        /// Recipient player(s), relative to the resolving controller.
        who: PlayerRel,
        /// Which color(s) of mana are produced.
        source: ManaSource,
        /// How much mana is added.
        amount: Amount,
        /// How multi-color amounts are distributed.
        distribution: ManaDistribution,
        /// Optional spending restriction/rider on the produced mana.
        restriction: Option<ManaRestriction>,
    },
    /// Multiply the number of counters of `kind` (or each counter kind present
    /// when `kind` is `None`) on `subject` by `factor` (`CR 701.9e`: places
    /// `(factor - 1) * count` counters through replacement effects). Appended
    /// to preserve replay identities.
    MultiplyCounters {
        /// Permanent(s) or player(s) whose counters are multiplied.
        subject: CounterSubject,
        /// Specific counter kind, or `None` for each kind present.
        kind: Option<CounterKind>,
        /// Multiplier (`2` to double).
        factor: u16,
    },
    /// Move counters from `from` onto `to` (`CR 122.5`), supporting fixed
    /// counts, all counters, any number of counters, one of each kind not on
    /// destination (*Goldberry*), filtered sources (*Slippery Bogbonder*,
    /// *Aetherborn Marauder*, *Spike Cannibal*), and distribution among
    /// filtered destinations (*Forgotten Ancient*). Appended to preserve replay
    /// identities.
    MoveCounters {
        /// Source object(s) losing counters.
        from: MoveCounterSource,
        /// Destination object(s) receiving counters.
        to: MoveCounterDest,
        /// Specific counter kind, or `None` for any kind present.
        kind: Option<CounterKind>,
        /// How many counters to move.
        count: MoveCounterCount,
    },
    /// Remove counters of `kind` (or any kind when `kind` is `None`) from
    /// `subject` (`CR 122`), supporting exact amounts, up-to amounts, any
    /// number, all counters, player counters, and non-targeted permanent
    /// choices (*Ferropede*, *Hex Parasite*, *Thornmantle Striker*, *Rhys, the
    /// Evermore*, *Eventide's Shadow*, *Mister Hyde*, *Final Act*). Appended
    /// to preserve replay identities.
    RemoveCounters {
        /// Permanent(s) or player(s) losing counters.
        subject: RemoveCounterSubject,
        /// Specific counter kind, or `None` for any kind present.
        kind: Option<CounterKind>,
        /// How many counters to remove.
        count: RemoveCounterCount,
    },
    /// Roll `count` `sides`-sided dice for the controller (`CR 706.1–6`),
    /// applying active `Modifier::RollAdditionalDieIgnoreLowest` replacements,
    /// aggregating kept results by `mode`, adding `add_modifier` and subtracting
    /// `sub_modifier` (clamped to `0..`), and populating `Amount::LastDieRoll`
    /// plus even/odd/max-face/distinct result counts (*Diviner's Portent*,
    /// *Revivify*, *The Deck of Many Things*, *Berserker's Frenzy*, *Clown Car*,
    /// *Luck Bobblehead*, *Circuits Act*). Appended to preserve replay identities.
    RollDiceEx {
        /// Number of dice to roll before CR 706.6 replacement modifiers.
        count: Amount,
        /// Number of faces on each die (`4`, `6`, `8`, `10`, `12`, `20`, etc.).
        sides: u8,
        /// Dynamic bonus added to the aggregated roll result (`CR 706.2`).
        add_modifier: Amount,
        /// Dynamic penalty subtracted from the aggregated roll result (`CR 706.2`).
        sub_modifier: Amount,
        /// How multiple kept natural results are combined before modifiers.
        mode: DiceRollMode,
    },
    /// Solve this Case (`CR 720.3a`–`CR 720.3b`): if this ability's source
    /// permanent is still on the battlefield and isn't solved, give it the
    /// solved designation until it leaves the battlefield. Appended to preserve
    /// replay identities.
    SolveSource,
    /// Shuffle all remaining legal object targets into their owners' libraries,
    /// always shuffling `you`'s library even if zero targets remain (`CR 701.24d`).
    ShuffleTargetsIntoYourLibrary,
    /// Search `you`'s library once for up to one distinct card per filter bucket
    /// in order, move all chosen cards per `find` simultaneously, then shuffle.
    SearchLibraryEach {
        /// Successive card filters evaluated against the same searched library.
        filters: &'static [&'static Filter],
        /// Destination and entry flags applied to every found card.
        find: &'static Find,
        /// Whether finding from an unrestricted bucket (`Filter::Any`) is optional.
        optional: bool,
    },
    /// Execute `effects` in a loop where `decider` chooses whether to repeat
    /// (`CR 608.2c`), generalizing [`Effect::RepeatProcess`] beyond the
    /// spell/ability's own controller.
    RepeatProcessFor {
        /// Player who chooses whether to repeat the process.
        decider: PlayerRel,
        /// Body run on each pass.
        effects: &'static [Effect],
        /// Evaluated upper bound on iterations (`None` = unlimited).
        max_times: Option<Amount>,
        /// Evaluated before the loop runs; `None` means always enter.
        pre_condition: Option<crate::Condition>,
        /// Evaluated after each pass; `false` stops the loop.
        post_condition: Option<crate::Condition>,
        /// When `true`, ask `decider` before the very first pass as well.
        optional_before_first: bool,
        /// When `true`, record only the last pass's moved objects in `this_way`.
        per_pass_this_way: bool,
    },
    /// The triggered half of miracle: "When you reveal this card this way,
    /// you may cast it by paying [cost] rather than its mana cost" (CR
    /// 702.94a). The engine writes it for a card revealed as it was drawn
    /// (rules revision 1); no card script names it.
    MiracleTrigger,
    /// Insert a turn with a delayed trigger scoped to its own end step (CR 500.7).
    ExtraTurnWithEndStep {
        /// Instructions of the delayed ability.
        effects: &'static [Effect],
    },
    /// Permission on the exact cards exiled so far by this resolution.
    GrantExiledThisWayPermission(ExilePermission),
    /// One delayed trigger if any of the exiled cards still remain (CR 603.4).
    AtNextEndStepIfStillExiled {
        /// Instructions with the group bound to the delayed ability.
        effects: &'static [Effect],
    },
    /// Move the delayed ability's surviving exiled cards to their owners' graveyards.
    ReturnDelayedExileToGraveyard,
    /// Exile the card the trigger's event put into a graveyard: "whenever
    /// another card is put into a graveyard from anywhere, exile that card"
    /// (Planar Void). Only the card that event put there: one that has left
    /// the graveyard since, or never was a card, stays where it is (CR
    /// 400.7). At the head of a "you may" it is what "if you do" asks: with
    /// the card gone nobody is asked and the rest does not happen. Appended
    /// to preserve replay identities.
    ExileEventCardFromGraveyard,
    // Lane "zones", 22.12.2026.
    /// "Look at the top four cards of your library. You may reveal a creature
    /// card and/or a land card from among them and put them into your hand.
    /// Put the rest on the bottom": up to one card for each pick, each card
    /// for one pick only, asked in the order the card names them. All picked
    /// cards and the rest then change zones as one event, and the permanents
    /// among them enter together.
    PickEach {
        /// The cards on offer.
        from: PickFrom,
        /// The optional picks, in printed order.
        picks: &'static [CardPick],
        /// Where the cards nobody picked go; [`ChooseMove::None`] leaves them.
        rest: ChooseMove,
    },

    // Lane "targets", December 2026.
    /// "Two target players exchange life totals" (Soul Conduit, CR 701.12c):
    /// the two players one requirement names, each gaining or losing the life
    /// that makes the other's previous total. All of it or nothing (CR
    /// 701.12a), so with one of them gone nothing happens. Its requirement
    /// is `TargetReq::exactly(TargetSpec::AnyPlayer, 2)`.
    TargetPlayersExchangeLifeTotals,
    // Lane "faults" (22.12.2026), appended to preserve replay identities.
    /// A player may pay a price of several parts at once: Bull Elephant's two
    /// Forests, Tresserhorn's Lord's three creatures and 3 life, "you may pay
    /// {1} and discard a card. If you do, …".
    PlayerMayPayTogether(&'static PriceTogether),
    /// "Each player may …": every player named is asked in turn order, and
    /// nothing happens before the last one has answered (CR 101.4). Written
    /// as the `first` of an [`Self::CaptureAffected`], whose `then` acts for
    /// those who said yes ([`PlayerRel::RememberedPlayer`]) and for those who
    /// did not ([`PlayerRel::UnrememberedPlayer`]) at once; anywhere else the
    /// answers would be lost, which a lint of the pool refuses.
    ///
    /// A later player may know the earlier answers, and is not shown them
    /// yet: no public event says "chose to" without calling it a vote.
    AskPlayers {
        /// Who is asked.
        players: PlayerRel,
        /// What it takes to say yes.
        needs: AskNeeds,
    },
    /// The first player named scries, looking at their own library and
    /// ordering it (CR 701.22a). [`Self::Scry`] is the controller's.
    PlayerScries {
        /// Who scries.
        player: PlayerRel,
        /// How many cards.
        amount: Amount,
    },
    /// "Shuffle this creature and target creature into their owners'
    /// libraries": [`Self::ShuffleTargetsIntoOwnersLibraries`] with the
    /// source among the cards, all of them moved as one event.
    ShuffleSourceAndTargetsIntoOwnersLibraries,
    /// Each player named searches their own library for up to `count` cards,
    /// in turn order; then every card found moves as one event, and then they
    /// shuffle (CR 101.4). Without a stated quality it is that many cards and
    /// not fewer (CR 701.23d). "May search" asks first, with
    /// [`Self::AskPlayers`].
    PlayersSearch {
        /// Who searches.
        players: PlayerRel,
        /// What may be found.
        filter: &'static Filter,
        /// The most each may find, read once as the searches begin.
        count: Amount,
        /// Where the cards go.
        find: &'static Find,
        /// Who shuffles in the end.
        shuffle: SearchShuffle,
    },
    /// "It enters with two additional +1/+1 counters on it", "return it to
    /// the battlefield attacking with a finality counter on it": carries
    /// `effects` out, and every permanent they put onto the battlefield that
    /// matches `filter` enters with these counters. The filter reads the
    /// permanent as it would be on the battlefield (CR 614.12). The amount is
    /// read once, before the first of them.
    EntersWith {
        /// What gets the counters.
        filter: &'static Filter,
        /// Their kind.
        kind: CounterKind,
        /// How many on each.
        amount: Amount,
        /// What puts the permanents onto the battlefield.
        effects: &'static [Effect],
    },
    /// "Put three time counters on that card": counters on the cards `card`
    /// names that are in exile. A card anywhere else gets none.
    CountersInExile {
        /// Which cards.
        card: TargetSpec,
        /// The kind of counter.
        kind: CounterKind,
        /// How many on each.
        amount: Amount,
    },
    /// "If it doesn't have suspend, it gains suspend": the cards `card` names
    /// that are in exile (CR 702.62). They lose it as they leave exile.
    GainSuspend {
        /// Which cards.
        card: TargetSpec,
    },
    /// A permission to play the cards an [`Self::CaptureAffected`] around it
    /// remembered: "you may play one of those cards", "its owner may play it.
    /// A spell cast this way costs {2} more". [`Self::ExileWithPermission`]
    /// is the plain one.
    PlayRemembered {
        /// Which spells and lands among them. Anything but [`Filter::Any`]
        /// must hold [`Filter::Reference`], which is the card.
        filter: &'static Filter,
        /// Who may play them, and on what terms.
        grant: crate::ZonePlayGrant,
        /// For how long.
        duration: crate::Duration,
        /// How many may be played in all; `None` for each of them.
        limit: Option<u8>,
    },
    /// "If that spell would be put into a graveyard, exile it instead", said
    /// of a spell on the stack that an offer to play brought there (the
    /// `then` of a [`Self::CaptureAffected`] around [`Self::Play`]), where
    /// only some of the spells are meant or the card goes elsewhere.
    InsteadOfGraveyard {
        /// Which spells.
        spell: TargetSpec,
        /// Where they go.
        to: SpellDetour,
    },
    /// "Put it into its owner's library third from the top", "put it on the
    /// bottom of your library": one card, or a permanent, into its owner's
    /// library at a place of its own.
    PutInLibrary {
        /// What is put there. An object that is not what it was any more
        /// stays where it is (CR 400.7).
        card: TargetSpec,
        /// Whether the event's permanent has left the battlefield and the
        /// card it became in a graveyard or in exile is meant ("when this
        /// creature dies or is put into exile from the battlefield, put it
        /// into its owner's library …").
        departed: bool,
        /// Where in the library.
        place: LibraryPlace,
    },
    /// "You may reveal a sorcery card you own from outside the game and put
    /// it into your hand". Unlike [`Self::WishToHand`] this never offers a
    /// card in exile, which is in the game.
    WishFromOutside {
        /// Which cards qualify.
        filter: &'static Filter,
        /// Whether the player may take none although there is one.
        may: bool,
        /// Whether every player sees the card.
        reveal: bool,
    },
    /// The cards the enclosing [`Self::CaptureAffected`] saw go to exile are
    /// "exiled with" the source from now on (CR 406.6, 607.2a), as after
    /// [`Self::ExileTargetsWithSource`]: "exile target opponent's graveyard"
    /// on a permanent that speaks of the cards exiled with it.
    LinkRemembered,
    /// As [`Self::LinkRemembered`], and the cards go back to the zone they
    /// were exiled from as the source leaves the battlefield (CR 610.3):
    /// "exile that card until this creature leaves the battlefield", of a
    /// card in a hand or a graveyard. The exile itself belongs under
    /// [`Condition::SourceInZone`], since a source that is already gone
    /// exiles nothing (CR 610.3b).
    HoldRemembered(crate::ZoneRef),
    /// [`Self::ExileTopWithPermission`] with the cards exiled face down (CR
    /// 406.3): "look at the top card of that player's library, then exile it
    /// face down. You may play that card for as long as it remains exiled."
    /// The resolving controller may look at the cards while they are there,
    /// and nobody else learns them until one is played.
    ExileTopFaceDown {
        /// Whose library top is exiled.
        who: PlayerRel,
        /// How many cards of each.
        count: Amount,
        /// What the resolving controller may do with them.
        permission: ExilePermission,
    },
    /// "You may reveal exactly two cards you own with different names from
    /// outside the game": both or none. The cards stay where they are, and
    /// the enclosing [`Self::CaptureAffected`] remembers them for the choice
    /// that follows.
    RevealTwoFromOutside {
        /// Which cards qualify.
        filter: &'static Filter,
    },
    /// "… with the same name as that creature": the name the card or
    /// permanent has as this happens, for the steps behind it and for
    /// [`Filter::NamedBySource`]. It stands before the step that moves the
    /// object, since a permanent may have another name than its card.
    NameOf {
        /// Whose name.
        card: TargetSpec,
    },
    /// "Search that player's graveyard, hand, and library for any number of
    /// cards with that name and exile them. Then that player shuffles.": one
    /// question about all three zones. The name is the one chosen by
    /// [`Self::ChooseCardName`] or read by [`Self::NameOf`].
    ExileNamed {
        /// Whose zones are searched.
        whose: PlayerRel,
        /// "Up to four".
        most: Option<u8>,
        /// "All cards": those in the graveyard are exiled without a choice.
        /// A card in a hidden zone may stay unfound all the same (CR
        /// 701.23b).
        all: bool,
        /// Whether the enclosing [`Self::CaptureAffected`] remembers only
        /// what left the hand ("draws a card for each card exiled from their
        /// hand this way"), and not every card.
        from_hand: bool,
    },
    /// "Exile it. If you do, create a token that's a copy of that creature":
    /// a copy of the event's object as it left the battlefield, whatever has
    /// become of its card since (CR 608.2h). [`Self::CreateTokenCopy`] of
    /// [`TargetSpec::EventObject`] copies the card where this resolution put
    /// it, which is another thing for what was itself a copy.
    CreateTokenCopyOfDeparted {
        /// How many tokens.
        amount: Amount,
        /// Characteristic exceptions applied in Layer 1 (CR 707.9b).
        mods: &'static [crate::ability::CopyMod],
    },
    // Lane values, appended to preserve replay identities.
    /// "Deals N damage to the player or planeswalker it's attacking"
    /// (Hellrider), for the attack the trigger is about.
    ///
    /// The attacker is the creature as it was declared: one that left the
    /// battlefield since still names what it attacked (CR 608.2h). A
    /// planeswalker that is no longer there is dealt nothing, and the damage
    /// never turns to its controller. A battle is neither player nor
    /// planeswalker.
    DealDamageToAttackedBy {
        /// The attacking creature: [`TargetSlot::This`],
        /// [`TargetSlot::EventObject`] or [`TargetSlot::Attached`].
        attacker: TargetSlot,
        /// Whether the attacker deals it ("it deals damage equal to its
        /// power", Mage Slayer) or the ability's source.
        by_attacker: bool,
        /// How much.
        amount: Amount,
    },
    /// "Deals N damage to target creature. Excess damage is dealt to that
    /// creature's controller instead" (Flame Spill), as one event.
    ///
    /// What is lethal is read before any prevention or replacement: the
    /// toughness less the damage already marked, or 1 from a source with
    /// deathtouch (CR 120.4a, 120.10).
    DealDamageExcessToController {
        /// Who deals it: [`TargetSlot::This`] is the spell or ability's
        /// source; any other slot is a creature that must still be one
        /// (CR 608.2b).
        dealer: TargetSlot,
        /// What it is dealt to.
        to: TargetSlot,
        /// How much.
        amount: Amount,
        /// "If the creature you control has trample, excess damage is dealt
        /// …": without trample all of it stays on the creature.
        only_with_trample: bool,
    },
    /// [`Self::BecomeCopy`] "until your next turn" (Shapesharer, Crystalline
    /// Resonance): the copy ends as the next turn of this effect's controller
    /// begins, whoever controls the permanent then. Appended to preserve
    /// replay identities.
    BecomeCopyUntilYourNextTurn {
        /// Which permanent becomes the copy, as in [`Self::BecomeCopy`].
        subject: TargetSlot,
        /// What it becomes a copy of.
        original: TargetSpec,
        /// Reads the original from the second targets instead.
        original_is_second_target: bool,
        /// Characteristic exceptions applied in Layer 1 (CR 707.9b).
        mods: &'static [crate::ability::CopyMod],
    },
    // --- end of lane "values" ---
    // Lane "triggers2", appended to preserve replay identities.
    /// "… that's tapped and attacking that player": a creature this resolution
    /// puts onto the battlefield attacking after this instruction attacks the
    /// player `whom` names, or with `or_planeswalker` a planeswalker they
    /// control, and nobody chooses otherwise (CR 508.4). It enters and never
    /// attacks when that player has left (CR 508.4a).
    AttacksWhom {
        /// The player who is attacked.
        whom: PlayerRel,
        /// "That player or a planeswalker they control".
        or_planeswalker: bool,
    },
    /// "… and it's attacking": creatures already on the battlefield become
    /// attacking creatures under the active player's control, which is what
    /// "put onto the battlefield tapped and attacking" does once the card is
    /// there (CR 508.4). They never "attacked" (CR 508.3a). What each attacks
    /// is chosen, unless [`Self::AttacksWhom`] said so before.
    JoinAttack(DefinedObjects),
    /// "Return those cards to the battlefield under their owner's control. If
    /// a land enters this way, it enters tapped": the exiled group a delayed
    /// trigger was made with ([`Self::AtNextEndStepIfStillExiled`]).
    ReturnExiledGroupLandsTapped,
    // Lane mixed2.
    /// "Exile all but the bottom card of target player's library", "each
    /// player exiles all but the bottom six cards of their library face
    /// down" (CR 406.3): counted for each of those libraries alone.
    ExileAllButBottom {
        /// Whose libraries.
        who: PlayerRel,
        /// How many cards stay at the bottom.
        keep: u32,
        /// Whether nobody may look at what was exiled.
        face_down: bool,
    },
    /// "Activate only if there are twenty-five or more loyalty counters among
    /// Jaces you control" (CR 602.5b) printed on a loyalty ability: the first of
    /// its effects says when it may be activated, and does nothing as the ability
    /// resolves. Every other activated ability has a field for this
    /// ([`crate::AbilityDef::ActivatedConditional`]).
    ActivateOnlyIf {
        /// What has to hold as the ability is activated.
        condition: crate::Condition,
    },
    // End of lane mixed2.
    // --- lane "statics": append only at the end of this block ---
    /// Haunt (CR 702.55a): exile this card from the graveyard haunting the
    /// target. The card stays bound to that creature ([`Filter::HauntedBySource`]).
    /// Appended to preserve replay identities.
    ExileSourceHaunting,
    /// Ascend on an instant or sorcery (CR 702.131a): its controller gets the
    /// city's blessing if they control ten or more permanents. Appended to
    /// preserve replay identities.
    Ascend,
    /// Paradigm (CR 702.192a), the last instruction of the spell but one: the
    /// first time a spell of this name resolves for its controller, they get to
    /// cast a copy of it at the beginning of each of their first main phases for
    /// the rest of the game. `ExileSource` follows it. Appended to preserve
    /// replay identities.
    Paradigm,
    /// What comes of [`Self::Paradigm`]: create a copy of that card in exile,
    /// which the controller may cast without paying its mana cost. No card
    /// prints it. Appended to preserve replay identities.
    CastParadigmCopy,
    // --- end of the block of lane "statics" ---
    // Lane "effects", from here on.
    /// "End the turn" (CR 725.1; *Time Stop*). The rest of this resolution
    /// still happens, then every spell and ability on the stack is exiled,
    /// this one too, what had triggered and was not yet on the stack never
    /// gets there, and the game goes straight to the cleanup step.
    EndTheTurn,
    /// "End the combat phase" (CR 725.2; *Mandate of Peace*): as
    /// [`Self::EndTheTurn`], but the game goes to the next phase, with no
    /// end of combat step between. Nothing at all outside a combat phase
    /// (CR 725.2g).
    EndCombatPhase,
    /// `effects` as instructions to another player: "its controller amasses
    /// Goblins X" (*Azog*), "target player scries X". Within them "you" is
    /// that player, who makes their choices and whose library, permanents
    /// and tokens they are about. An amount that asks about the ability's own
    /// controller has no place in them. `who` names one player; a player who
    /// has left does nothing.
    AsPlayer {
        /// The one player who carries the instructions out.
        who: PlayerRel,
        /// What that player does, in order.
        effects: &'static [Effect],
    },
    /// A permanent the instruction names connives N (CR 701.50), where
    /// [`Self::Connive`] is about the target or the source: "you may have it
    /// connive" of the creature that entered. One that has left the
    /// battlefield still has its last controller draw and discard
    /// (CR 701.50b).
    ConniveObject {
        /// Which permanent: the event's, or the one the source is attached to.
        target: TargetSpec,
        /// N, 1 for a plain "connives".
        amount: Amount,
    },
    /// "It becomes unprepared" (CR 723.3b): the prepared designation goes,
    /// and with it the copy of the prepare spell in exile.
    BecomeUnprepared {
        /// Which permanent: the event's, or the one the source is attached to.
        target: TargetSpec,
    },
    /// "Each player gains control of all [permanents] they own" (*Brooding
    /// Saurian*), all at once and for good (CR 611.2c). For all creatures
    /// there is [`Self::AllCreaturesToOwner`].
    PermanentsToOwners {
        /// Which permanents go home.
        filter: &'static Filter,
    },
    /// "You may reselect which player or permanent \[these creatures\] are
    /// attacking" (CR 508.7; *Portal Mage*). The controller chooses, for each
    /// creature they want to, among the opponents of its controller and what
    /// those control or protect; keeping what it attacks is one of the
    /// answers, so the "may" needs no question of its own.
    ReselectAttacked {
        /// Which attacking creatures.
        creatures: ReselectedAttackers,
        /// "Which player", with no planeswalker or battle among the choices
        /// (*Capricopian*).
        players_only: bool,
    },
    // --- lane "values", bundle 3 ---
    /// These players skip a part of a turn, once (CR 614.10): "skip your next
    /// untap step" (Avizoa), "target player skips all combat phases of their
    /// next turn" (False Peace). A part that another effect already skips
    /// leaves the obligation waiting (CR 614.10a). Appended to preserve replay
    /// identities.
    SkipNext {
        /// Who skips.
        player: PlayerRel,
        /// What.
        part: SkippedPart,
    },
    /// The named players each get `amount` counters of a kind that has no
    /// instruction of its own ("you get an experience counter").
    PlayerCounters {
        /// Recipients relative to the resolution.
        who: PlayerRel,
        /// Which counters.
        kind: CounterKind,
        /// How many.
        amount: Amount,
    },
    /// "Prevent the next N damage that would be dealt to any target this turn.
    /// You gain life equal to the damage prevented this way" (Candles' Glow):
    /// [`Self::PreventNextDamage`] whose shield runs `then` each time it has
    /// prevented some, with [`ThisWay::DamagePrevented`] bound to what it
    /// prevented just then (CR 615.5, 615.7).
    PreventNextAmountWithThen {
        /// Whom the shield is on.
        target: TargetSpec,
        /// How much it prevents in all.
        amount: Amount,
        /// What happens each time it has prevented damage.
        then: DamageRider,
    },
    /// "For each kind of counter on target permanent or player, give that
    /// permanent or player another counter of that kind" (Skyship Plunderer):
    /// what proliferating does to one it chooses, here to a target.
    AnotherCounterOfEachKind {
        /// The permanent or player.
        target: TargetSpec,
    },
    /// [`Self::BecomeCopyUntilYourNextTurn`] with another end: "enchanted
    /// creature becomes a copy of that creature until this Aura leaves the
    /// battlefield" (Secret Invasion). Nothing happens once that has come
    /// already (CR 611.2b).
    BecomeCopyWhile {
        /// Who becomes the copy.
        subject: TargetSlot,
        /// What it becomes a copy of.
        original: TargetSpec,
        /// Reads the original from the second targets instead.
        original_is_second_target: bool,
        /// How long.
        tie: CopyTie,
        /// Characteristic exceptions applied in Layer 1 (CR 707.9b).
        mods: &'static [crate::ability::CopyMod],
    },
    // --- end of lane "values", bundle 3 ---
    // --- lane "newsets" ---
    /// "Look at the top four cards of your library and separate them into a
    /// face-down pile and a face-up pile. An opponent chooses one of the
    /// piles": `separator` looks at the cards and names the face-down pile,
    /// the rest are shown to everybody, and either pile may be empty (CR
    /// 700.3, 700.3d, 701.20e). `pile_chooser` learns of the face-down pile
    /// how many cards it has and nothing else. The branches run as those of
    /// [`Self::SeparateIntoTwoPiles`] do.
    SeparateFaceDownAndFaceUp {
        /// Who looks at the cards and separates them.
        separator: PlayerRel,
        /// Who chooses one of the two piles.
        pile_chooser: PlayerRel,
        /// Whose library.
        library: PlayerRel,
        /// How many cards from the top.
        count: Amount,
        /// Effects on the chosen pile, bound as `Found`.
        chosen_pile: &'static [Effect],
        /// Effects on the other pile, bound as `Found`.
        unchosen_pile: &'static [Effect],
    },
    /// Airbend (CR 701.65a): exile them, permanents or spells, and for as
    /// long as each card stays exiled, its owner may cast it by paying {2}
    /// rather than its mana cost. A land is never cast, and a token is gone.
    Airbend {
        /// What is exiled.
        what: MoveSubject,
    },
    /// "Gain control of target spell" (*Commandeer*). A permanent spell's
    /// permanent enters under its new controller (CR 608.3a), and "you" in
    /// the spell is that player from here on.
    GainControlOfSpell {
        /// The spell.
        target: TargetSpec,
    },
    /// "Exchange \[player\]'s life total with this creature's toughness" or
    /// its power (CR 701.12g; *Tree of Perdition*). All of it happens or none
    /// (CR 701.12a): the creature is on the battlefield, and the player may
    /// gain or lose the difference. The value it sets lasts.
    ExchangeLifeWithSource {
        /// Whose life total.
        player: PlayerRel,
        /// Its toughness, or its power.
        toughness: bool,
    },
    /// "Change a target of target spell or ability to this creature"
    /// (*Spellskite*, CR 115.7b) and "if target spell has only one target and
    /// that target is a creature, change that spell's target to another
    /// creature" (*Meddle*): one of the first target's targets moves to
    /// another that is legal for it, or none does.
    ChangeOneTarget {
        /// What a target must be to be changed. Only `Filter::Any` lets a
        /// player through.
        from: &'static Filter,
        /// What the new target must match, beside being legal for the spell.
        to: &'static Filter,
        /// Whether a spell with more targets than one is left alone.
        sole: bool,
    },
    /// "You may choose new targets for that spell" (CR 115.7d), about the
    /// spell the trigger is about (*Speedball, New Warrior*).
    ChooseNewTargetsOfEvent,
    /// Time travel (CR 701.56a): for each permanent you control with a time
    /// counter on it and each suspended card you own, you may add a time
    /// counter or remove one.
    TimeTravel,
    /// It becomes day, or night, or the other of the two (CR 732.1).
    /// Appended to preserve replay identities.
    BecomeDayOrNight(DayOrNight),
    /// Choose one of these card types and carry out what stands beside it
    /// (CR 205.2a, CR 608.2d): "choose creature or land", then what the card
    /// says of "the chosen type", written out for each. Appended to preserve
    /// replay identities.
    ChooseCardType {
        /// The types on offer, in the order they are listed.
        types: &'static [baylee_core::types::TypeSet],
        /// What is done for each of them, one for one.
        choices: &'static [Effect],
    },
    /// "Conjure a card named …": a new card from outside the game, owned by
    /// this ability's controller and a card in every respect, not a token.
    /// Appended to preserve replay identities.
    Conjure(&'static Conjure),
    /// [`Self::Earthbend`] with a number counted as the ability resolves
    /// ("earthbend X, where X is the number of Forests you control").
    EarthbendAmount(Amount),
    /// These instructions with everything the resolving delayed trigger
    /// remembers ([`TriggerRemember::TargetsTogether`]) in the place of
    /// their targets. An object that has become another one since is left
    /// out (CR 603.7c, 400.7).
    WithRememberedObjects(&'static [Effect]),
    // Lane "effects2", 22.12.2026.
    /// "Each opponent who does can't attack you during their next turn":
    /// one restriction for each player named, which holds while that player
    /// takes the next turn of theirs and ends with it (CR 508.1c).
    CantAttackYouNextTurn {
        /// Who can't attack.
        players: PlayerRel,
    },
    // Lane "effects2", 23.12.2026.
    /// "Harness this" (CR 701.64a): the ability's source, if it is still the
    /// permanent it was, becomes harnessed until it leaves the battlefield.
    /// One that is harnessed already stays so and nothing happens.
    HarnessSource,
    /// "Each creature you control becomes prepared" (CR 723.3a): every
    /// permanent that matches, of those that have a prepare spell and are not
    /// prepared yet.
    PrepareAll(&'static Filter),
    /// "You may play those cards": the permission on each card the trigger
    /// found that is still where it was exiled to. A card exiled face down is
    /// played as what it is.
    GrantFoundExilePermission(ExilePermission),
    // Lane "faults", taken over alone from a732d316c8.
    /// "That player can't attack you or permanents you control during their
    /// next turn" (Willie Lumpkin), "you can't attack that player this turn"
    /// (Call for Aid): a rule for the players `who` names, so a creature they
    /// come to control later is held as well (CR 611.2c). A declaration that
    /// breaks it is illegal (CR 508.1c). Lane "faults".
    CantAttackPlayer {
        /// Whose creatures can't attack.
        who: PlayerRel,
        /// The player they can't attack, as this resolves.
        player: PlayerRel,
        /// Whether what that player controls can't be attacked either.
        permanents: bool,
        /// How long, counted by the turns of `who`:
        /// `UntilEndOfYourNextTurn` holds during that turn only.
        duration: crate::Duration,
    },
    /// "Sacrifice this unless you pay its mana cost" (Disruption Aura,
    /// Pendrell Flux): the tax of [`Effect::PlayerMayPayManaOr`] with the
    /// mana cost the source has as this resolves. A source without one can't
    /// be paid for (CR 118.6). Lane "faults".
    PlayerMayPayItsManaCostOr {
        /// Who decides.
        player: PlayerRel,
        /// What happens when they don't pay.
        effect: &'static Effect,
    },
    /// "Sacrifice them": the permanents the delayed trigger resolving was made
    /// about, as far as each is still that object and its controller's
    /// (CR 603.7c, 701.21a), at once. The engine writes it for tokens; a card
    /// does with [`TriggerRemember::FoundTogether`]. Lane "faults".
    SacrificeDelayedObjects,
    // Lane "zones", 23.12.2026.
    /// The cards the enclosing [`Self::CaptureAffected`] remembers change
    /// zones as one event: "each opponent exiles a card from their
    /// graveyard", chosen in turn order and moved at once (CR 101.4). What
    /// moved stays remembered.
    MoveRemembered(ChooseMove),
    /// "That creature gains '[an ability about the exiled card]'": what
    /// `target` names gains `ability` for good, and that ability's
    /// [`PlaySource::OfGrant`] is the card the enclosing
    /// [`Self::CaptureAffected`] remembers, for this one instance of it
    /// (CR 607.2). Without such a card nothing is gained.
    GrantAboutRemembered {
        /// What gains the ability.
        target: TargetSpec,
        /// The triggered ability.
        ability: &'static crate::ability::AbilityDef,
    },
    /// What `target` names on the battlefield is linked to the source: a later
    /// ability of the source finds it as [`ZoneSel::LinkedPermanents`], for as
    /// long as it stays the same object ("the Borg assimilated with this
    /// Saga", CR 701.72c). Every permanent linked this way is found.
    LinkPermanent {
        /// The permanent.
        target: TargetSpec,
    },
    // End of lane "zones", 23.12.2026.
    // --- lane "triggers" ---
    /// Execute `effects` with the event's object as their only target ("you
    /// may choose new targets for that spell"). Nothing is targeted, and with
    /// that object gone or a new one (CR 400.7) they have none.
    WithEventObject(&'static [Effect]),
    /// "You may pay {1}{W} any number of times" / "up to three times": the
    /// price is offered until it is refused, cannot be paid or was paid
    /// `most` times. Then `then` is carried out once if it was paid at all,
    /// with the number of payments as [`Amount::ResolutionChosenNumber`].
    PayAnyNumberOfTimes {
        /// The price of one payment.
        cost: ManaCost,
        /// "Up to three times".
        most: Option<u8>,
        /// What the payments buy together.
        then: &'static [Effect],
    },
    /// "When you do, choose one —": the ability that stands after the
    /// resolving one in the list of its source triggers, once or for each
    /// time `when` happened (CR 603.12). It is the way to a reflexive
    /// ability with modes, which are chosen as it goes on the stack
    /// (CR 603.3c). That ability is written with [`crate::Trigger::WhenYouDo`],
    /// and its own `condition` is its intervening "if".
    ReflexiveAbility {
        /// What was done earlier in this resolution.
        when: ReflexiveWhen,
        /// Once, however often it was done.
        once: bool,
        /// What the ability keeps from this resolution.
        remember: TriggerRemember,
    },
    /// "The value of X becomes 5": of the spell or ability on the stack that
    /// triggered this one. It changes no cost, paid or not, and no target or
    /// division already chosen; everything that reads X afterwards reads the
    /// new value, also an enters ability of the permanent the spell becomes
    /// (CR 107.3a, 107.3i, 107.3m).
    EventXBecomes {
        /// The new value.
        value: Amount,
    },
    /// "For as long as they have a contract counter, when they lose the game,
    /// …" (CR 603.7): one delayed trigger for each of `who`. It looks back at
    /// what the player controlled as they lost (CR 603.10f), which leaves the
    /// game with them (CR 800.4a), and ends when the player has no counter of
    /// that kind left.
    WhenPlayerLoses {
        /// Whose loss is waited for.
        who: PlayerRel,
        /// The counter that player has to keep.
        while_counter: Option<CounterKind>,
        /// Which of the permanents they controlled the trigger is about
        /// ([`Self::CreateCopyOfEachRemembered`]).
        remember: &'static Filter,
        /// Instructions of the delayed trigger.
        effects: &'static [Effect],
    },
    /// "For each of them, create a token that's a copy of it": one token for
    /// each object a delayed trigger remembers, as it is or as it last
    /// existed (CR 608.2h), all created at once.
    CreateCopyOfEachRemembered,
    // --- end of lane "triggers" ---
    /// "Take an extra turn after this one. Skip the untap step of that turn"
    /// (*Savor the Moment*), "During that turn, damage can't be prevented"
    /// (*Alchemist's Gambit*): [`Self::TakeExtraTurn`] with rules that hold
    /// for that turn alone and an ability for its end step
    /// ([`Self::ExtraTurnWithEndStep`]).
    ExtraTurnWith {
        /// Rules of the game that hold during that turn and end with it.
        during: &'static [crate::Modifier],
        /// "At the beginning of that turn's end step, …"; nothing when empty.
        end_step: &'static [Effect],
    },
    // Lane "targets", December 2026.
    /// "Prevent the next 5 damage that would be dealt this turn to any number
    /// of targets, divided as you choose" (Remedy): a shield on each target of
    /// the share it was given as the targets were announced (CR 601.2d, 615.7).
    /// The total is known then, as [`Self::DealDamageDivided`]'s is, and an
    /// illegal target takes its share with it (CR 608.2b).
    PreventDamageDivided {
        /// What is divided.
        amount: DivisionAmount,
    },
    /// As [`Self::HoldRemembered`], each card going back to the zone it was
    /// exiled from ("exile a nonland card from their hand or the chosen
    /// creature until this creature leaves the battlefield"): a permanent to
    /// the battlefield under its owner's control, a card from a hand or a
    /// graveyard to that zone (CR 610.3, 610.3c).
    HoldRememberedWhereFound,
    // Lane zones2 (appended to preserve replay identities).
    /// "The owner of target permanent puts it into their library second from
    /// the top or on the bottom" (Temporal Cleansing):
    /// [`Self::OwnerPutsOnTopOrBottom`] with one card left above it. In an
    /// empty library both ends are the same place.
    OwnerPutsSecondFromTopOrBottom {
        /// What (a spell or a permanent the ability targeted).
        target: TargetSpec,
    },
    /// "Put two time counters on that card. If it doesn't have suspend, it
    /// gains suspend" (CR 702.62b): a card in exile, which its owner's
    /// upkeeps then count down like one suspended from the hand.
    SuspendCard {
        /// The card in exile.
        target: TargetSpec,
        /// Time counters put on it first.
        counters: Amount,
    },
    /// "You may …. If you don't, …": [`Self::MayDo`] with what happens on a
    /// no. An option that cannot be carried out is not offered (CR 608.2d),
    /// so then `otherwise` happens.
    MayDoElse {
        /// What happens on a yes.
        then: &'static [Effect],
        /// What happens when the player does not.
        otherwise: &'static [Effect],
    },
    /// "Exiles cards from the top of their library until they have exiled
    /// cards with total mana value 20 or greater". An empty library ends it
    /// as well.
    ExileUntilManaValue {
        /// Whose library.
        library: PlayerRel,
        /// The total to reach.
        at_least: u16,
    },
    /// Search a library and leave the cards found where they are: what
    /// becomes of them is said by the instructions after it, which a
    /// surrounding [`Self::CaptureAffected`] tells about exactly these cards
    /// (Intuition, Gifts Ungiven, Threats Undetected). The shuffle is one of
    /// those instructions too, [`Self::ShuffleLibrary`]. Whoever takes the
    /// search over (Opposition Agent) exiles what they find, so nothing is
    /// left in the library to speak of.
    SearchAndReveal {
        /// Whose library; the controller searches it.
        library: PlayerRel,
        /// Whether that player's graveyard is searched with it.
        graveyard: bool,
        /// What may be found.
        filter: &'static Filter,
        /// How many.
        count: SearchCount,
        /// In what the cards found have to differ.
        distinct: SearchDistinct,
        /// Whether everyone is shown what was found.
        reveal: bool,
    },
    /// Put every permanent that matches on one end of its owner's library.
    /// Each owner orders their own cards (CR 401.4) and tells nobody how.
    PutAllInLibrary {
        /// Which permanents.
        filter: &'static Filter,
        /// On top, not on the bottom.
        top: bool,
    },
    /// "Then each player who searched their library this way shuffles" (Wave
    /// of Vitriol). A search that comes before it in the same resolution
    /// leaves the library as it is, so nobody shuffles between two searches.
    ShuffleSearched,
    // --- league cards (23.12.2026) ---
    /// "… that's blocking that creature" (*Brimaz, King of Oreskos*): these
    /// creatures, put onto the battlefield just before, are now blocking
    /// `attacker` (CR 509.4). They never "blocked", and no restriction on the
    /// declaration of blockers applies to them (CR 509.4b). One whose
    /// controller isn't the defending player for that attacker, or that isn't
    /// a creature, only stays on the battlefield (CR 506.3a, 509.4a).
    /// Appended to preserve replay identities.
    JoinBlock {
        /// The creatures that block.
        creatures: DefinedObjects,
        /// The attacking creature they block.
        attacker: TargetSpec,
    },
    /// "Exile … face down" (CR 406.3): the cards have no characteristics
    /// there (CR 406.3a) and are exiled with the ability's source, so that
    /// its other abilities find them (CR 406.6, 607.2a). In a
    /// [`Self::CaptureAffected`] they are the cards remembered.
    ExileFaceDown {
        /// Which cards.
        cards: HiddenCards,
        /// Who may look at them there.
        seen_by: HiddenSight,
    },
    /// "Look at the exiled cards and put them on top of your library in any
    /// order" (*Scroll Rack*): these cards of yours, from wherever they are.
    PutOnTopInAnyOrder {
        /// The cards; one that somebody else owns stays where it is.
        cards: DefinedObjects,
    },
    /// "When this creature dies, you may cast it from your graveyard as an
    /// Adventure until the end of your next turn" (*Mosswood Dreadknight*):
    /// a permission on the event's card where its death put it (CR 400.7),
    /// for a player it lies in the graveyard of. The types of the permission
    /// pick the face.
    PermitDeadCard(ExilePermission),
    /// "Put those cards on the bottom of your library in any order", said of
    /// the top cards just looked at.
    TopToBottomInAnyOrder {
        /// How many.
        count: u8,
    },
    /// "Shuffle and put the last cards you looked at this way on top": the
    /// library is shuffled below its top cards, which stay where they are.
    ShuffleBelowTop {
        /// How many cards stay on top.
        keep: u8,
    },
    // Planechase.
    /// "Planeswalk" (CR 701.31): the planar controller puts the face-up
    /// plane on the bottom of the planar deck and turns its top card face
    /// up. Without a planar deck it does nothing.
    Planeswalk,
    /// "Reveal the top N cards of your planar deck. Each of the revealed
    /// cards' chaos abilities triggers. Then put the revealed cards on the
    /// bottom of your planar deck in any order" (*Pools of Becoming*;
    /// CR 311.7).
    ChaosOfRevealedPlanes {
        /// How many cards are revealed.
        count: u8,
    },
    /// Destroy the source of the targeted ability after trying to counter it.
    /// Unlike `DestroyCounteredAbilitySource`, the ability can still resolve
    /// (Ouphe Vandals, CR 609.3).
    DestroyTargetedAbilitySource,
    /// Destroy all lands. Only creatures destroyed this way cannot be
    /// regenerated (Catastrophe).
    DestroyLandsWithoutCreatureRegeneration,
    /// No creature untaps during the target player's next untap step,
    /// including creatures controlled by other players (Blinding Beam).
    CreaturesDontUntapDuringTargetPlayersNextUntap,
    /// Suspend's second ability: "remove a time counter from it" (CR
    /// 702.62a). The engine writes it and the next two for a card in exile
    /// (rules revision 10). No card script names them.
    SuspendCountdown,
    /// Suspend's third ability: "you may play it without paying its mana cost
    /// if able. If you don't, it remains exiled" (CR 702.62a).
    CastSuspended,
    /// Rebound's delayed ability: "you may cast this card from exile without
    /// paying its mana cost" (CR 702.88a).
    CastRebounding,
    /// Exile every spell on the stack matching the filter (*Summary
    /// Dismissal*): nothing is targeted or countered, so a spell that can't
    /// be countered goes as well. "All other spells" is [`Filter::Another`].
    /// Appended to preserve replay identities.
    ExileAllSpells(&'static Filter),
    // March from Velis Vel.
    /// "Choose a nonbasic land type" (CR 205.3i): the chosen type is what
    /// [`Filter::MatchesChosenTypeOfSource`] asks for in the rest of this
    /// resolution, as with [`Self::ChooseBasicLandType`].
    ChooseNonbasicLandType,
    /// "If both targets are still legal as this ability resolves, that player
    /// simultaneously sacrifices the artifact and returns the artifact card to
    /// the battlefield" (*Goblin Welder*). The first target is the permanent,
    /// the second a card in its controller's graveyard
    /// ([`TargetSpec::CardInFirstTargetsGraveyard`]). One event: what the card
    /// asks or is told as it enters still finds the permanent there (CR
    /// 614.12), and neither sees the other on the battlefield. Nothing happens
    /// if either target is illegal by then or the permanent is another
    /// player's; a part that is impossible is left out (CR 101.3).
    SacrificeAndReturnTogether,
}

/// What [`Effect::Conjure`] brings into the game.
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug, crate::Parts)]
pub struct Conjure {
    /// The card; where there are several, one of them at random each time.
    pub cards: &'static [baylee_core::ids::CardIndex],
    /// How many. [`ConjureTo::AttachedToEach`] counts for itself.
    pub count: Amount,
    /// Where they go.
    pub to: ConjureTo,
    /// Whether they are revealed.
    pub reveal: bool,
}

/// Where a conjured card goes.
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug, crate::Parts)]
pub enum ConjureTo {
    /// Onto the battlefield under the conjurer's control.
    Battlefield,
    /// Onto the battlefield, one for each of these permanents and attached
    /// to it. One that may not be attached there is not conjured (CR 303.4g).
    AttachedToEach(&'static Filter),
    /// Into the conjurer's hand.
    Hand,
    /// Into the conjurer's library, which is then shuffled.
    Library,
}

/// What [`Effect::BecomeDayOrNight`] makes it.
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug, crate::Parts)]
pub enum DayOrNight {
    /// "It becomes day."
    Day,
    /// "It becomes night."
    Night,
    /// "If it's night, it becomes day. Otherwise, it becomes night."
    TheOther,
}

/// The creatures of an [`Effect::ReselectAttacked`].
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug, crate::Parts)]
pub enum ReselectedAttackers {
    /// The targets, as many as were chosen.
    Targets,
    /// The source.
    This,
    /// Every attacking creature that matches as this resolves.
    All(&'static Filter),
}

/// What ends the copy of [`Effect::BecomeCopyWhile`].
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug, crate::Parts)]
pub enum CopyTie {
    /// "Until this leaves the battlefield."
    UntilSourceLeaves,
    /// "For as long as this remains attached to it."
    WhileSourceAttached,
    /// "For as long as that creature remains tapped", the one copied.
    WhileOriginalTapped,
}

/// The part of a turn [`Effect::SkipNext`] takes from a player.
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug, crate::Parts)]
pub enum SkippedPart {
    /// Their next untap step.
    UntapStep,
    /// Their next draw step.
    DrawStep,
    /// Every combat phase of their next turn.
    CombatPhasesOfNextTurn,
    /// Their next combat phase this turn, if one is still to come.
    CombatPhaseThisTurn,
}

/// How kept results of [`Effect::RollDiceEx`] combine before modifiers (`CR 706.2`, `CR 706.6`).
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug, crate::Parts)]
pub enum DiceRollMode {
    /// Sum all kept die results (*Clown Car*, *Pair o' Dice Lost*, single-die rolls).
    Sum,
    /// Ignore all but the highest kept die result (*Berserker's Frenzy*, *Iron Mastiff*).
    Highest,
    /// Absolute difference between highest and lowest kept die results.
    Difference,
}

/// Candidate player filter evaluated at resolution by [`Effect::ChoosePlayerEx`].
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug, crate::Parts)]
pub enum PlayerFilter {
    /// Any living player matching `PlayerRel`.
    Among(PlayerRel),
    /// Any living opponent controlling strictly more permanents matching
    /// `filter` than the resolving controller (*Boreas Charger*).
    OpponentControlsMoreThanYou(&'static Filter),
    /// Any living opponent tied for the greatest life total among living
    /// opponents (*The Master, Gallifrey's End*, *Your Inescapable Doom*).
    OpponentWithGreatestLife,
    /// Any living player matching `PlayerRel` not yet recorded in the current
    /// resolution's remembered players (*Gluntch, the Bestower*).
    NotYetRemembered(PlayerRel),
    /// Any living opponent whom the source permanent did not attack during its
    /// controller's most recent combat phase (*Territorial Hellkite*).
    OpponentNotAttackedBySourceLastCombat,
    // --- lane "newsets" ---
    /// Any living player matching `PlayerRel` whom this resolution has
    /// recorded: "choose an opponent with the highest number" after
    /// [`Effect::SecretChooseNumbers`] recorded everybody tied for it.
    Remembered(PlayerRel),
    // --- lane "values" ---
    /// Any living player matching `PlayerRel` whom the event object, an Aura,
    /// can enchant (CR 303.4c, 303.4j): "attach it to an opponent of your
    /// choice" (*The Unluckiest Planeswalker*).
    EnchantableByEventObject(PlayerRel),
}

/// Simultaneous secret numeric choice specification for [`Effect::SecretChooseNumbers`].
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug, crate::Parts)]
pub struct SecretNumberChoice {
    /// Players who secretly choose a number (collected in APNAP order).
    pub players: PlayerRel,
    /// Inclusive minimum permitted choice.
    pub min: Amount,
    /// Inclusive maximum permitted choice (`Amount::Fixed(u32::MAX)` for unbounded).
    pub max: Amount,
    /// Run once per choosing player in APNAP order with `PlayerRel::EventPlayer`
    /// = player and `Amount::ResolutionChosenNumber` = that player's number
    /// (*Goblin Game*).
    pub on_each: &'static [Effect],
    /// Run once per player tied for the highest revealed number, with
    /// `PlayerRel::EventPlayer` = player and `Amount::ResolutionChosenNumber` =
    /// highest number (*Wheel of Misfortune*, *Menacing Ogre*).
    pub on_highest: &'static [Effect],
    /// Run once per player tied for the lowest revealed number, with
    /// `PlayerRel::EventPlayer` = player and `Amount::ResolutionChosenNumber` =
    /// lowest number (*Goblin Game*).
    pub on_lowest: &'static [Effect],
    /// Run once per player who did NOT choose the lowest revealed number, with
    /// `PlayerRel::EventPlayer` = player and `Amount::ResolutionChosenNumber` =
    /// that player's number (*Wheel of Misfortune*).
    pub on_not_lowest: &'static [Effect],
    /// Run once if all choosing players revealed the same number (requires >= 2
    /// players; *Expert-Level Safe*).
    pub on_matched: &'static [Effect],
    /// Run once if choosing players did not all reveal the same number
    /// (*Expert-Level Safe*).
    pub on_unmatched: &'static [Effect],
    /// When `true`, record the player(s) tied for the highest number in
    /// resolution player-memory so [`crate::Condition::YouAreRememberedPlayer`]
    /// holds afterward (*Menacing Ogre*).
    pub remember_highest: bool,
}

/// Non-mana unless-cost offered to any player in APNAP order by [`Effect::AnyPlayerMayPayCost`].
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, crate::Parts)]
pub enum AnyPlayerCost {
    /// Have the resolving source deal `N` damage to the paying player.
    DamageToYou(u16),
    /// Sacrifice `count` permanents matching `filter`.
    Sacrifice {
        /// Permanents eligible to be sacrificed.
        filter: &'static Filter,
        /// Exact number of matching permanents to sacrifice.
        count: u8,
    },
    /// Exile `count` cards matching `filter` from that player's graveyard.
    ExileFromGraveyard {
        /// Cards in graveyard eligible to be exiled.
        filter: &'static Filter,
        /// Exact number of matching graveyard cards to exile.
        count: u8,
    },
    // Lane effects.
    /// Pay that much life.
    PayLife(u16),
    /// Discard that many cards.
    Discard(u8),
    /// Tap `count` untapped permanents matching `filter`.
    Tap {
        /// Permanents eligible to be tapped.
        filter: &'static Filter,
        /// Exact number of matching permanents to tap.
        count: u8,
    },
    /// "Any opponent may …": the same price, offered only to the opponents
    /// of the effect's controller. Written around one of the others.
    OfOpponents(&'static AnyPlayerCost),
}

/// Which kinds of stack objects [`Effect::CounterAll`] can counter.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, crate::Parts)]
pub enum CounterScope {
    /// Only spells (`ObjectKind::Spell`).
    Spells,
    /// Only activated/triggered abilities (`ObjectKind::AbilityOnStack`).
    Abilities,
    /// Both spells and abilities on the stack.
    SpellsAndAbilities,
}

/// Destination zone when countering a spell to somewhere other than its owner's graveyard.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, crate::Parts)]
pub enum CounterDestination {
    /// Return to its owner's hand.
    Hand,
    /// Put on top of its owner's library.
    TopOfLibrary,
    /// Put on the bottom of its owner's library.
    BottomOfLibrary,
}

/// Multi-player modal choice specification for [`Effect::PlayersChooseMode`].
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug, crate::Parts)]
pub struct MultiPlayerChoice {
    /// Players asked in APNAP order.
    pub players: PlayerRel,
    /// Labels shown for each mode (`0..labels.len()`).
    pub labels: &'static [&'static str],
    /// Branch bodies (`0..branches.len()`, indexed by chosen mode for [`MultiPlayerChoiceAggregate::PerModeChooser`]).
    pub branches: &'static [&'static [Effect]],
    /// Choices are made without revealing earlier players' selections until all have chosen.
    pub secret: bool,
    /// How collected choices produce resolution effects.
    pub aggregate: MultiPlayerChoiceAggregate,
}

/// Outcome rule after every player answers [`Effect::PlayersChooseMode`].
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug, crate::Parts)]
pub enum MultiPlayerChoiceAggregate {
    /// Run `branches[mode]` for each player who chose `mode`, ordered by mode index then APNAP.
    PerModeChooser,
    /// *Prisoner's Dilemma*: 0 = silence, 1 = snitch; all 0 -> 4 dmg each,
    /// all 1 -> 8 dmg each, otherwise 12 dmg to each who chose 0.
    PrisonersDilemma,
}

/// Which object's counters (or last-known battlefield counters, `CR 122.8`) are
/// copied by [`Effect::PutAllCountersFrom`] and
/// [`Effect::PutAllCountersFromIntoFound`].
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug, crate::Parts)]
pub enum CounterDonor {
    /// The ability's own source (or its LKI if sacrificed/departed).
    Source,
    /// The triggering event object (or its LKI if it died or left the battlefield).
    Event,
    // Lane "triggers", appended to preserve replay identities.
    /// No object, but the counters the event of [`crate::Trigger::CountersPut`]
    /// put: "put the same number and kind of counters on this".
    JustPut {
        /// "One of each of those kinds" instead of as many.
        one_of_each: bool,
    },
}

/// Subject whose counters are multiplied by [`Effect::MultiplyCounters`].
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug, crate::Parts)]
pub enum CounterSubject {
    /// Every legal permanent target in the resolving target list.
    Targets,
    /// The resolving ability's source permanent.
    Source,
    /// The permanent the resolving Aura/Equipment is attached to.
    Attached,
    /// The triggering event object.
    EventObject,
    /// Player(s) matching `PlayerRel`.
    Player(PlayerRel),
}

/// Source permanent(s) losing counters in [`Effect::MoveCounters`].
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug, crate::Parts)]
pub enum MoveCounterSource {
    /// Explicit target slot (`TargetSlot::First`, etc.).
    Slot(TargetSlot),
    /// First object target (`res.targets[0]`).
    FirstTarget,
    /// The resolving ability's source permanent.
    Source,
    /// All battlefield permanents matching `Filter` (e.g. *Aetherborn Marauder*,
    /// *Slippery Bogbonder*, *Spike Cannibal*).
    Filter(&'static Filter),
}

/// Destination permanent(s) receiving counters in [`Effect::MoveCounters`].
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug, crate::Parts)]
pub enum MoveCounterDest {
    /// Explicit target slot (`TargetSlot::Second`, etc.).
    Slot(TargetSlot),
    /// Second object target (`res.second_targets[0]` or `res.targets[1]`).
    SecondTarget,
    /// First object target (`res.targets[0]`).
    FirstTarget,
    /// The resolving ability's source permanent.
    Source,
    /// The permanent the resolving Aura/Equipment is attached to.
    Attached,
    /// The triggering event object.
    EventObject,
    /// Distribute moved counters among any number of battlefield permanents
    /// matching `Filter` (*Forgotten Ancient*).
    DistributeAmong(&'static Filter),
}

/// Quantity rule for [`Effect::MoveCounters`].
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug, crate::Parts)]
pub enum MoveCounterCount {
    /// Move exactly `u16` counters (or choose one kind when `kind` is `None`).
    Exact(u16),
    /// Move all counters of the matching kind(s).
    All,
    /// Choose any number of matching counters to move (`min_one: true` requires
    /// at least one if able, e.g. *Goldberry* `{U}, {T}` ability).
    AnyNumber {
        /// Whether at least one counter must be moved when legal.
        min_one: bool,
    },
    /// Move one counter of each kind on `from` that is not currently on `to`
    /// (*Goldberry, River-Daughter*).
    OneOfEachKindNotOnDest,
}

/// The price of [`Effect::PlayerMayPayTogether`]: all of it is paid at once or
/// nothing of it.
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug, crate::Parts)]
pub struct PriceTogether {
    /// Who decides and pays.
    pub player: PlayerRel,
    /// Mana, life and what names an object or asks nothing. Equal parts side
    /// by side are one question ("sacrifice three creatures").
    pub cost: crate::Cost,
    /// What happens once the price is paid. What else the card has the
    /// player do as part of the price stands first in it ("have target
    /// opponent draw three cards", "sacrifice this", "exile that card"); a
    /// first effect that can no longer happen makes the price unpayable.
    pub paid: &'static [Effect],
    /// What happens when it is not.
    pub unpaid: &'static [Effect],
}

/// Subject losing counters in [`Effect::RemoveCounters`].
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug, crate::Parts)]
pub enum RemoveCounterSubject {
    /// Legal target permanents (or players when `Player` targets exist).
    Targets,
    /// The permanent the resolving Aura/Equipment is attached to.
    Attached,
    /// The resolving ability's source permanent.
    Source,
    /// Player(s) matching `PlayerRel`.
    Player(PlayerRel),
    /// Choose a matching permanent with a counter of the requested kind
    /// (any counter for `None`). This does not target. Without a candidate
    /// an optional payment cannot be made (Sanctuary Warden).
    Choice(&'static Filter),
    /// All battlefield permanents matching `Filter` (*Aether Snap*).
    Filter(&'static Filter),
}

/// Quantity rule for [`Effect::RemoveCounters`].
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug, crate::Parts)]
pub enum RemoveCounterCount {
    /// Remove exactly `Amount` counters (clamped to available counters, CR 609.3).
    Exact(Amount),
    /// Remove up to `Amount` counters.
    UpTo(Amount),
    /// Remove any number of counters.
    AnyNumber,
    /// Remove all counters of the matching kind(s).
    All,
}

#[cfg(test)]
mod verb_tests;

#[cfg(test)]
mod amount_and_target_tests;
