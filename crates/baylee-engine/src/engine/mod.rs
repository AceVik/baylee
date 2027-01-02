//! The engine driver: the complete turn/priority state machine.
//!
//! Public contract (see `docs/engine-internals.md`): the game only advances
//! through [`Engine::apply`] answering [`Engine::pending`]. Everything else
//! — SBAs, stack resolution, turn-based actions — is automatic.

use crate::casting::{self, CastFailure};
use crate::choice::{LegalActions, Pending, PlayerAction};
use crate::combat::{self, AttackerInfo};
use crate::eval;
use crate::event::{Cause, GameEvent};
use crate::object::{AbilityLoc, GameObject, ObjectKind, Status};
use crate::resolve::{self, Resolution};
use crate::sba;
use crate::state::{CardLookup, GameState, SetupError, StateError};
use crate::trigger;
use crate::turn::{Phase, Step};
use crate::win::{EndReason, GameResult};
use crate::zone::{Zone, ZoneLocation, ZonePosition};
use baylee_cards_dsl::{AbilityDef, ActivationTiming, Cost, CostPart};
use baylee_core::ids::{NameRef, ObjectId, PlayerId};
use baylee_core::preset::{GamePreset, HouseRules};
use baylee_core::types::TypeSet;
pub use loop_control::{DetectLoops, LoopDetection, LoopSegment, NoLoopDetection};
use smallvec::SmallVec;
use std::collections::VecDeque;

/// Engine API errors.
#[derive(Debug, thiserror::Error)]
pub enum EngineError {
    /// The preset requests a loop policy unavailable in this compiled variant.
    #[error("loop policy does not match the compiled engine variant")]
    UnsupportedLoopPolicy,
    /// The action exceeds the finite numeric representation; no state was changed.
    #[error("numeric capacity exceeded: {0}")]
    NumericCapacity(&'static str),
    /// The game already ended.
    #[error("game is over")]
    GameOver,
    /// The action does not match the pending request.
    #[error("action does not match the pending request")]
    MismatchedAction,
    /// The action is not legal right now.
    #[error("illegal action: {0}")]
    IllegalAction(&'static str),
    /// Setup failed.
    #[error("setup: {0}")]
    Setup(#[from] SetupError),
    /// Casting/playing failed.
    #[error("casting: {0}")]
    Cast(#[from] CastFailure),
    /// Zone machinery failure.
    #[error("state: {0}")]
    State(#[from] StateError),
}

impl From<crate::choice::AnswerFault> for EngineError {
    /// An answer of the wrong kind is a mismatch, as it always was; every
    /// other fault is an illegal answer, in the fault's words.
    fn from(fault: crate::choice::AnswerFault) -> Self {
        match fault {
            crate::choice::AnswerFault::WrongKind => Self::MismatchedAction,
            other => Self::IllegalAction(other.reason()),
        }
    }
}

/// Which combat declaration has already happened this step.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum CombatDeclared {
    None,
    Attackers,
    /// A declaration whose mana tax was left unpaid in its payment window
    /// was undone (CR 508.1i, CR 734.1). The step asks again, offering only
    /// what the pool already pays, so a seat that will not pay is not walked
    /// round the same window twice.
    TaxDeclined {
        /// For blocks, the last defending player whose blocks stand
        /// (`BlockersBy`'s seat), so the one asked again is the one who
        /// declined and not the first defending player (CR 802.4); `None`
        /// for attacks and for the first defending player.
        after: Option<PlayerId>,
    },
    /// The blocks of every defending player up to and including this one,
    /// in APNAP order, are declared, and more defending players are still
    /// to declare (CR 802.4).
    BlockersBy(PlayerId),
    Blockers,
}

/// Where the cleanup step stands (CR 514).
///
/// A cleanup step is turn-based actions, then one check, and then either
/// the end of the turn or a priority step of its own (CR 514.3a). The
/// machine has to remember which of the three it is in because the check
/// and the window look alike from the outside: both have nobody holding
/// priority and nothing passed, and a window whose trigger has just
/// resolved is exactly that again. Reading "did anything happen?" afresh
/// there would end the turn instead of giving the active player the
/// priority CR 117.3b owes them.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum Cleanup {
    /// The step's turn-based actions are still to come: the discard to
    /// hand size (CR 514.1), then damage and "until end of turn" effects
    /// ending (CR 514.2).
    Due,
    /// They have happened, and the machine's own pass is the step's first
    /// check (CR 514.3a, CR 704.3): it performs the state-based actions and
    /// puts the triggered abilities on the stack in its usual order. If it
    /// performs none and puts none there, the turn ends.
    Checking,
    /// The check performed a state-based action or found a triggered
    /// ability, so the step gives priority like any other. When the stack is
    /// empty and every player has passed, another cleanup step begins.
    Open,
    /// The step and its turn have ended, and the next turn has not begun:
    /// it would follow `after`'s turn, and a skip effect is being offered
    /// (CR 614.10) before it begins. A skipped turn leaves the order where
    /// that player's turn would have left it.
    Ended {
        /// The player whose normal turn, taken or skipped, the next normal
        /// one follows; an extra turn in between does not move it
        /// (CR 500.7, `GameState::resume_after`).
        after: PlayerId,
    },
}

impl Cleanup {
    /// The cleanup stage as one number for [`Engine::snapshot_hash`].
    fn key(self) -> u64 {
        match self {
            Self::Due => 0,
            Self::Checking => 1,
            Self::Open => 2,
            Self::Ended { after } => 3 + u64::from(after.get()),
        }
    }
}

/// A CR 605.3a payment window and the operation waiting for its mana.
///
/// Keep the continuation outside `Engine::resolution`: a mana ability can
/// ask for a color and suspend its own resolution without replacing the
/// debt it was activated to pay (#167). Only mana abilities are offered;
/// passing settles this payment instead of passing ordinary priority.
#[derive(Clone, Debug)]
#[doc(hidden)]
pub struct PaymentWindow {
    /// The seat that said it would pay.
    player: PlayerId,
    /// The resolution waiting for that payment.
    suspended: PaymentContinuation,
}

/// Kept outside the active resolution so a mana ability can ask a question.
#[derive(Clone, Debug)]
enum PaymentContinuation {
    LandMana(Box<constrained_mana::LandManaWork>),
    Tax(Box<crate::resolve::Resolution>),
    Activation(Box<granted::ActivationPayment>),
    GrantedAction {
        id: baylee_core::ids::GrantedActionId,
        cost: baylee_core::mana::ManaCost,
        /// A roll can be abandoned before the die is cast (CR 734.1).
        roll_start: Option<Box<WindowStart>>,
    },
    /// Miracle's choices are complete; mana abilities may now pay them.
    Miracle {
        wizard: Box<cast_wizard::CastWizard>,
        version: u32,
        cost: baylee_core::mana::ManaCost,
        /// What closing without the cast gives back (CR 734.1).
        opened: Box<WindowStart>,
    },
    /// Assisting player's mana ability opportunity (`CR 702.132a`).
    AssistMana(Box<cast_wizard::CastWizard>),
    /// "You may cast that card" said yes to (CR 608.2g): the mana is made
    /// here, and passing casts the card out of the pool.
    Cast {
        /// The card.
        card: ObjectId,
        /// Its identity when it was targeted (CR 400.7).
        version: u32,
        /// Its mana cost, which is what the window shows as owed.
        cost: baylee_core::mana::ManaCost,
        /// "If you do, you can't cast additional spells this turn."
        then_no_more_spells: bool,
        /// "Mana of any type can be spent to cast that spell."
        any_mana: bool,
        /// What closing without the cast gives back (CR 734.1).
        opened: Box<WindowStart>,
    },
    /// A declaration of attackers whose mana tax the pool did not cover
    /// (CR 508.1h): its player makes the mana here (CR 508.1i), and passing
    /// declares it, or undoes it if the pool still falls short.
    AttackTax {
        /// The declaration, as the seat made it.
        attackers: Vec<(ObjectId, baylee_core::ids::Defender)>,
        /// The permanents already chosen for the declaration's other costs.
        sacrifices: Vec<attack_sacrifice::AttackSacrificePayment>,
        /// Costs locked in before the first payment.
        taxes: Box<combat_costs::CombatTaxes>,
        /// What closing without the declaration gives back (CR 734.1).
        opened: Box<WindowStart>,
    },
    /// A declaration of blockers whose mana tax the pool did not cover
    /// (CR 509.1d–f), with the same payment-window reversal semantics.
    BlockTax {
        /// The defending player making the declaration.
        defending: PlayerId,
        /// The declaration, as the seat made it.
        blockers: Vec<(ObjectId, ObjectId)>,
        /// Permanents chosen for tap-to-block costs (Hollow Warrior, CR 509.1d).
        tapped: Vec<ObjectId>,
        /// Costs locked in before the first payment.
        taxes: Box<combat_costs::CombatTaxes>,
        /// What closing without the declaration gives back (CR 734.1).
        opened: Box<WindowStart>,
    },
}

/// The board a `Miracle` or `Cast` payment window was opened on, as far as
/// closing it without the cast it was opened for has to put it back.
///
/// The mana abilities activated in such a window were activated while
/// making a play that, if the cast is not made, was never completed, and
/// CR 734.1 lets each player reverse "any legal mana abilities that player
/// activated while making the illegal play" (`Engine::give_back_window`).
/// Every tap is its own `apply`, and a host reads the journal after each
/// one, so the journal is not cut back: what was made is taken back, and
/// what was tapped is untapped.
#[derive(Clone, Debug, PartialEq, Eq)]
#[doc(hidden)]
pub struct WindowStart {
    /// The journal's length when the window opened: every entry after it
    /// was written in the window.
    journal: usize,
    /// The payer's pool when the window opened.
    pool: baylee_core::mana::ManaPool,
    /// The other controllers' pools, only for a joint combat declaration.
    partner_pools: Box<[(PlayerId, baylee_core::mana::ManaPool)]>,
    /// The generated-mana obligations when the window opened, which a mana
    /// ability made for an instructed play adds to.
    constrained: Vec<crate::constrained_payment::ConstrainedPayment>,
    /// How many triggered abilities were waiting when it opened: those
    /// queued after were triggered by the mana abilities and wait for a
    /// player to get priority (CR 117.5), and no ability triggers from what
    /// is reversed (CR 734.1).
    triggers: usize,
}

impl WindowStart {
    fn fingerprint(&self) -> u64 {
        let original = crate::state::structural_fingerprint(&(
            self.journal as u64,
            &self.pool,
            &self.constrained,
            self.triggers as u64,
        ));
        self.partner_pools.iter().fold(original, |original, other| {
            crate::state::structural_fingerprint(&(original, other))
        })
    }
}

impl PaymentContinuation {
    fn attack_tax_fingerprint(
        attackers: &[(ObjectId, baylee_core::ids::Defender)],
        sacrifices: &[attack_sacrifice::AttackSacrificePayment],
        taxes: &combat_costs::CombatTaxes,
        opened: &WindowStart,
    ) -> u64 {
        // Preserve the original single-payer bytes. Without sacrifices the
        // life tax follows from the board and declaration alone.
        let mut declared = crate::state::structural_fingerprint(&attackers);
        if !sacrifices.is_empty() {
            declared = declared
                .wrapping_mul(31)
                .wrapping_add(attack_sacrifice::payments_fingerprint(sacrifices))
                .wrapping_mul(31)
                .wrapping_add(crate::state::structural_fingerprint(
                    &taxes.primary.life_cost,
                ));
        }
        taxes.with_partner_hash(
            declared
                .wrapping_mul(31)
                .wrapping_add(crate::state::mana_cost_fingerprint(&taxes.primary.mana))
                .wrapping_mul(31)
                .wrapping_add(opened.fingerprint()),
        )
    }

    fn fingerprint(&self) -> u64 {
        match self {
            Self::LandMana(work) => work.fingerprint(),
            Self::Activation(payment) => payment.fingerprint(),
            Self::Tax(r) => r
                .subject
                .fingerprint()
                .wrapping_mul(31)
                .wrapping_add(
                    r.awaiting
                        .as_ref()
                        .map_or(0, resolve::AwaitingOp::search_fingerprint),
                )
                .wrapping_mul(31)
                .wrapping_add(r.pc as u64)
                .wrapping_add(u64::from(r.on_stack.slot()))
                .wrapping_add(u64::from(r.controller.get())),
            Self::GrantedAction {
                id,
                cost,
                roll_start,
            } => {
                let grant = id
                    .get()
                    .wrapping_mul(31)
                    .wrapping_add(crate::state::mana_cost_fingerprint(cost));
                roll_start.as_ref().map_or(grant, |start| {
                    grant.wrapping_mul(31).wrapping_add(start.fingerprint())
                })
            }
            Self::AttackTax {
                attackers,
                sacrifices,
                taxes,
                opened,
            } => Self::attack_tax_fingerprint(attackers, sacrifices, taxes, opened),
            Self::BlockTax {
                defending,
                blockers,
                tapped,
                taxes,
                opened,
            } => {
                let mut fp = crate::state::structural_fingerprint(&(defending, blockers))
                    .wrapping_mul(31)
                    .wrapping_add(crate::state::mana_cost_fingerprint(&taxes.primary.mana))
                    .wrapping_mul(31)
                    .wrapping_add(opened.fingerprint());
                if !tapped.is_empty() {
                    fp = fp
                        .wrapping_mul(31)
                        .wrapping_add(crate::state::structural_fingerprint(&(
                            255_u8, 554_u16, 6_u8, tapped,
                        )));
                }
                taxes.with_partner_hash(fp)
            }
            Self::Miracle {
                wizard,
                version,
                cost,
                opened,
            } => wizard
                .miracle_payment_fingerprint()
                .wrapping_mul(31)
                .wrapping_add(u64::from(*version))
                .wrapping_mul(31)
                .wrapping_add(crate::state::mana_cost_fingerprint(cost))
                .wrapping_mul(31)
                .wrapping_add(opened.fingerprint()),
            Self::AssistMana(wizard) => wizard
                .miracle_payment_fingerprint()
                .wrapping_mul(31)
                .wrapping_add(506),
            Self::Cast {
                card,
                version,
                cost,
                then_no_more_spells,
                any_mana,
                opened,
            } => u64::from(card.slot())
                .wrapping_mul(31)
                .wrapping_add(u64::from(*version))
                .wrapping_mul(31)
                .wrapping_add(crate::state::mana_cost_fingerprint(cost))
                .wrapping_mul(2)
                .wrapping_add(u64::from(*then_no_more_spells))
                .wrapping_mul(2)
                .wrapping_add(u64::from(*any_mana))
                .wrapping_mul(31)
                .wrapping_add(opened.fingerprint()),
        }
    }
}

/// Every field of an [`Engine`], one entry each, in declaration order
/// ([`Engine::fingerprint`]). Equal prints are an engine nobody can tell
/// apart from the other; [`Fingerprint::differing`] names the fields that
/// are not.
#[cfg(any(test, feature = "fuzz"))]
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Fingerprint(Vec<(&'static str, String)>);

#[cfg(any(test, feature = "fuzz"))]
impl Fingerprint {
    /// The names of the fields whose prints differ, in declaration order;
    /// empty for two equal prints. Both prints must be the same kind (two
    /// whole or two light ones): a light one reads its left-out fields as
    /// empty.
    #[must_use]
    pub fn differing(&self, other: &Self) -> Vec<&'static str> {
        self.0
            .iter()
            .zip(&other.0)
            .filter(|(a, b)| a.1 != b.1)
            .map(|(a, _)| a.0)
            .collect()
    }
}

/// A deterministic, self-contained game of Magic.
// The driver genuinely is a set of independent latches (a pending answer,
// a queued resolution, an agreed draw, a broken loop); folding them into an
// enum would make each one lie about the others.
#[allow(clippy::struct_excessive_bools)]
pub struct Engine<L: CardLookup, D: LoopDetection = DetectLoops> {
    #[cfg(feature = "test-support")]
    pub lookup: crate::state::RevisedLookup<L>,
    #[cfg(not(feature = "test-support"))]
    lookup: crate::state::RevisedLookup<L>,
    #[cfg(feature = "test-support")]
    pub state: GameState,
    #[cfg(not(feature = "test-support"))]
    state: GameState,
    pending: Pending,
    #[cfg(feature = "test-support")]
    pub house_rules: HouseRules,
    #[cfg(not(feature = "test-support"))]
    house_rules: HouseRules,
    /// Consecutive priority passes since the last non-pass action.
    passes: u8,
    /// Who holds priority in the current APNAP round (`None` = no round).
    priority_holder: Option<PlayerId>,
    /// All players passed with a non-empty stack: resolve the top.
    resolve_next: bool,
    /// The player who just took a non-pass action and is owed priority back
    /// (CR 117.3c) — once the machine has finished with what they did. Also
    /// the priority holder when another player leaves the game, who keeps
    /// it (CR 800.4a) and is asked again about the board the leaver left.
    ///
    /// A flag rather than a published `Pending`, and that is the whole of
    /// the difference. [`Engine::after_action`] used to build the question
    /// itself and set `awaiting_answer`, which is the first line
    /// [`Engine::run_machine`] returns on — so between an action and the
    /// *next* one the machine did not run at all. Nothing settled the
    /// continuous effects the action had invalidated, nothing ran the
    /// state-based actions it owed (CR 117.5), and nothing put the abilities
    /// it triggered on the stack (CR 603.3b). A player who dropped a land
    /// that says "when this land enters, it deals 1 damage to target
    /// opponent" was handed priority looking at an empty stack, with the
    /// trigger still unread in the journal.
    ///
    /// So the action records only that priority is owed, and
    /// [`Engine::priority_round`] hands it over at step 5 the way it hands
    /// over every other priority — after the machine has done the work the
    /// action made for it.
    regrant_priority: Option<PlayerId>,
    /// The opening mulligans, one entry per seat, while they are open; `None`
    /// from turn 1 on. While it is `Some` the machine does not run and only
    /// a mulligan answer or a concession is legal (`mulligan`).
    mulligans: Option<Vec<mulligan::SeatMulligan>>,
    /// Combat declaration progress.
    combat_declared: CombatDeclared,
    /// Where the current cleanup step stands; `Due` outside one.
    cleanup: Cleanup,
    /// Planeswalker incarnations (object and version, CR 400.7) that already
    /// used a loyalty ability this turn (CR 606.3).
    #[cfg(feature = "test-support")]
    pub loyalty_used_this_turn: Vec<baylee_core::ids::DamageSourceRef>,
    #[cfg(not(feature = "test-support"))]
    loyalty_used_this_turn: Vec<baylee_core::ids::DamageSourceRef>,
    /// `true` while the current pending request is unanswered — the
    /// progression machine must never overwrite a fresh pending.
    awaiting_answer: bool,
    /// A suspended effect resolution (choice continuation).
    #[cfg(feature = "test-support")]
    pub resolution: Option<Resolution>,
    #[cfg(not(feature = "test-support"))]
    resolution: Option<Resolution>,
    #[cfg(feature = "test-support")]
    pub effect_plays: Vec<effect_play::EffectPlay>,
    #[cfg(not(feature = "test-support"))]
    effect_plays: Vec<effect_play::EffectPlay>,
    player_control: player_control::PlayerControl,
    /// A combat damage step suspended before any damage results or SBAs.
    combat_damage: Option<crate::damage::DamageWork>,
    /// An attack declaration choosing which permanents pay its sacrifice costs.
    attack_sacrifice: Option<attack_sacrifice::AttackSacrificeWork>,
    /// A player making mana to meet a payment an effect has asked of them
    /// (CR 605.3a), while the resolution that asked is suspended above.
    ///
    /// The rule is explicit that a mana ability may be activated "whenever a
    /// rule or effect asks for a mana payment, even if it's in the middle of
    /// casting or resolving a spell or activating or resolving an ability",
    /// and this engine had no moment at which that could happen: priority is
    /// the only time a player may act, and a resolution grants none. So the
    /// payment question opens one, and it is an ordinary `Pending::Priority`
    /// rather than a request of its own — the client draws it and the agent
    /// answers it already, and a question shaped like every other question
    /// needs no `VIEW_VERSION`. The *price* did, in the end
    /// ([`Self::payment_window`], `VIEW_VERSION` 24): a question that looks
    /// like every other question is exactly one nothing can tell apart from
    /// an empty priority, and the agent read it as one — it said yes to
    /// ward's tax, was handed the window, saw nothing castable and passed.
    /// What makes it a window and not priority is
    /// this field: `compute_legal` reads it and offers mana and nothing
    /// else, and passing closes the window instead of counting toward the
    /// round.
    ///
    /// It carries the player and the resolution the window was opened over,
    /// and not the price. The price is already in that resolution's
    /// `AwaitingOp::PlayerMayPay`, and a second copy of it here would be a
    /// number that could disagree with the one actually charged.
    #[cfg(feature = "test-support")]
    pub mana_window: Option<PaymentWindow>,
    #[cfg(not(feature = "test-support"))]
    mana_window: Option<PaymentWindow>,
    /// Journal sequence number up to which triggers were collected.
    #[cfg(feature = "test-support")]
    pub trigger_scan_seq: u64,
    #[cfg(not(feature = "test-support"))]
    trigger_scan_seq: u64,
    /// A cast/activation waiting for its target choice.
    pending_plan: Option<PlanKind>,
    /// Library tops at the start of a cast, activation or land play (CR 401.5).
    library_action_tops: Option<Vec<Option<ObjectId>>>,
    /// A player chosen for a pending loyalty `AnyPlayer` target.
    loyalty_player_choice: Option<PlayerId>,
    loyalty_paid: Option<crate::object::PaidRecord>,
    /// The seats named by a pending activation's target choice.
    ///
    /// Carried in a field for the reason [`Engine::activating_abilities`] is:
    /// `start_activation` is re-entered with the answer, and threading a
    /// second list through every caller of a function most of them pass
    /// nothing to buys nothing. It is taken at the top of that function, so
    /// an activation refused after `apply` set it cannot hand it on.
    activation_payment: Option<abilities::ActivationPayment<D>>,
    activation_mode: Option<abilities::ActivationMode>,
    activation_target_players: Vec<PlayerId>,
    /// The objects named for a pending activation's *cost* (CR 601.2h).
    ///
    /// The same bargain as `activation_target_players` one field up, and one
    /// step later in the same checklist: `apply` appends an answer and
    /// re-enters `start_activation`, which counts what is here against what
    /// the cost still wants and either asks again or pays. In the order the
    /// cost prints its parts, so the nth answer pays the nth asking part.
    ///
    /// Taken at the moment the cost is paid rather than at the top of
    /// `start_activation`, because unlike the seats it is being *accumulated*
    /// across several answers — clearing it on entry would ask the first
    /// question forever. Every path that can refuse the activation clears it
    /// on the way out.
    activation_cost_choices: Vec<Vec<ObjectId>>,
    /// The answer to a pending activation's **second** "target" question,
    /// once it has one (`Some(vec![])` is "up to one", answered with none).
    ///
    /// Accumulated rather than taken on entry, for `activation_cost_choices`'
    /// reason: `start_activation` is re-entered after the answer and must see
    /// it to move on to the cost. Cleared where a fresh activation begins and
    /// taken where the ability reaches the stack, so an activation refused
    /// in between cannot hand it to the next one.
    activation_second_targets: Option<SmallVec<[ObjectId; 1]>>,
    /// Who is activating, for a target question another seat may answer,
    /// and the seats that question named. Named as an activation starts,
    /// after the special actions and the prepared cast `start_activation`
    /// also carries (none of them an activation), and let go of where the
    /// ability reaches the stack, the loyalty path's included, or the
    /// activation is reversed. It is in the snapshot hash, so an activator
    /// left standing moved every hash after it.
    activation_target_choice: targeting::ActivationTargetChoice,
    /// A group of targets being chosen under a limit on its total
    /// ([`target_total`]), between one of its questions and the next. It
    /// belongs to the target question on the table and goes with it.
    target_total: Option<Box<target_total::TargetTotal>>,
    /// Incarnations fixed at target announcement, before cost payment.
    activation_target_references: crate::sources::TargetReferences,
    /// Whether a pending activation's **first** "target" question has its
    /// answer, which may be none at all for an "up to" (CR 115.6).
    ///
    /// A flag and not a look at the answer, because `start_activation` is
    /// re-entered through the cost question and the second instance with the
    /// chosen list in hand, and an empty list cannot tell "answered with
    /// nothing" from "not asked yet". Cleared where a fresh activation begins
    /// and where its cost is paid, for `activation_second_targets`' reason.
    activation_targets_answered: bool,
    /// The number a pending activation's counter cost was given (CR 601.2b).
    ///
    /// The third field in this family and the one asked *first*: a cost that
    /// says "remove any number of storage counters" names no number, and an
    /// X is announced before targets are chosen. `start_activation` asks for
    /// it, `apply` puts the answer here and re-enters, and the same number
    /// is both what `pay_cost` takes off the source and the `Amount::X`
    /// every effect of that ability reads back.
    ///
    /// Cleared where [`Engine::activation_cost_choices`] is — on a fresh
    /// press and on every path that refuses — for the same reason twice
    /// over: a stale answer here would pay the *next* activation's cost with
    /// the last one's number and never ask again.
    activation_x: Option<u32>,
    /// The graveyard an activation's targets come from, for "target cards
    /// from a single graveyard" (Unlicensed Hearse): asked as a
    /// `Pending::ChoosePlayer` before the targets, put here by the answer,
    /// and taken by the target question it narrows, so it never outlives
    /// the activation that asked for it.
    activation_graveyard: Option<PlayerId>,
    /// A target question asked one target at a time ([`related`]), while one
    /// of its steps stands.
    related: Option<Box<related::RelatedTargets>>,
    /// How this activation pays its Phyrexian symbols, one answer per
    /// symbol in the cost's order: `true` is 2 life, `false` its mana
    /// (CR 107.4f, announced by CR 601.2b through CR 602.2b). Asked after the
    /// X and before the targets, kept across the re-entries the later
    /// questions make, and taken when the cost is paid; cleared on a fresh
    /// press like [`Engine::activation_x`].
    activation_phyrexian: Vec<bool>,
    /// Settled `CostPart::Either` branches for an activation in progress (`true` = first, `false` = second).
    activation_either_branches: Vec<bool>,
    /// Chosen `(permanent, counter_kind)` pairs for `RemoveAnyCounter` / `RemoveAnyCounterX` activation costs.
    activation_counter_removals: Vec<(ObjectId, baylee_cards_dsl::CounterKind)>,
    /// Permanent chosen for the next counter removal while awaiting counter-kind disambiguation.
    activation_pending_counter_object: Option<ObjectId>,
    /// Announced CR 601.2d damage or counter shares for an activation in progress.
    activation_division: Vec<u32>,
    /// The ability list the next push to the stack should use instead of
    /// asking the source — read before its cost is paid, or carried on a
    /// trigger that is looking back in time.
    ///
    /// CR 602.2a puts an activated ability on the stack *before* its costs
    /// are paid; this engine pays first and pushes after, which is invisible
    /// until a cost moves the source. "Sacrifice this creature" does, and a
    /// card-backed object stops being a copy when it moves (CR 400.7) — so a
    /// Glasspool Mimic copying Werefox Bodyguard could no longer say what its
    /// own ability was by the time the ability existed. Carried here rather
    /// than threaded through four resumption points, the way
    /// [`Engine::loyalty_player_choice`] already is.
    ///
    /// The other filler is [`Engine::hand_over_trigger_abilities`]: a
    /// leaves-the-battlefield or dies trigger of a copy is collected after
    /// the copy has been given back (CR 603.10a), so the list has to travel
    /// with the trigger and be laid down here on the way to the stack.
    ///
    /// Keyed by the source it was read from, so an activation that is refused
    /// after setting it cannot lend its list to the next ability anything
    /// pushes.
    ///
    /// And emptied wherever an activation ends: the push takes it, and a
    /// mana ability (which resolves without the stack, CR 605.3b) and a
    /// reversal release it (`Engine::release_activation_capture`). So it is
    /// `Some` only while an activation is being made, which is how
    /// `Engine::fork_for` reads it. It used to outlive both, and the settled
    /// priority after any mana ability but a basic land type's (which taps
    /// without this checklist) was refused a fork.
    ///
    /// [`Engine::hand_over_trigger_abilities`]: crate::engine::Engine
    #[cfg(feature = "test-support")]
    pub activating_abilities: Option<(ObjectId, crate::object::AbilityList)>,
    #[cfg(not(feature = "test-support"))]
    activating_abilities: Option<(ObjectId, crate::object::AbilityList)>,
    /// The granted ability an activation is making, read before paying can
    /// remove its grantor; held and released with
    /// [`Engine::activating_abilities`].
    activating_grant: Option<(ObjectId, u32, crate::effects::GrantedAbility)>,
    /// What each seat may do beyond answering its own choices.
    ///
    /// Not game state: it never enters the snapshot hash and never changes
    /// during a game, because it is a statement about who is sitting there
    /// rather than about the board.
    capabilities: Vec<baylee_core::preset::SeatCapabilities>,
    /// Journal seq up to which as-it-enters modifiers were applied.
    entry_scan_seq: u64,
    /// The as-it-enters questions still owed to permanents that entered
    /// together, in the order they are asked: by seat in APNAP order, then
    /// in the order the permanents entered (CR 101.4). Step 0b applies every
    /// co-arrival's other replacements first and asks these one at a time
    /// ([`Self::apply_enter_modifiers`]).
    entry_questions: VecDeque<(ObjectId, PlayerId, progress::EntryAsk)>,
    /// Delayed actions come due, each with the player who controls it
    /// (CR 603.7d), which [`Self::process_delayed`] reads as it performs it.
    #[cfg(feature = "test-support")]
    pub delayed_queue: VecDeque<(PlayerId, crate::state::DelayedAction)>,
    #[cfg(not(feature = "test-support"))]
    delayed_queue: VecDeque<(PlayerId, crate::state::DelayedAction)>,
    /// Synthetic keyword-trigger effects by stack object (prowess).
    synthetic_fx: rustc_hash::FxHashMap<ObjectId, &'static [baylee_cards_dsl::Effect]>,
    /// A spell being cast step by step (modes/targets/X/kicker/pitch).
    #[cfg(feature = "test-support")]
    pub cast_wizard: Option<Box<cast_wizard::CastWizard>>,
    #[cfg(not(feature = "test-support"))]
    cast_wizard: Option<Box<cast_wizard::CastWizard>>,
    /// Triggers collected but not yet stacked (target choices first).
    #[cfg(feature = "test-support")]
    pub trigger_queue: VecDeque<trigger::PendingTrigger>,
    #[cfg(not(feature = "test-support"))]
    trigger_queue: VecDeque<trigger::PendingTrigger>,
    /// Every player still in the game accepted a draw offer (CR 104.4i).
    agreed_draw: bool,
    /// Per-seat automation: when to offer priority, which yes/no
    /// questions to answer without asking (see `choice::Automation`).
    automation: Vec<crate::choice::SeatAutomation>,
    /// The detector's saved signature, suppression state and diagnostic count.
    /// Checkpoints and forks retain this unit without resetting its watch.
    loop_control: D,
}

/// A distinguishing tag per priority-hold shape, including its payload —
/// two holds of the same kind with different conditions are different
/// engine states.
fn hold_tag(hold: crate::choice::PriorityHold) -> u64 {
    use crate::choice::PriorityHold as H;
    match hold {
        H::Always => 1,
        H::PassWhenNothingToDo => 2,
        H::UntilStackEmpty { depth } => 3 ^ (u64::from(depth) << 8),
        H::UntilTopOfStack { object } => 4 ^ (u64::from(object.slot()) << 8),
        H::UntilEndOfTurn { turn } => 5 ^ (u64::from(turn) << 8),
    }
}

/// Per-player target announcement state for
/// [`baylee_cards_dsl::TargetSpec::ObjectOfEachOpponent`] and
/// [`baylee_cards_dsl::TargetConstraint::OnePerPlayer`], asked one seat at a
/// time (CR 601.2c, CR 115.1).
#[derive(Clone, Debug, Hash)]
pub(super) struct PerOpponent {
    /// The spec being answered.
    spec: baylee_cards_dsl::TargetSpec,
    /// The answers so far, in the order the seats were asked.
    gathered: SmallVec<[ObjectId; 2]>,
    /// The seats not yet asked about.
    remaining: Vec<PlayerId>,
    /// Minimum targets required for each seat (`0` = optional, `1` = mandatory).
    min_per_player: u32,
    /// Seat currently being prompted (recorded into `groups` on answer).
    current: Option<PlayerId>,
    /// Player group bound to each target in `gathered` (populated where
    /// `use_zone_group` is set).
    groups: SmallVec<[PlayerId; 4]>,
    /// When `true`, filter candidates via `eval::same_controller_group` and
    /// record each answer's player; when `false`, filter by battlefield
    /// `o.controller` and record nobody
    /// ([`Self::for_each_opponent`] below rules revision 6).
    use_zone_group: bool,
    /// Who answers each prompt.
    chooser: PlayerId,
}

impl PerOpponent {
    /// A trigger's "for each opponent, [up to one] target creature that player
    /// controls". The player each target was chosen for stays with it, so
    /// it is illegal once somebody else controls it (CR 608.2b) and a copy's
    /// new target is that player's too (CR 707.10c, 115.7d).
    ///
    /// `COMPAT(rules_revision 6)`: below it (`revision`) a trigger recorded
    /// no player for its targets.
    fn for_each_opponent(
        spec: baylee_cards_dsl::TargetSpec,
        remaining: Vec<PlayerId>,
        min: u8,
        chooser: PlayerId,
        revision: u16,
    ) -> Self {
        Self {
            spec,
            gathered: SmallVec::new(),
            remaining,
            // COMPAT(rules_revision 9): each opponent could be skipped.
            min_per_player: u32::from(revision >= 9 && min > 0),
            current: None,
            groups: SmallVec::new(),
            use_zone_group: revision >= 6,
            chooser,
        }
    }

    fn one_per_player(
        spec: baylee_cards_dsl::TargetSpec,
        remaining: Vec<PlayerId>,
        min: u8,
        chooser: PlayerId,
    ) -> Self {
        Self {
            spec,
            gathered: SmallVec::new(),
            remaining,
            min_per_player: u32::from(min > 0),
            current: None,
            groups: SmallVec::new(),
            use_zone_group: true,
            chooser,
        }
    }

    fn record_answer(&mut self, targets: &[ObjectId]) {
        let seat = self.current.take();
        for &id in targets {
            self.gathered.push(id);
            if self.use_zone_group
                && let Some(p) = seat
            {
                self.groups.push(p);
            }
        }
    }
}

/// What a `Pending::ChooseTargets` is targeting for.
#[derive(Clone, Debug)]
enum PlanKind {
    /// A preset Battle's entry designation, postponed until mulligans end.
    EntryBattleProtector {
        battle: baylee_core::ids::DamageSourceRef,
    },
    /// Choose a new protector for this exact battle during state-based actions.
    BattleProtector {
        battle: baylee_core::ids::DamageSourceRef,
    },
    /// Activating an ability.
    ActivateAbility {
        /// Source permanent.
        source: ObjectId,
        /// Ability index.
        ability_index: u32,
    },
    /// Putting a triggered ability on the stack.
    Trigger {
        /// Source permanent.
        source: ObjectId,
        /// Ability index.
        ability_index: u32,
        /// The mode already chosen, for a modal trigger (CR 603.3c).
        ///
        /// Carried on the plan rather than read back off the queue when the
        /// answer arrives: the queue's front is what this plan is *about*,
        /// but nothing in the type says so, and a mode read off the wrong
        /// entry resolves the wrong half of a card.
        mode: Option<u8>,
        /// "For each opponent, … target … that player controls": the
        /// opponents still to be asked and the targets gathered so far.
        /// `None` for every other trigger.
        per_opponent: Option<Box<PerOpponent>>,
    },
    /// A trigger's second instance of "target", asked once the trigger is on
    /// the stack with its first (Ravager of the Fells).
    TriggerSecondTarget {
        /// The triggered ability on the stack.
        on_stack: ObjectId,
        /// Per-player targeting state when the second clause uses `OnePerPlayer`.
        per_opponent: Option<Box<PerOpponent>>,
    },
    /// A triggered ability's CR 601.2d damage or counter division, asked target
    /// by target once it is on the stack with its targets.
    DivideDamage {
        /// Whether damage or counters are being divided.
        kind: division::DividedKind,
        /// The triggered ability on the stack.
        on_stack: ObjectId,
        /// Its targets, in the order they were chosen.
        targets: SmallVec<[ObjectId; 2]>,
        /// The shares given so far, one per target from the first.
        shares: Vec<u32>,
        /// Total damage or counters divided.
        total: u32,
    },
    /// An activated or loyalty ability's CR 601.2d damage or counter division,
    /// asked after targets are chosen and before costs are paid.
    DivideActivation {
        /// Source permanent or card of the ability.
        source: ObjectId,
        /// Ability index on `source`.
        ability_index: u32,
        /// Chosen target objects.
        targets: SmallVec<[ObjectId; 2]>,
        /// Chosen target players, if any.
        target_players: Vec<PlayerId>,
    },
    /// Optional tapped entry that also grants player counters.
    EntryCounters {
        /// Exact entering object, retained by the entry pipeline.
        object: ObjectId,
        /// Player counter kind.
        kind: baylee_cards_dsl::CounterKind,
        /// Counters received on acceptance.
        amount: u16,
    },
    /// A shockland entry choice (pay life or enter tapped).
    EntryTap {
        /// The entering land.
        object: ObjectId,
        /// Life to pay.
        amount: u16,
    },
    /// A reveal land is asking which card from hand to show (CR 701.20a),
    /// with naming nothing as the way to decline.
    EntryReveal {
        /// The entering land.
        object: ObjectId,
        /// The control alternative already satisfies this replacement.
        untapped_without_reveal: bool,
    },
    /// A clone choosing what to copy as it enters.
    CopyOnEnter {
        /// The entering permanent.
        object: ObjectId,
        /// Whether the permanent is still on its way in.
        ///
        /// CR 614.12a makes this choice one that is taken **before** the
        /// permanent enters, so a permanent *spell* is asked while it is
        /// still on the stack and the answer owes it the move onto the
        /// battlefield. Every other door — reanimation, a search, a token
        /// copy — is still asked one step after it arrived, and there the
        /// move has already happened.
        ///
        /// It is a field on the plan rather than a second variant because
        /// the question, its options and its answer are the same in both
        /// cases; only who performs the move differs, and a reader of the
        /// answer should have to see which it is.
        before_entry: bool,
    },
    /// Choosing a creature type as a permanent enters (Roaming Throne).
    ChooseSubtype {
        /// The entering permanent.
        object: ObjectId,
    },
    /// Ordered entry choices, with the first answer retained for the second.
    ChooseTwoBasicLandTypes {
        object: ObjectId,
        first: Option<baylee_core::ids::SubtypeId>,
    },
    /// Choosing an opponent as a permanent enters (Black Vise).
    ChooseOpponent {
        /// The entering permanent.
        object: ObjectId,
    },
    /// Choosing an opponent whose hand to look at as a permanent enters
    /// (*Anointed Peacekeeper*, *Sorcerous Spyglass*).
    EntryLookAtOpponentHand,
    /// Confirming private inspection of an opponent's hand as a permanent enters.
    EntryFinishLookAtHand,
    /// Choosing a card name as a permanent enters (Pithing Needle).
    ChooseCardName {
        /// The entering permanent.
        object: ObjectId,
    },
    /// Choosing a card type as a permanent enters (Serra's Emissary).
    ChooseCardType {
        /// The entering permanent.
        object: ObjectId,
    },
    /// Choosing a color as a permanent enters (Uncharted Haven).
    ///
    /// `Pending::ChooseColor` is asked for two different reasons — this, and
    /// a mana ability picking a colour as it resolves — and this plan is
    /// what tells them apart. Without it the entry-time answer would reach
    /// the resolution handler and take a `Resolution` that is not there.
    ChooseColor {
        /// The entering permanent.
        object: ObjectId,
    },
    /// Choosing which color a land's own basic types make (CR 305.6).
    ///
    /// The third reason `Pending::ChooseColor` is asked, and the one with no
    /// `Resolution` behind it at all: a mana ability uses no stack, and this
    /// one is not even printed on a card — it is the rule the land's type
    /// line gives it. The land is already tapped when this plan is set, so
    /// the answer only has to say which mana the tap made.
    IntrinsicMana {
        /// The land that was tapped.
        source: ObjectId,
    },
    /// Choosing what unspent mana becomes instead of being lost as a step
    /// ends (`Modifier::UnspentManaBecomes`, CR 616.1).
    UnspentMana {
        /// Whose mana it is.
        player: PlayerId,
        /// The type they are asked about.
        color: baylee_core::mana::ManaColor,
        /// What has been answered before, theirs and others'.
        said: crate::state::ManaTurns,
    },
    /// Choosing which land face of an MDFC to play (pathways).
    PlayLandFace {
        /// The card being played.
        card: ObjectId,
    },
    /// Miracle offer for a drawn card (CR 702.94).
    Miracle {
        /// The drawn card.
        card: ObjectId,
    },
    /// A discovered card offered for a cast without paying its mana cost
    /// (CR 701.57a); no puts it into its owner's hand.
    Discovered {
        /// The card, in exile.
        card: ObjectId,
    },
    /// A commander offered its way back to the command zone (CR 903.9a).
    CommanderZone {
        /// The commander card, in a graveyard or in exile.
        card: ObjectId,
    },
    /// A turn that would begin, offered to one of its player's skip
    /// replacements (`ReplacementRule::SkipTurnToUntapSelf`, CR 614.10).
    SkipTurn {
        /// The tapped permanent asked about.
        source: ObjectId,
        /// Those already declined for this same turn: each replacement gets
        /// one opportunity at the event (CR 614.5).
        declined: Vec<ObjectId>,
    },
    /// A question about a waiting draw outside any resolution (the draw
    /// step's own, CR 504.1, or one queued where nothing could ask): a
    /// skip, a dredge, an order, a discard or a Lamp's bottom
    /// (`state::draw_offer`). What the draw has been through is
    /// `GameState::draw_front`.
    SkipDraw {
        /// The question asked.
        source: crate::state::DrawReplacement,
    },
    /// Which complete replacement applies to the front waiting life gain.
    LifeGainReplacement,
    /// Whether the tokens an event outside a resolution creates are replaced
    /// (`resolve::token_offer::settle_owed`).
    OwedTokens,
    /// Target choice for a synthetic trigger (granted triggered ability).
    SyntheticTriggerTarget {
        /// The queued trigger.
        trigger: crate::trigger::PendingTrigger,
        /// A reflexive trigger's `TargetSpec::ObjectOfEachOpponent`, asked
        /// one opponent at a time as the printed path asks it (The Balrog of
        /// Moria); `None` for the one-object question.
        per_opponent: Option<Box<PerOpponent>>,
    },
    /// The untap step's own determination (CR 502.3), waiting for the
    /// active player to say which permanents stay tapped.
    /// Carries any teammate's completed decisions until both have chosen.
    UntapChoice(Vec<ObjectId>),
    /// Replacement decisions for the already determined simultaneous untap.
    UntapReplacements(progress::untap_replacements::UntapBatch),
    /// The same determination under untap limits (`Modifier::UntapAtMost`),
    /// waiting for the active player to name what untaps
    /// (`ChoicePrompt::Untap`), one answer at a time.
    UntapLimit {
        /// What stays tapped by the player's own answer to the
        /// `ChoicePrompt::LeaveTapped` question before it.
        kept: Vec<ObjectId>,
        /// What earlier answers named to untap.
        chosen: Vec<ObjectId>,
    },
    /// The attacking player naming the band an attacker with banding
    /// forms (`ChoicePrompt::Band`, CR 508.1e).
    Band {
        /// The attacker with banding asked about.
        leader: ObjectId,
    },
    /// Choosing untapped permanents to tap for a block declaration's tap cost
    /// (Hollow Warrior, CR 509.1d).
    BlockTapCost(Box<attack_sacrifice::BlockTapWork>),
    /// Camouflage's piles, filled one question at a time by a defending
    /// player instead of declaring blockers.
    CamouflagePiles {
        /// The defending player dividing.
        defending: PlayerId,
        /// The piles named so far.
        piles: Vec<Vec<ObjectId>>,
        /// How many piles there are.
        of: u8,
    },
    /// A player dividing one creature's combat damage
    /// (`NumberPrompt::CombatDamage`), share by share.
    CombatDamage {
        /// What is divided, among what, and by whom.
        owed: crate::combat::OwedDivision,
        /// The shares given so far, one per recipient from the first.
        shares: Vec<i16>,
    },
    /// Choosing whether `attacker` assigns combat damage as though unblocked
    /// (`Modifier::MayAssignCombatDamageAsThoughUnblocked`, CR 510.1c).
    CombatUnblockedDamage {
        /// The blocked attacker whose combat damage assignment is asked about.
        attacker: ObjectId,
    },
    /// A loyalty ability waiting for its target player.
    LoyaltyPlayer {
        /// The walker.
        source: ObjectId,
        /// Ability index.
        ability_index: u32,
    },
    /// A draw offer working its way around the table (CR 104.4i).
    DrawOffer {
        /// Who offered the draw.
        proposer: PlayerId,
        /// Players not yet asked.
        remaining: Vec<PlayerId>,
        /// The decision the offer interrupted, restored on a refusal.
        resume: Box<Pending>,
    },
    /// An activation waiting for its single mode before targets or payment.
    ModalActivation {
        source: ObjectId,
        ability_index: u32,
    },
    /// A modal trigger waiting for its mode choice.
    ModalTrigger {
        /// The source permanent.
        source: ObjectId,
        /// Ability index.
        ability_index: u32,
    },
    /// An activation waiting for the number its counter cost asks for.
    ///
    /// Carries nothing but the ability, because it is the *first* question
    /// an activation asks: no target has been chosen yet and no cost answer
    /// has been given, so there is nothing else to hand back on the
    /// re-entry.
    ChooseActivationX {
        /// The permanent whose ability is being activated.
        source: ObjectId,
        /// Ability index.
        ability_index: u32,
    },
    /// An activation asking which graveyard or controller group its targets
    /// come from, before it asks for them. Carries only the ability, for
    /// [`PlanKind::ChooseActivationX`]'s reason.
    ChooseActivationGraveyard {
        /// The object whose ability is being activated.
        source: ObjectId,
        /// Ability index.
        ability_index: u32,
    },
    /// An activation asking which controller/graveyard group its second
    /// target clause comes from (`TargetConstraint::SameController`).
    ChooseActivationSecondGroup {
        /// The permanent whose ability is being activated.
        source: ObjectId,
        /// Ability index.
        ability_index: u32,
        /// The first instance's targets, already chosen.
        targets: SmallVec<[ObjectId; 2]>,
        /// The first instance's seats, put back before the re-entry.
        target_players: Vec<PlayerId>,
    },
    /// A triggered ability asking which controller/graveyard group its first
    /// target clause comes from (`TargetConstraint::SameController`).
    ChooseTriggerTargetGroup {
        /// Source permanent.
        source: ObjectId,
        /// Ability index.
        ability_index: u32,
        /// Chosen mode for a modal trigger, if any.
        mode: Option<u8>,
    },
    /// A synthetic trigger asking which controller/graveyard group its target
    /// clause comes from (`TargetConstraint::SameController`).
    ChooseSyntheticTriggerGroup {
        /// The queued synthetic trigger.
        trigger: crate::trigger::PendingTrigger,
    },
    /// A triggered ability on the stack asking which controller/graveyard
    /// group its second target clause comes from (`TargetConstraint::SameController`).
    ChooseTriggerSecondGroup {
        /// The triggered ability on the stack.
        on_stack: ObjectId,
    },
    /// An activation asking whether its next Phyrexian symbol is paid with
    /// 2 life (yes) or with its mana (no) — asked only where both can be
    /// paid. Carries only the ability, for [`PlanKind::ChooseActivationX`]'s
    /// reason: it is asked before the targets.
    ChoosePhyrexianLife {
        /// The object whose ability is being activated.
        source: ObjectId,
        /// Ability index.
        ability_index: u32,
    },
    /// An activation asking whether its next [`baylee_cards_dsl::CostPart::Either`]
    /// pays its first (`true`) or second (`false`) branch (`CR 118.8`).
    ChooseActivationCostBranch {
        /// The object whose ability is being activated.
        source: ObjectId,
        /// Ability index.
        ability_index: u32,
    },
    /// An activation waiting for the targets of its second instance of the
    /// word "target" (CR 601.2c, CR 115.3).
    ///
    /// Carries the first instance's answer back for `PayActivationCost`'s
    /// reason: `start_activation` is re-entered with it, and the seats are
    /// taken out of the engine on entry.
    ActivateAbilitySecondTargets {
        /// The permanent whose ability is being activated.
        source: ObjectId,
        /// Ability index.
        ability_index: u32,
        /// The first instance's targets, already chosen.
        targets: SmallVec<[ObjectId; 2]>,
        /// The first instance's seats, put back before the re-entry.
        target_players: Vec<PlayerId>,
    },
    /// An activation waiting for one of its cost's answers (CR 601.2h).
    ///
    /// The whole answered half of the activation travels on the plan,
    /// because `start_activation` takes `activation_target_players` out of
    /// the engine at its first statement — an activation refused further
    /// down must not leave it standing for the next one — so a re-entry that
    /// did not carry the seats back would drop every "target player" an
    /// ability had already been pointed at.
    PayActivationCost {
        /// The permanent whose ability is being activated.
        source: ObjectId,
        /// Ability index.
        ability_index: u32,
        /// The targets already chosen (CR 601.2c comes first).
        targets: SmallVec<[ObjectId; 2]>,
        /// The seats already chosen, put back before the re-entry.
        target_players: Vec<PlayerId>,
        /// Remaining objects in a counted cost, including the current page.
        remaining: Option<u32>,
        /// Earlier pages of this one cost; nothing has been paid yet.
        chosen: Vec<ObjectId>,
    },
    /// An activation waiting for a permanent to remove a counter from (`CostPart::RemoveAnyCounter`).
    PayActivationCounterObject {
        /// The permanent whose ability is being activated.
        source: ObjectId,
        /// Ability index.
        ability_index: u32,
        /// The targets already chosen.
        targets: SmallVec<[ObjectId; 2]>,
        /// The seats already chosen.
        target_players: Vec<PlayerId>,
    },
    /// An activation waiting for which counter kind to remove from the chosen permanent.
    PayActivationCounterKind {
        /// The permanent whose ability is being activated.
        source: ObjectId,
        /// Ability index.
        ability_index: u32,
        /// The targets already chosen.
        targets: SmallVec<[ObjectId; 2]>,
        /// The seats already chosen.
        target_players: Vec<PlayerId>,
    },
    /// A resolved spell still on the stack, waiting for its controller to
    /// say which of its competing endings applies (CR 616.1e).
    SpellEnding {
        /// The spell.
        spell: ObjectId,
    },
    /// The triggers at the queue's front, which its controller is putting
    /// in the order they go on the stack (CR 603.3b).
    TriggerOrder,
    /// A trigger's third instance of "target", asked once the trigger is on
    /// the stack with its first two (*Cone of Flame*-style triggered chains).
    TriggerThirdTarget {
        /// The triggered ability on the stack.
        on_stack: ObjectId,
        /// Per-player targeting state when the third clause uses `OnePerPlayer`.
        per_opponent: Option<Box<PerOpponent>>,
    },
    /// A triggered ability on the stack asking which controller/graveyard
    /// group its third target clause comes from (`TargetConstraint::SameController`).
    ChooseTriggerThirdGroup {
        /// The triggered ability on the stack.
        on_stack: ObjectId,
    },
    /// An activation asking which controller/graveyard group its third
    /// target clause comes from (`TargetConstraint::SameController`).
    ChooseActivationThirdGroup {
        /// The permanent whose ability is being activated.
        source: ObjectId,
        /// Ability index.
        ability_index: u32,
        /// The first instance's targets, already chosen.
        targets: SmallVec<[ObjectId; 2]>,
        /// The first instance's seats, put back before the re-entry.
        target_players: Vec<PlayerId>,
    },
    /// An activation waiting for the targets of its third instance of the
    /// word "target" (CR 601.2c, CR 115.3).
    ActivateAbilityThirdTargets {
        /// The permanent whose ability is being activated.
        source: ObjectId,
        /// Ability index.
        ability_index: u32,
        /// The first instance's targets, already chosen.
        targets: SmallVec<[ObjectId; 2]>,
        /// The first instance's seats, put back before the re-entry.
        target_players: Vec<PlayerId>,
    },
    /// An activation whose cost would return a commander to its owner's
    /// hand (ninjutsu, "Return ~ to its owner's hand:", "Return a creature
    /// you control"), waiting for that owner to say whether it goes to the
    /// command zone instead (CR 903.9b; rules revision 1 on). The answer
    /// waits in `GameState::commander_redirect` for the payment to spend,
    /// and the activation re-enters where it was.
    ActivationCommander {
        /// Who is activating; the owner answering may be another seat.
        activator: PlayerId,
        /// The object whose ability is being activated.
        source: ObjectId,
        /// Ability index.
        ability_index: u32,
        /// The targets already chosen.
        targets: SmallVec<[ObjectId; 2]>,
        /// The seats already chosen, put back before the re-entry.
        target_players: Vec<PlayerId>,
        /// The price a payment window locked, re-entered as it was.
        locked_price: Option<(abilities::ActivationPrice, baylee_core::mana::ManaCost, u32)>,
        /// The commander asked about.
        card: ObjectId,
    },
    /// A rebounding card at its owner's upkeep (CR 702.88a, "you may cast
    /// this card from exile without paying its mana cost") or a suspended one
    /// whose last time counter was removed (CR 702.62a, "you may play it
    /// without paying its mana cost if able"), offered from rules revision 2:
    /// yes casts it, no leaves it in exile.
    ExileFreeCast {
        /// The card, in exile.
        card: ObjectId,
        /// Whether suspend casts it, so a creature spell gains haste
        /// (CR 702.62a).
        from_suspend: bool,
    },
    /// The first head's cleanup selection, pending the second head's.
    CleanupDiscard(Vec<ObjectId>),
    /// Unpublished cleanup choices in an Archenemy turn.
    TeamDiscard(Vec<(PlayerId, Vec<ObjectId>)>),
}

impl<L: CardLookup> Engine<L> {
    /// Creates a game from a preset. Every seat is asked its mulligan at
    /// once; [`Engine::pending`] shows the first seat's.
    ///
    /// # Errors
    /// [`EngineError::Setup`] for invalid presets or unknown cards.
    pub fn new(preset: &GamePreset, lookup: L) -> Result<Self, EngineError> {
        Self::with_detection(preset, lookup)
    }
}

impl<L: CardLookup, D: LoopDetection> Engine<L, D> {
    /// Creates a game with the statically selected loop capability `D`.
    /// The preset must name a matching policy; no implicit fallback is allowed.
    ///
    /// # Errors
    /// [`EngineError::Setup`] for invalid presets or unknown cards;
    /// [`EngineError::UnsupportedLoopPolicy`] for a policy that does not match `D`.
    pub fn with_detection(preset: &GamePreset, lookup: L) -> Result<Self, EngineError> {
        if !D::supports(preset.house_rules.loop_policy) {
            return Err(EngineError::UnsupportedLoopPolicy);
        }
        // Every card the game reads is the one its rules revision names.
        let lookup = crate::state::RevisedLookup {
            inner: lookup,
            revision: preset.house_rules.rules_revision,
        };
        let state = GameState::from_preset(preset, &lookup)?;
        let trigger_scan_seq = state.journal.last_seq();
        let opening_seat = state.archenemy().unwrap_or(PlayerId::new(0));
        let mut engine = Self {
            lookup,
            capabilities: preset.seats.iter().map(|s| s.capabilities).collect(),
            mulligans: Some(mulligan::open(
                &state.rng,
                state.players.len(),
                &preset.house_rules,
            )),
            automation: vec![crate::choice::SeatAutomation::default(); state.players.len()],
            loop_control: D::default(),
            house_rules: preset.house_rules.clone(),
            state,
            pending: Pending::Mulligan {
                player: opening_seat,
                taken: 0,
                next_is_free: preset
                    .house_rules
                    .opening_for(opening_seat.get())
                    .free_mulligans
                    > 0,
                can_take: true,
            },
            passes: 0,
            priority_holder: None,
            resolve_next: false,
            regrant_priority: None,
            combat_declared: CombatDeclared::None,
            cleanup: Cleanup::Due,
            loyalty_used_this_turn: Vec::new(),
            awaiting_answer: true,
            resolution: None,
            effect_plays: Vec::new(),
            player_control: player_control::PlayerControl::default(),
            combat_damage: None,
            attack_sacrifice: None,
            mana_window: None,
            trigger_scan_seq,
            pending_plan: None,
            library_action_tops: None,
            agreed_draw: false,
            loyalty_player_choice: None,
            loyalty_paid: None,
            activation_payment: None,
            activation_mode: None,
            activation_target_players: Vec::new(),
            activation_second_targets: None,
            activation_target_choice: targeting::ActivationTargetChoice::default(),
            target_total: None,
            activation_target_references: crate::sources::TargetReferences::default(),
            activation_targets_answered: false,
            activation_cost_choices: Vec::new(),
            activation_x: None,
            activation_graveyard: None,
            related: None,
            activation_phyrexian: Vec::new(),
            activation_either_branches: Vec::new(),
            activation_counter_removals: Vec::new(),
            activation_pending_counter_object: None,
            activation_division: Vec::new(),
            activating_abilities: None,
            activating_grant: None,
            entry_scan_seq: 0,
            entry_questions: VecDeque::new(),
            delayed_queue: VecDeque::new(),
            synthetic_fx: rustc_hash::FxHashMap::default(),
            cast_wizard: None,
            trigger_queue: VecDeque::new(),
        };
        // Every seat, not just the first: a permanent the preset put on the
        // battlefield was there before anybody's turn began, and a seat that
        // has not had a turn yet would otherwise measure against zero and
        // find its whole opening board asleep.
        let stamp = engine.state.timestamp;
        for player in &mut engine.state.players {
            player.turn_start_timestamp = stamp;
        }
        // Every seat is asked its mulligan now and is shown its hand and the
        // board with the question, but the engine's loop, whose first step
        // refreshes the projection, does not run until the window closes.
        // What the preset dealt moved the projection's inputs: a starting
        // battlefield, and a card defining its own power and toughness drawn
        // into an opening hand. An Ashaya in hand with two Forests out was
        // asked about as the 0/0 its card prints. And a starting
        // battlefield's static abilities apply from the moment it is there
        // (CR 604.2), not from turn 1: the loop registers them in the same
        // first step, so they are registered here too, or every hand is
        // kept beside a board shown without them.
        engine.sync_static_effects();
        // The starting battlefield was put onto the battlefield, as a card a
        // player begins the game with there is (CR 103.6a), and what is put
        // there gets its as-it-enters replacements (CR 614.1c), a
        // planeswalker's loyalty among them (CR 306.5b). The loop gave them
        // only once the mulligans were over, so every seat kept a hand
        // beside a walker with no loyalty on it (#304). The ones that need nobody's answer
        // are applied here, over the statics just registered (a counter
        // doubler on the starting battlefield has its say); the ones that ask
        // wait in `entry_questions` for the loop's first pass, because every
        // seat is deciding its mulligan now and a question here would take
        // that one's place.
        if engine.scan_arrivals() {
            engine.sync_static_effects();
        }
        engine.state.refresh_characteristics();
        if let Some(scenario) = preset.house_rules.scenario.as_ref() {
            engine.apply_scenario_setup(scenario);
        }
        Ok(engine)
    }

    fn apply_scenario_setup(&mut self, scenario: &baylee_core::preset::ScenarioSetup) {
        let sick_ids: Vec<ObjectId> = scenario
            .starting_summoning_sick
            .iter()
            .filter_map(|slot| {
                let owner = PlayerId::new(u8::try_from(slot.seat).ok()?);
                // phasing: setup slots index each owner's full starting battlefield.
                self.state
                    .zones
                    .list(ZoneLocation::Battlefield)
                    .iter()
                    .copied()
                    .filter(|&id| self.state.object(id).is_some_and(|o| o.owner == owner))
                    .nth(slot.permanent)
            })
            .collect();
        if scenario.skip_mulligans || scenario.start_step.is_some() {
            self.mulligans = None;
            self.begin_turn(true);
            if let Some(start_step) = scenario.start_step {
                let (phase, step) = match start_step {
                    baylee_core::preset::ScenarioStartStep::FirstMain => {
                        (Phase::FirstMain, Step::Main)
                    }
                    baylee_core::preset::ScenarioStartStep::CombatBegin => {
                        (Phase::Combat, Step::CombatBegin)
                    }
                };
                self.begin_step(phase, step);
            }
            for id in sick_ids {
                self.state.timestamp += 1;
                let ts = self.state.timestamp;
                if let Some(obj) = self.state.object_mut(id) {
                    obj.controlled_since = ts;
                }
            }
            self.trigger_scan_seq = self.state.journal.last_seq();
            self.state.refresh_characteristics();
            self.awaiting_answer = false;
            self.run_until_choice();
        } else {
            for id in sick_ids {
                self.state.timestamp += 1;
                let ts = self.state.timestamp;
                if let Some(obj) = self.state.object_mut(id) {
                    obj.controlled_since = ts;
                }
            }
            self.state.refresh_characteristics();
        }
    }

    /// The current pending request.
    #[must_use]
    pub fn pending(&self) -> &Pending {
        &self.pending
    }

    /// The object a card-name choice is asked for: what the test kit answers it with.
    #[cfg(any(test, feature = "test-support"))]
    #[doc(hidden)]
    #[must_use]
    pub fn card_name_chooser(&self) -> Option<ObjectId> {
        match self.pending_plan {
            Some(PlanKind::ChooseCardName { object }) => Some(object),
            _ => None,
        }
    }

    /// The ballots of the vote in progress, in the order they were cast,
    /// and nothing outside one. Public to every seat: each vote is announced
    /// as it is cast (CR 608.2d), in turn order (CR 701.38a).
    #[must_use]
    pub fn ballots(&self) -> &[resolve::Ballot] {
        match self.resolution.as_ref().and_then(|r| r.awaiting.as_ref()) {
            Some(resolve::AwaitingOp::Vote(vote)) => vote.ballots(),
            _ => &[],
        }
    }

    /// Publicly announced named-option ballots for an `Effect::Vote` in progress
    /// (`&[]` outside such a vote or while `secret: true` is in progress).
    #[must_use]
    pub fn option_ballots(&self) -> &[resolve::OptionBallot] {
        match self.resolution.as_ref().and_then(|r| r.awaiting.as_ref()) {
            Some(resolve::AwaitingOp::OptionVote(vote)) => vote.ballots(),
            _ => &[],
        }
    }

    /// Choices already made by earlier players during a sequential APNAP
    /// selection whose outcome happens simultaneously once every player has
    /// chosen (CR 101.4b, CR 101.4d). Empty outside such a selection.
    #[must_use]
    pub fn held_choices(&self) -> Vec<resolve::HeldChoice> {
        self.resolution
            .as_ref()
            .map_or_else(Vec::new, |res| res.held_choices(&self.state))
    }

    /// Cards privately inspected during the current filtered selection,
    /// including cards that cannot be selected. Hosts must apply the same
    /// entitlement as `information_pending_for` before exposing this slice.
    #[must_use]
    pub fn inspected_cards(&self) -> &[ObjectId] {
        if let Some(aura) = self
            .resolution
            .as_ref()
            .and_then(|res| res.inspected_aura_for(&self.state, self.pending.asked()))
        {
            return std::slice::from_ref(aura);
        }
        if let Some(cards) = self
            .resolution
            .as_ref()
            .and_then(|res| res.at_stake(&self.state, self.pending.asked()))
        {
            return cards;
        }
        if !matches!(self.pending, Pending::ChooseCards { .. }) {
            return &[];
        }
        match self
            .resolution
            .as_ref()
            .and_then(|r| r.awaiting.as_ref())
            .map(resolve::AwaitingOp::search_operation)
        {
            Some(
                resolve::AwaitingOp::PrivateHandDiscard { inspected, .. }
                | resolve::AwaitingOp::SearchLibrary { inspected, .. }
                | resolve::AwaitingOp::SearchTakeover { inspected, .. },
            ) => inspected,
            Some(
                resolve::AwaitingOp::DigRest { rest, .. }
                | resolve::AwaitingOp::PeekAndRevealOp { looked: rest, .. },
            ) => rest,
            Some(
                resolve::AwaitingOp::Hideaway { looked }
                | resolve::AwaitingOp::LookedCardToExile { looked, .. }
                | resolve::AwaitingOp::ManifestDread { looked },
            ) => looked,
            Some(
                resolve::AwaitingOp::TakeTop { looked, .. }
                | resolve::AwaitingOp::RestTop { looked, .. },
            ) => looked,
            Some(resolve::AwaitingOp::PickEach(picking)) => picking.looked(),
            _ => &[],
        }
    }

    /// Read-only state access (tests, debugging, dev mode).
    #[must_use]
    pub fn state(&self) -> &GameState {
        &self.state
    }

    /// The seat inside a CR 605.3a payment window and the generic mana it was
    /// asked for, if such a window is open.
    ///
    /// The window is an ordinary `Pending::Priority` — that is what lets the
    /// client draw it and the agent answer it with no new question shape — so
    /// nothing about the offer says *why* the seat is holding priority with
    /// nothing castable. This is the why, and it exists to be projected:
    /// a seat that has just said it will pay is owed the number it said yes
    /// to, and without it the only readings available are "there is nothing
    /// to do here" and a guess.
    ///
    /// The price is read back out of the operation the window is holding
    /// rather than stored beside it, for the reason written on the field: a
    /// second copy is a number that can disagree with the one actually
    /// charged.
    ///
    /// It used to have to be *gated* on the window as well, because the
    /// shared resolution slot is suspended with `PlayerMayPay` for the whole
    /// of the yes-or-no question too — so reading the operation alone
    /// reported a debt while the seat was still being asked whether it wanted
    /// one. There is no such moment to confuse this with any more: a
    /// resolution only reaches this field once the seat has said yes (#167).
    #[must_use]
    pub fn payment_window(&self) -> Option<(PlayerId, baylee_core::mana::ManaPayment)> {
        use baylee_core::mana::ManaPayment;
        let window = self.mana_window.as_ref()?;
        match &window.suspended {
            PaymentContinuation::LandMana(_) => None,
            PaymentContinuation::GrantedAction { cost, .. }
            | PaymentContinuation::Cast { cost, .. }
            | PaymentContinuation::Miracle { cost, .. } => {
                Some((window.player, ManaPayment::Fixed(*cost)))
            }
            PaymentContinuation::AttackTax { taxes, .. }
            | PaymentContinuation::BlockTax { taxes, .. } => Some((
                window.player,
                ManaPayment::Fixed(taxes.of(window.player).mana),
            )),
            PaymentContinuation::Activation(payment) => {
                Some((window.player, ManaPayment::Fixed(payment.cost.mana)))
            }
            PaymentContinuation::AssistMana(wizard) => Some((
                window.player,
                ManaPayment::Variable {
                    min: 0,
                    max: self.wizard_paid(wizard).generic_total(),
                },
            )),
            PaymentContinuation::Tax(resolution) => match resolution.awaiting {
                Some(crate::resolve::AwaitingOp::PlayerMayPay { player, cost, .. })
                    if player == window.player =>
                {
                    Some((player, ManaPayment::Fixed(cost)))
                }
                Some(crate::resolve::AwaitingOp::ManaForDamage { player, amount }) => Some((
                    player,
                    ManaPayment::AnyAmount {
                        preventable_damage: amount,
                    },
                )),
                Some(crate::resolve::AwaitingOp::ManaForNumber {
                    player, min, max, ..
                }) => Some((player, ManaPayment::Variable { min, max })),
                _ => None,
            },
        }
    }

    /// Seat authorized to answer the current decision.
    #[must_use]
    pub fn decision_actor(&self) -> Option<PlayerId> {
        self.pending
            .asked()
            .map(|player| self.controlled_actor(player))
    }

    /// Whether a viewer may inspect this player's private information.
    #[must_use]
    pub fn may_inspect_private(&self, viewer: PlayerId, owner: PlayerId) -> bool {
        viewer == owner || self.controlled_actor(owner) == viewer
    }

    /// Mutable state access for a seat that may rewrite the board.
    ///
    /// `None` for every seat that was not granted `dev_commands`, which in a
    /// lobby game is all of them: the gateway builds its presets without
    /// capabilities and a `CreateGame` request has no way to ask for one.
    /// The old `state_mut_dev()` took no seat and asked nobody — it was a
    /// public door into the state with a name that only sounded like a lock.
    ///
    /// What the caller writes may go past every door that invalidates the
    /// projection (a counter set straight on an object, say), so this door
    /// invalidates as it opens: the next refresh projects the rewritten
    /// board instead of trusting the cache it had.
    pub fn dev_state_mut(&mut self, seat: PlayerId) -> Option<&mut GameState> {
        if !self.capabilities.get(seat.get() as usize)?.dev_commands {
            return None;
        }
        self.state.invalidate_projections();
        Some(&mut self.state)
    }

    /// Republish the priority offer after the board was rewritten behind the
    /// engine's back.
    ///
    /// [`Engine::dev_state_mut`] hands out the whole state and nothing asks
    /// the question again afterwards: `compute_legal` ran when priority was
    /// granted, so a card moved by a dev command leaves `Pending::Priority`
    /// describing a board that no longer exists. Most seeding never notices
    /// — a permanent put on the battlefield is read off the state by
    /// whatever looks at it next — and it is wrong for everything the
    /// *offer* is a function of. The measured case is Deathrite Shaman:
    /// "exile target land card from a graveyard" is withheld while no
    /// graveyard holds a land (CR 601.2c has the same shape for a spell), so
    /// seeding two Forests after priority left the ability off
    /// `legal.abilities` with both of them sitting there.
    ///
    /// Only a priority offer is rebuilt. Every other `Pending` is a question
    /// with a fixed set of answers — which blocker, which mode — that the
    /// asking code computed from the board it meant; recomputing one here
    /// would be a second answer to a question already asked.
    pub fn refresh_offer(&mut self) {
        self.state.capture_entry_history();
        let Pending::Priority { player, .. } = self.pending else {
            return;
        };
        self.pending = Pending::Priority {
            player,
            legal: Box::new(self.compute_legal(player)),
        };
    }

    /// What a seat may do beyond answering its own choices.
    #[must_use]
    pub fn capabilities(&self, seat: PlayerId) -> baylee_core::preset::SeatCapabilities {
        self.capabilities
            .get(seat.get() as usize)
            .copied()
            .unwrap_or_default()
    }

    /// The journal.
    #[must_use]
    pub fn journal(&self) -> &crate::event::Journal {
        &self.state.journal
    }

    /// Determinism hash (state + suspended resolution + machine fields).
    #[must_use]
    pub fn snapshot_hash(&self) -> u64 {
        self.snapshot_hash_naming(&self.activation_target_choice)
    }

    /// The hash a build from before the activator boundary (commit
    /// eb40dc593) wrote for this position, had it still named `seat` as
    /// the activator, which it did after `seat`'s loyalty ability, a
    /// permanent `seat` turned face up, a door `seat` unlocked or a cast
    /// `seat` prepared, until the next activation was pressed
    /// (`docs/engine-internals/simulation.md` §"Forking a simulation
    /// (training and evaluation)").
    ///
    /// For a replay audit to tell a record written before that boundary,
    /// whose hashes differ from this build's by that field alone, from a
    /// record that diverges. Nothing in a game reads it.
    #[doc(hidden)]
    #[must_use]
    pub fn snapshot_hash_naming_stale_activator(&self, seat: PlayerId) -> u64 {
        self.snapshot_hash_naming(&targeting::ActivationTargetChoice {
            controller: Some(seat),
            ..self.activation_target_choice.clone()
        })
    }

    /// Whether a resolution stands between the count of a "for each
    /// permanent, its controller sacrifices …" instruction and the
    /// sacrifices it ends with (`resolve::for_each`): the positions where a
    /// record written before that count (the count boundary,
    /// `docs/engine-internals.md`) parts from this build.
    ///
    /// For a replay audit to tell such a record from one that diverges.
    /// Nothing in a game reads it.
    #[doc(hidden)]
    #[must_use]
    pub fn count_open(&self) -> bool {
        self.resolution
            .as_ref()
            .is_some_and(|resolution| resolution.subject.count_open())
    }

    /// The hash a build from before the split boundary wrote for this
    /// position, which read every split card off the stack by its left half
    /// where this one reads both halves (CR 709.4,
    /// `Characteristics::of_card`; `docs/engine-internals/casting.md` §"A
    /// split card is both of its halves").
    ///
    /// For a replay audit to tell a record written before that boundary,
    /// whose hashes differ from this build's by those cards' characteristics
    /// alone from its opening on, from a record that diverges. Nothing in a
    /// game reads it.
    #[doc(hidden)]
    #[must_use]
    pub fn snapshot_hash_reading_split_cards_by_left_half(&self) -> u64 {
        let mut before = self.state.clone();
        before.read_split_cards_by_left_half();
        self.snapshot_hash_over(before.snapshot_hash(), &self.activation_target_choice)
    }

    /// [`Self::snapshot_hash`], with `target_choice` folded in where the
    /// engine's own activator goes.
    fn snapshot_hash_naming(&self, target_choice: &targeting::ActivationTargetChoice) -> u64 {
        self.snapshot_hash_over(self.state.snapshot_hash(), target_choice)
    }

    /// [`Self::snapshot_hash_naming`] over `base`, the state's own hash or a
    /// past build's reading of it.
    #[allow(clippy::too_many_lines)] // Keep the complete continuation fingerprint together.
    fn snapshot_hash_over(
        &self,
        base: u64,
        target_choice: &targeting::ActivationTargetChoice,
    ) -> u64 {
        let mut extra = self.trigger_scan_seq;
        if let Some(PlanKind::ChooseTwoBasicLandTypes { object, first }) =
            self.pending_plan.as_ref()
        {
            extra = extra
                .wrapping_mul(31)
                .wrapping_add(crate::state::structural_fingerprint(&(object, first)));
        }
        if let Some(PlanKind::BlockTapCost(work)) = self.pending_plan.as_ref() {
            extra = extra.wrapping_mul(31).wrapping_add(work.fingerprint());
        }
        if let Some(total) = &self.target_total {
            extra = extra
                .wrapping_mul(31)
                .wrapping_add(crate::state::structural_fingerprint(&(820_u16, total)));
        }
        if let Some(wizard) = &self.cast_wizard {
            extra = extra
                .wrapping_mul(31)
                .wrapping_add(wizard.miracle_payment_fingerprint());
            // Partial distributions already constrain the next answer and
            // must survive replay/resync comparisons before payment.
            extra = extra
                .wrapping_mul(31)
                .wrapping_add(wizard.division.len() as u64);
            for share in &wizard.division {
                extra = extra.wrapping_mul(31).wrapping_add(u64::from(*share));
            }
        }
        for references in self
            .cast_wizard
            .as_ref()
            .map(|w| &w.target_references)
            .into_iter()
            .chain(std::iter::once(&self.activation_target_references))
        {
            extra = extra
                .wrapping_mul(31)
                .wrapping_add(references.fingerprint());
        }
        for entry in self
            .state
            .journal
            .entries()
            .iter()
            .skip(self.trigger_scan_seq as usize)
        {
            // The intrinsic trigger retains event-time controller and ability
            // facts until collection, even when the live source has changed.
            if matches!(entry.event, GameEvent::BattleDefeated { .. }) {
                extra = extra
                    .wrapping_mul(31)
                    .wrapping_add(crate::state::structural_fingerprint(&(
                        entry.seq,
                        &entry.event,
                    )));
            }
            if let Some(departure) = &entry.departure {
                extra = extra.wrapping_mul(31).wrapping_add(entry.seq);
                extra = extra.wrapping_mul(31).wrapping_add(departure.fingerprint());
            }
            if let Some(observation) = entry.tap_observation {
                extra = extra
                    .wrapping_mul(31)
                    .wrapping_add(crate::state::structural_fingerprint(&(
                        entry.seq,
                        &entry.event,
                        observation,
                    )));
            }
        }
        // What an earlier step named decides what the next one offers. Folded
        // in only while such a question stands, which no old record has.
        if let Some(asking) = &self.related {
            extra = extra
                .wrapping_mul(31)
                .wrapping_add(crate::state::structural_fingerprint(asking));
        }
        if self.library_announcement_open() {
            for top in self.library_action_tops.iter().flatten() {
                extra = extra.wrapping_mul(31).wrapping_add(top.map_or(0, |id| {
                    ((u64::from(id.generation()) << 24) | u64::from(id.slot())) + 1
                }));
            }
        }
        for trigger in &self.trigger_queue {
            extra = extra
                .wrapping_mul(31)
                .wrapping_add(crate::state::structural_fingerprint(
                    &trigger.related_objects,
                ));
            if let Some(found) = &trigger.found_objects {
                extra = extra
                    .wrapping_mul(31)
                    .wrapping_add(crate::state::structural_fingerprint(found));
            }
            extra = extra
                .wrapping_mul(31)
                .wrapping_add(crate::state::structural_fingerprint(&trigger.event_subject));
            if let Some(counters) = &trigger.event_counters {
                extra = extra
                    .wrapping_mul(31)
                    .wrapping_add(crate::state::structural_fingerprint(counters));
            }
            extra = extra.wrapping_mul(31).wrapping_add(
                trigger
                    .abilities
                    .as_ref()
                    .map_or(0, |abilities| abilities.acquisition),
            );
            extra = extra
                .wrapping_mul(31)
                .wrapping_add(crate::state::structural_fingerprint(&trigger.text));
            extra = extra
                .wrapping_mul(31)
                .wrapping_add(crate::state::structural_fingerprint(&trigger.event_ability));
            if let Some((version, power)) = trigger.event_object_identity {
                extra = extra.wrapping_mul(31).wrapping_add(u64::from(version) + 1);
                extra = extra.wrapping_mul(31).wrapping_add(u64::from(power as u16));
            }
            extra = extra.wrapping_mul(31).wrapping_add(
                trigger
                    .source_version
                    .map_or(0, |version| u64::from(version) + 1),
            );
            extra =
                extra
                    .wrapping_mul(31)
                    .wrapping_add(trigger.event_departure.map_or(0, |(p, t)| {
                        1 + u64::from(p.get()) + (u64::from(t as u16) << 8)
                    }));
            if let Some((player, toughness)) = trigger.event_tap_snapshot {
                extra = extra
                    .wrapping_mul(31)
                    .wrapping_add(1 + u64::from(player.get()) + (u64::from(toughness as u16) << 8));
            }
            extra = extra.wrapping_mul(31).wrapping_add(
                trigger
                    .counter_source_version
                    .map_or(0, |v| u64::from(v) + 1),
            );
            extra = extra
                .wrapping_mul(31)
                .wrapping_add(trigger.event_mana.map_or(0, crate::trigger::EventMana::key));
            extra = extra.wrapping_mul(31).wrapping_add(
                trigger
                    .event_mana_value
                    .map_or(0, |value| u64::from(value) + 1),
            );
            // Decides whether its controller is asked again. Folded in only
            // when set, as `order_triggers` below: a game without the rule
            // keeps every hash a record holds.
            if trigger.in_chosen_order {
                extra = extra.wrapping_mul(31).wrapping_add(1);
            }
            if let Some(condition) = trigger.synthetic_condition {
                extra = extra
                    .wrapping_mul(31)
                    .wrapping_add(crate::state::structural_fingerprint(condition));
            }
        }
        extra = extra
            .wrapping_mul(31)
            .wrapping_add(crate::state::structural_fingerprint(&(
                target_choice,
                &self.activation_payment,
                &self.activation_mode,
            )));
        if !self.activation_counter_removals.is_empty()
            || self.activation_pending_counter_object.is_some()
        {
            extra = extra
                .wrapping_mul(31)
                .wrapping_add(crate::state::structural_fingerprint(&(
                    276u16,
                    &self.activation_counter_removals,
                    self.activation_pending_counter_object,
                )));
        }
        if let Some(work) = &self.combat_damage {
            extra = extra.wrapping_mul(31).wrapping_add(work.fingerprint());
        }
        // Only while a declaration waits on its sacrifices, as `combat_damage`
        // above: a game that never meets one keeps every hash a record holds.
        if let Some(work) = &self.attack_sacrifice {
            extra = extra.wrapping_mul(31).wrapping_add(work.fingerprint());
        }
        extra = extra
            .wrapping_mul(31)
            .wrapping_add(crate::state::structural_fingerprint(&self.player_control));
        for parent in &self.effect_plays {
            extra = extra.wrapping_mul(31).wrapping_add(parent.fingerprint());
        }
        if let Some(r) = &self.resolution {
            extra = extra
                .wrapping_mul(31)
                .wrapping_add(crate::state::structural_fingerprint(&(
                    &r.loot,
                    r.draw_watch,
                )));
            extra = extra.wrapping_mul(31).wrapping_add(r.subject.fingerprint());
            extra = extra.wrapping_mul(31).wrapping_add(
                r.awaiting
                    .as_ref()
                    .map_or(0, resolve::AwaitingOp::search_fingerprint),
            );
            extra = extra
                .wrapping_mul(31)
                .wrapping_add(crate::state::structural_fingerprint(&r.text));
            if let Some(resolve::AwaitingOp::Damage(damage)) = &r.awaiting {
                extra = extra.wrapping_mul(31).wrapping_add(damage.fingerprint());
            }
            if let Some(resolve::AwaitingOp::Equalize(selection)) = &r.awaiting {
                extra = extra.wrapping_mul(31).wrapping_add(selection.fingerprint());
            }
            extra = extra
                .wrapping_mul(31)
                .wrapping_add(r.event_mana.map_or(0, crate::trigger::EventMana::key))
                .wrapping_mul(31)
                .wrapping_add(r.pc as u64)
                .wrapping_add(u64::from(r.on_stack.slot()))
                .wrapping_add(u64::from(r.controller.get()));
        }
        extra = extra.wrapping_mul(31).wrapping_add(u64::from(self.passes));
        // The opening mulligans: who is still deciding, and where each
        // seat's own shuffle stream stands. A keep moves nothing on the
        // board, so without this two engines either side of one compared
        // equal while one of them still owed an answer.
        for seat in self.mulligans.iter().flatten() {
            extra = extra.wrapping_mul(31).wrapping_add(seat.fingerprint());
        }
        // Where the length of the upkeep's waiting payments went, always
        // nothing since they went on the stack. A written record holds a
        // hash with this step in it (`docs/engine-internals/determinism.md`,
        // "The replay contract").
        extra = extra.wrapping_mul(31);
        // A CR 605.3a payment window narrows the legal actions to mana and
        // makes passing close the window rather than count toward the round,
        // so two engines that differ in it answer the next question
        // differently. Without this they hashed identically one step either
        // side of the tax being agreed to, with the board byte for byte the
        // same — and `snapshot_hash` is what a replay and a cross-machine
        // comparison compare, so that divergence passed.
        //
        // `+ 1` rather than the bare seat number: a window on **seat 0**
        // would otherwise fold in as zero and be indistinguishable from no
        // window at all, which is the one seat a test is least likely to use.
        extra = extra.wrapping_mul(31).wrapping_add(
            self.mana_window
                .as_ref()
                .map_or(0, |w| u64::from(w.player.get()) + 1),
        );
        // And the resolution that window is holding, for exactly the reason
        // `self.resolution` is folded in above. It *moved* out of that slot
        // in #167, so without this line it would have stopped being hashed
        // the day it was fixed — two engines inside a window over different
        // taxes comparing equal, which is the divergence with the longest
        // fuse here: it breaks a replay rather than a test.
        if let Some(w) = &self.mana_window {
            extra = extra
                .wrapping_mul(31)
                .wrapping_add(w.suspended.fingerprint());
        }
        // A cleanup step's check and its window close differently: nothing
        // performed ends the turn in the one, a round of passes begins
        // another cleanup step in the other (CR 514.3a).
        extra = extra.wrapping_mul(31).wrapping_add(self.cleanup.key());
        // Automation decides which decisions the engine takes on a seat's
        // behalf, and how many loops it has already broken decides whether
        // the next one is broken or drawn. Two engines that differ in
        // either will diverge from here on, so a resync that compared only
        // the board would call them identical while they are not.
        extra = extra
            .wrapping_mul(31)
            .wrapping_add(u64::from(self.loop_control.broken_count()));
        for seat in &self.automation {
            extra = extra
                .wrapping_mul(31)
                .wrapping_add(hold_tag(seat.hold))
                .wrapping_add(seat.standing_answers().count() as u64);
            extra = extra
                .wrapping_mul(31)
                .wrapping_add(u64::from(seat.priority_paused));
            // Only under the rule, which alone fills it: a record without
            // the rule keeps every hash it holds.
            for id in &seat.hold_stack {
                extra = extra
                    .wrapping_mul(31)
                    .wrapping_add(u64::from(id.slot()))
                    .wrapping_add(u64::from(id.generation()));
            }
            extra = extra
                .wrapping_mul(31)
                .wrapping_add(seat.yielded_abilities().count() as u64);
            for ability in seat.yielded_abilities() {
                extra = extra
                    .wrapping_mul(31)
                    .wrapping_add(u64::from(ability.card.get()))
                    .wrapping_add(u64::from(ability.index));
            }
            for (ability, answer) in seat.standing_answers() {
                extra = extra
                    .wrapping_mul(31)
                    .wrapping_add(u64::from(ability.card.get()))
                    .wrapping_add(u64::from(ability.index))
                    .wrapping_add(u64::from(answer.as_bool()));
            }
        }
        // This setting changes which question comes next even with an
        // otherwise identical board, so it belongs in the continuation hash.
        // Folded in only when on: a record from before the setting reads it
        // as off and must keep every hash it recorded.
        if self.house_rules.auto_discard_empty_optional_triggers {
            extra = extra.wrapping_mul(31).wrapping_add(1);
        }
        // Likewise: it adds a question to an otherwise identical board.
        if self.house_rules.order_triggers || self.state.archenemy().is_some() {
            extra = extra.wrapping_mul(31).wrapping_add(2);
        }
        // And so does this one.
        if self.house_rules.divide_trample {
            extra = extra.wrapping_mul(31).wrapping_add(3);
        }
        // COMPAT(colorless_pays_generic_first, stack_hold_tracks_objects,
        // rules_revision): each extra below enters the hash only when its rule
        // is on, so a game without them keeps the hashes it recorded.
        // This one asks nothing, but leaves a different pool after a
        // payment from an otherwise identical board.
        if self.house_rules.colorless_pays_generic_first {
            extra = extra.wrapping_mul(31).wrapping_add(4);
        }
        // And this one changes which priorities are passed for a seat.
        if self.house_rules.stack_hold_tracks_objects {
            extra = extra.wrapping_mul(31).wrapping_add(5);
        }
        // Opt-in shared turns change the continuation even before a life change.
        if self.house_rules.two_headed_giant {
            extra = extra.wrapping_mul(31).wrapping_add(6);
        }
        // And the rules revision, when the game names one.
        if self.house_rules.rules_revision != 0 {
            extra = extra
                .wrapping_mul(31)
                .wrapping_add(0x100 + u64::from(self.house_rules.rules_revision));
        }
        // Opening rules alter future redraws even with an identical board.
        // Old games omit them and retain their recorded continuation hashes.
        if !self.house_rules.opening.is_empty() {
            extra = extra
                .wrapping_mul(31)
                .wrapping_add(crate::state::structural_fingerprint(
                    &self.house_rules.opening,
                ));
        }
        // COMPAT(adventure): absent on all older presets. A signature and
        // private scry change future decisions with an identical board.
        if !self.house_rules.adventure.is_empty() {
            extra = extra
                .wrapping_mul(31)
                .wrapping_add(crate::state::structural_fingerprint(
                    &self.house_rules.adventure,
                ));
        }
        if let Some(pack) = &self.house_rules.rule_pack {
            extra = extra
                .wrapping_mul(31)
                .wrapping_add(crate::state::structural_fingerprint(pack));
        }
        base ^ extra.rotate_left(17)
    }

    /// Every field of the engine but its card lookup, one entry each: what
    /// to compare before and after an answer the engine refused, which must
    /// leave nothing behind (`apply`'s promise). Behind the `fuzz` feature
    /// for a fuzzer that holds the engine to it; the engine's own tests have
    /// it always.
    ///
    /// Not [`Self::snapshot_hash`]: that one is a *replay* comparison, and
    /// it leaves out on purpose what a replay rebuilds on its own (the
    /// question being asked, the loop watch, the continuation slots). A
    /// refused answer is not recorded at all, so the only comparison that
    /// can say it left nothing is one over everything. The destructuring
    /// names every field without `..`, so a field added to the engine does
    /// not compile until it is added here.
    ///
    /// Costly: a print of every object, in a long game hundreds of
    /// kilobytes. [`Self::fingerprint_light`] is the one to take at every
    /// step.
    #[cfg(any(test, feature = "fuzz"))]
    #[must_use]
    pub fn fingerprint(&self) -> Fingerprint {
        self.print(true)
    }

    /// [`Self::fingerprint`] less the three prints that are nearly all of its
    /// size (the arena, the base-characteristics cache, the names), which
    /// stand in it as empty entries. Cheap enough for every decision, and
    /// blind to a refusal that touched only an object.
    #[cfg(any(test, feature = "fuzz"))]
    #[must_use]
    pub fn fingerprint_light(&self) -> Fingerprint {
        self.print(false)
    }

    #[cfg(any(test, feature = "fuzz"))]
    #[allow(clippy::too_many_lines)] // one entry per field, and the list is the point
    fn print(&self, whole: bool) -> Fingerprint {
        let Engine {
            lookup: _,
            state,
            pending,
            house_rules,
            passes,
            priority_holder,
            resolve_next,
            regrant_priority,
            mulligans,
            combat_declared,
            cleanup,
            loyalty_used_this_turn,
            awaiting_answer,
            resolution,
            effect_plays,
            player_control,
            combat_damage,
            attack_sacrifice,
            mana_window,
            trigger_scan_seq,
            pending_plan,
            library_action_tops,
            loyalty_player_choice,
            loyalty_paid,
            activation_payment,
            activation_mode,
            activation_target_players,
            activation_cost_choices,
            activation_second_targets,
            activation_target_choice,
            target_total,
            activation_target_references,
            activation_targets_answered,
            activation_x,
            activation_graveyard,
            related,
            activation_phyrexian,
            activation_either_branches,
            activation_counter_removals,
            activation_pending_counter_object,
            activation_division,
            activating_abilities,
            activating_grant,
            capabilities,
            entry_scan_seq,
            entry_questions,
            delayed_queue,
            synthetic_fx,
            cast_wizard,
            trigger_queue,
            agreed_draw,
            automation,
            loop_control,
        } = self;
        // The fx map in key order: a hash map's own order is not a fact
        // about the game.
        let mut fx: Vec<_> = synthetic_fx.iter().collect();
        fx.sort_by_key(|(id, _)| **id);
        let mut out = Vec::with_capacity(80);
        state.fingerprint(whole, &mut out);
        // Planar's debug output deliberately omits the order. A refused
        // answer must leave that order alone too.
        out.push((
            "state.planar.deck",
            state.planar.as_ref().map_or_else(String::new, |planar| {
                crate::state::structural_fingerprint(&planar.deck).to_string()
            }),
        ));
        out.extend([
            ("pending", format!("{pending:?}")),
            ("house_rules", format!("{house_rules:?}")),
            ("passes", format!("{passes:?}")),
            ("priority_holder", format!("{priority_holder:?}")),
            ("resolve_next", format!("{resolve_next:?}")),
            ("regrant_priority", format!("{regrant_priority:?}")),
            ("mulligans", format!("{mulligans:?}")),
            ("combat_declared", format!("{combat_declared:?}")),
            ("cleanup", format!("{cleanup:?}")),
            (
                "loyalty_used_this_turn",
                format!("{loyalty_used_this_turn:?}"),
            ),
            ("awaiting_answer", format!("{awaiting_answer:?}")),
            ("resolution", format!("{resolution:?}")),
            ("effect_plays", format!("{effect_plays:?}")),
            ("player_control", format!("{player_control:?}")),
            ("combat_damage", format!("{combat_damage:?}")),
            ("attack_sacrifice", format!("{attack_sacrifice:?}")),
            ("mana_window", format!("{mana_window:?}")),
            ("trigger_scan_seq", format!("{trigger_scan_seq:?}")),
            ("pending_plan", format!("{pending_plan:?}")),
            ("target_total", format!("{target_total:?}")),
            ("library_action_tops", format!("{library_action_tops:?}")),
            (
                "loyalty_player_choice",
                format!("{loyalty_player_choice:?}"),
            ),
            (
                "activation_target_players",
                format!("{activation_target_players:?} {activation_payment:?} {activation_mode:?}"),
            ),
            (
                "activation_cost_choices",
                format!("{activation_cost_choices:?}"),
            ),
            (
                "activation_second_targets",
                format!("{activation_second_targets:?} {activation_target_choice:?}"),
            ),
            (
                "activation_target_references",
                format!("{activation_target_references:?}"),
            ),
            (
                "activation_targets_answered",
                format!("{activation_targets_answered:?}"),
            ),
            ("activation_x", format!("{activation_x:?}")),
            ("activation_graveyard", format!("{activation_graveyard:?}")),
            ("activation_phyrexian", format!("{activation_phyrexian:?}")),
            (
                "activation_either_branches",
                format!("{activation_either_branches:?}"),
            ),
            (
                "activation_counter_removals",
                if activation_division.is_empty() {
                    format!("{activation_counter_removals:?} {activation_pending_counter_object:?}")
                } else {
                    format!(
                        "{activation_counter_removals:?} {activation_pending_counter_object:?} {activation_division:?}"
                    )
                },
            ),
            ("activating_abilities", format!("{activating_abilities:?}")),
            ("activating_grant", format!("{activating_grant:?}")),
            ("loyalty_paid", format!("{loyalty_paid:?}")),
            ("capabilities", format!("{capabilities:?}")),
            ("entry_scan_seq", format!("{entry_scan_seq:?}")),
            ("entry_questions", format!("{entry_questions:?}")),
            ("delayed_queue", format!("{delayed_queue:?}")),
            ("synthetic_fx", format!("{fx:?}")),
            ("cast_wizard", format!("{cast_wizard:?}")),
            ("trigger_queue", format!("{trigger_queue:?}")),
            ("agreed_draw", format!("{agreed_draw:?}")),
            ("automation", format!("{automation:?}")),
        ]);
        if let Some(asking) = related {
            out.push(("related", format!("{asking:?}")));
        }
        out.extend(loop_control.fingerprint_fields());
        Fingerprint(out)
    }

    /// Applies a player's action and advances automatically until the next
    /// decision point.
    ///
    /// A refused action leaves the engine exactly as it was. A game record
    /// keeps only the answers `apply` accepted, so an answer that was refused
    /// and still moved something is a step no replay can take: the table
    /// plays on from a state the replay never reaches, and the next recorded
    /// answer is put to a question it was not given for. That is what a
    /// refused miracle did to r001's games 1581, 3288 and 3554.
    ///
    /// A complete driver checkpoint also covers a technical capacity failure
    /// discovered while costs or nested effects resolve. Refusal restores the
    /// last published decision, including its journal and resource obligations.
    ///
    /// # Errors
    /// [`EngineError`] on mismatched/illegal actions.
    pub fn apply(&mut self, player: PlayerId, action: PlayerAction) -> Result<(), EngineError> {
        let checkpoint = checkpoint::Checkpoint::capture(self);
        let result = self
            .take_answer(player, action)
            .and_then(|()| self.draw_random_targets());
        let result = self
            .state
            .numeric_failure
            .map_or(result, |reason| Err(EngineError::NumericCapacity(reason)));
        let result = if result.is_ok() && self.commanded_payment_dead_end() {
            Err(EngineError::IllegalAction(
                "generated mana has no permitted consumer",
            ))
        } else {
            result
        };
        if result.is_err() {
            checkpoint.restore(self);
        } else {
            if let Some(payment) = &mut self.activation_payment
                && payment.needs_rollback()
            {
                payment.retain_rollback(checkpoint);
            }
            self.settle_question();
        }
        result
    }

    /// Holds the question about to be handed out to the promise that it has
    /// an answer.
    ///
    /// Every question after the first leaves the engine through here, as
    /// what an accepted answer left standing (the first is the opening
    /// mulligan, which `Engine::new` asks and which always has one). So
    /// this is where a question is *built*, as far as anybody outside can
    /// tell, and the one place a check sees every builder at once. A counted
    /// choice is fitted to its options (CR 609.3,
    /// [`Pending::fit_to_options`]); one that fitting cannot give an answer
    /// stops the game here, naming the question, instead of stopping the
    /// table: no seat's answer is taken, and the house's proposal and its
    /// fallback are both refused (r002 games 368, 2675).
    fn settle_question(&mut self) {
        let hand = |player: PlayerId| self.state.zones.list(ZoneLocation::Hand(player)).len();
        let discardable = match &self.pending {
            Pending::DiscardChoice { player, count } => usize::from(*count) <= hand(*player),
            _ => true,
        };
        let answerable = self.pending.fit_to_options();
        assert!(
            discardable && answerable,
            "the engine asked a question nothing can answer: {:?}",
            self.pending
        );
    }

    /// [`Self::apply`], less the restoring of what an answer's arrival moved.
    #[allow(clippy::too_many_lines)] // one answer's checks, in their order
    fn take_answer(&mut self, player: PlayerId, action: PlayerAction) -> Result<(), EngineError> {
        if let PlayerAction::ChooseTargetBatch {
            objects,
            players,
            count,
        } = action
        {
            return self.apply_target_batch(player, &objects, &players, count);
        }
        if matches!(self.pending, Pending::GameOver(_)) {
            return Err(EngineError::GameOver);
        }
        // A game that has started repeating itself keeps asking the same
        // questions forever, and no answer breaks it — every mandatory loop
        // in Magic runs *through* the stack, so the players are asked every
        // time round and passing is all they can do. Watching the situation
        // as each answer arrives is therefore where a real endless loop can
        // be told apart from a large-but-finite pile of work: the ally
        // deck's thousand rally triggers change the situation every time
        // round, a loop returns to it. See `crate::loops`.
        //
        // Trigger suppression from an earlier break lasts until the stack
        // has actually drained. Stopping after one answer is not enough:
        // the trigger that feeds the loop is only collected once whatever
        // is on the stack resolves, which is several answers later.
        self.loop_control
            .clear_break_if(|| self.state.zones.stack_is_empty() && self.trigger_queue.is_empty());
        // Automation settings change who gets interrupted, not the game.
        // They are answered in place: whatever was pending stays pending,
        // and the priority round is untouched. Before the watch below, which
        // is about the game repeating itself: a setting is taken from any
        // seat at any time, and counting them would let one seat call a
        // standing board a loop.
        if action.is_automation_setting() {
            self.set_automation(player, &action);
            // Re-run the driver *without* clearing `awaiting_answer`: the
            // question on the table has not been answered, so the machine
            // must not step past it. All this does is give the new setting
            // a chance to cover that same question — and if it does not,
            // the pending stands exactly as it was.
            self.run_until_choice();
            return Ok(());
        }
        // A cast taken back and a draw offered come back to the situation
        // they left by a player's own choice, as often as that player likes
        // (CR 734.1 undoes the cast). That is not a loop, and a watch that
        // counted it would break one or draw the game on their say-so, so
        // each starts the count again. Refused, it restores what it reset.
        if self.state.limits_range() && !self.loop_control.confirming_actions() {
            self.state.mark_loop_start();
        }
        let detected = self.loop_control.observe_action(
            || matches!(action, PlayerAction::CancelCast | PlayerAction::OfferDraw),
            || {
                self.state.loop_signature()
                    ^ self
                        .resolution
                        .as_ref()
                        .map_or(0, |res| resolve::loot::loop_progress(&self.state, res))
                        .rotate_left(17)
                    ^ self
                        .resolution
                        .as_ref()
                        .map_or(0, |res| res.subject.destruction_progress())
                        .rotate_left(23)
                    ^ u64::from(player.get()).rotate_left(37)
                    ^ u64::from(self.passes).rotate_left(53)
            },
        );
        if let Some(period) = detected
            && self.on_loop_detected(period)
        {
            return Ok(());
        }
        // Before turn 1 every seat answers its own mulligan, in any order.
        if self.mulligans.is_some() {
            return self.apply_in_mulligans(player, action);
        }
        // Concession is always legal for any seated player (CR 104.3a), and
        // what it does to the question on the table is `leave`'s.
        if let PlayerAction::Concede = action {
            self.concede(player);
            return Ok(());
        }
        // A draw offer interrupts whoever holds priority and asks every
        // other player in turn; nothing else about the game moves.
        if let PlayerAction::OfferDraw = action {
            return self.offer_draw(player);
        }
        if self.decision_actor() != Some(player) {
            return Err(EngineError::MismatchedAction);
        }
        let actor = player;
        let player = self.pending.asked().ok_or(EngineError::MismatchedAction)?;
        if let PlayerAction::PayWindow { steps } = action {
            return self.pay_window(actor, player, steps);
        }
        // One target of a group in a relation; the group is the answer.
        let Some(action) = self.take_related(action)? else {
            return Ok(());
        };
        let answered_priority =
            matches!(self.pending, Pending::Priority { player: holder, .. } if holder == player);
        let old_tops = self.library_action_tops.clone();
        if !self.library_announcement_open()
            && matches!(
                action,
                PlayerAction::PlayLand { .. }
                    | PlayerAction::CastSpell { .. }
                    | PlayerAction::ActivateAbility { .. }
                    | PlayerAction::ActivateManaAbility { .. }
            )
        {
            self.library_action_tops = Some(
                self.state
                    .players
                    .iter()
                    .map(|p| {
                        self.state
                            .zones
                            .list(ZoneLocation::Library(p.id))
                            .last()
                            .copied()
                    })
                    .collect(),
            );
        }
        self.awaiting_answer = false;
        if let Err(error) = self.apply_inner(player, action) {
            self.library_action_tops = old_tops;
            return Err(error);
        }
        if answered_priority && let Some(seat) = self.automation.get_mut(player.get() as usize) {
            seat.priority_paused = false;
        }
        // And then the machine, which is the whole of the settling an action
        // owes. It used to be unreachable from here: `after_action` published
        // the next `Pending` itself and set `awaiting_answer`, which is the
        // first line `run_machine` returns on, so between an action and the
        // next one nothing ran at all — no layer projection, no state-based
        // actions, no triggers. That was patched once, by doing the machine's
        // steps 0a and 0b by hand right here; `after_action` records the
        // priority it owes instead now, and the hand-rolled copy goes with
        // the reason for it.
        self.run_until_choice();
        if !self.library_announcement_open() {
            self.library_action_tops = None;
        }
        Ok(())
    }

    fn library_announcement_open(&self) -> bool {
        self.mana_window.is_some()
            || self.state.entries.waiting()
            || self.cast_wizard.is_some()
            || matches!(
                self.pending_plan,
                Some(
                    PlanKind::ModalActivation { .. }
                        | PlanKind::ActivateAbility { .. }
                        | PlanKind::ActivateAbilitySecondTargets { .. }
                        | PlanKind::ActivateAbilityThirdTargets { .. }
                        | PlanKind::ChooseActivationX { .. }
                        | PlanKind::ChooseActivationGraveyard { .. }
                        | PlanKind::ChooseActivationSecondGroup { .. }
                        | PlanKind::ChooseActivationThirdGroup { .. }
                        | PlanKind::ChoosePhyrexianLife { .. }
                        | PlanKind::ChooseActivationCostBranch { .. }
                        | PlanKind::PayActivationCost { .. }
                        | PlanKind::PayActivationCounterObject { .. }
                        | PlanKind::PayActivationCounterKind { .. }
                        | PlanKind::ActivationCommander { .. }
                        | PlanKind::LoyaltyPlayer { .. }
                        | PlanKind::EntryCounters { .. }
                        | PlanKind::EntryTap { .. }
                        | PlanKind::EntryReveal { .. }
                        | PlanKind::CopyOnEnter { .. }
                        | PlanKind::ChooseSubtype { .. }
                        | PlanKind::ChooseTwoBasicLandTypes { .. }
                        | PlanKind::ChooseCardName { .. }
                        | PlanKind::ChooseColor { .. }
                        | PlanKind::ChooseOpponent { .. }
                        | PlanKind::EntryLookAtOpponentHand
                        | PlanKind::EntryFinishLookAtHand
                        | PlanKind::IntrinsicMana { .. }
                        | PlanKind::PlayLandFace { .. }
                )
            )
    }

    /// Changed library tops that CR 401.5 keeps hidden until the current
    /// cast, activation or special action is complete. Unchanged tops stay visible.
    #[must_use]
    pub fn library_reveal_blocked(&self) -> baylee_core::ids::SeatSet {
        if !self.library_announcement_open() {
            return baylee_core::ids::SeatSet::new();
        }
        self.library_action_tops
            .iter()
            .flatten()
            .enumerate()
            .filter_map(|(seat, old)| {
                let p = self.state.players[seat].id;
                (self
                    .state
                    .zones
                    .list(ZoneLocation::Library(p))
                    .last()
                    .copied()
                    != *old)
                    .then_some(p)
            })
            .collect()
    }
}

mod abilities;
mod activation_reach;
#[cfg(test)]
mod activation_reach_tests;
mod ascend;
mod attack_sacrifice;
mod banding;
mod camouflage;
mod combat_costs;
#[cfg(feature = "test-support")]
pub mod decision;
#[cfg(not(feature = "test-support"))]
mod decision;
mod decision_note;
pub(crate) mod disguise;
pub(crate) mod division;
mod related;
mod room;
mod storied;
mod target_count;
mod target_total;
mod targeting;
pub use crate::resolve::token_offer::{OfferedToken, OfferedTokens, TokenOfferOrder};
pub(crate) mod that_player;
pub use decision::{DecisionContext, ability_effects};
pub use decision_note::{DecisionNote, NotedToken, TokensInsteadNote};
pub use progress::QueuedTrigger;
mod actions;
mod announcement_context;
#[cfg(test)]
mod buyback_tests;
mod cancel_cast;
pub(crate) mod cast_wizard;
mod chance;
#[cfg(feature = "test-support")]
pub mod checkpoint;
#[cfg(not(feature = "test-support"))]
mod checkpoint;
#[cfg(test)]
mod checkpoint_tests;
mod constrained_mana;
pub(crate) mod cost_deeds;
pub(crate) mod cost_wizard;
mod crime;
mod dilemma;
mod effect_play;
mod foretell;
mod granted;
mod land_type_choices;
mod leave;
#[cfg(test)]
mod library_flow_tests;
#[cfg(test)]
mod life_cost_flow_tests;
#[cfg(test)]
mod life_timing_tests;
mod loop_control;
#[cfg(test)]
mod lost_target_tests;
mod mulligan;
#[cfg(test)]
mod multikicker_tests;
mod payment_window;
mod player_control;
#[cfg(test)]
mod player_control_tests;
mod plot;
#[cfg(feature = "test-support")]
pub mod progress;
#[cfg(not(feature = "test-support"))]
mod progress;
mod random_targets;
mod several_modes;
// Lookahead in copies of the game (`Engine::fork_for`); feature `fork`: the
// house's bounded search at a host, and training and evaluation.
#[cfg(any(test, feature = "fork"))]
mod simulation;
#[cfg(any(test, feature = "fork"))]
pub use simulation::{DeckKnowledge, ForkRefusal, PriorFault, PublicPrior};
mod restricted_offer;
mod spend_riders;
// Fuzzer invariants (`fuzz` feature;
// `docs/cards/verification-hooks.md`).
#[cfg(any(test, feature = "fuzz"))]
mod invariants;

#[cfg(test)]
mod activation_capture_tests;
#[cfg(test)]
mod activation_choice_tests;
#[cfg(test)]
mod activation_flow_tests;
#[cfg(test)]
mod activation_target_tests;
#[cfg(test)]
mod active_left_tests;
#[cfg(test)]
mod amount_sign_tests;
#[cfg(test)]
mod answer_door_tests;
#[cfg(test)]
mod arrange_tests;
#[cfg(test)]
mod arrival_tests;
#[cfg(test)]
mod attach_flow_tests;
#[cfg(test)]
mod attack_sacrifice_tests;
#[cfg(test)]
mod automation_tests;
#[cfg(test)]
mod banding_tests;
#[cfg(test)]
mod base_sharing_tests;
#[cfg(test)]
mod block_requirement_tests;
#[cfg(test)]
mod camouflage_tests;
#[cfg(test)]
mod capability_tests;
#[cfg(test)]
mod cast_face_tests;
#[cfg(test)]
mod cast_trigger_flow_tests;
#[cfg(test)]
mod cast_ways_tests;
#[cfg(test)]
mod chosen_tests;
#[cfg(test)]
mod claim_tests;
#[cfg(test)]
mod cleanup_tests;
#[cfg(test)]
mod colorless_first_tests;
#[cfg(test)]
mod combat_choice_tests;
#[cfg(test)]
mod combo_tests;
#[cfg(test)]
mod commander_tests;
#[cfg(test)]
mod concession_tests;
#[cfg(test)]
mod condition_tests;
#[cfg(test)]
mod convoke_tests;
#[cfg(test)]
mod cost_flow_tests;
#[cfg(test)]
mod counted_pt_tests;
#[cfg(test)]
mod cycles_trigger_tests;
#[cfg(test)]
mod cycling_tests;
#[cfg(test)]
mod damage_history_tests;
#[cfg(test)]
mod day_night_tests;
#[cfg(test)]
mod delve_link_tests;
#[cfg(test)]
mod departed_control_tests;
#[cfg(test)]
mod dies_flow_tests;
#[cfg(test)]
mod discard_top_tests;
#[cfg(test)]
mod draw_skip_tests;
#[cfg(test)]
mod draw_tests;
#[cfg(test)]
mod echo_payment_tests;
#[cfg(test)]
mod echo_trigger_tests;
#[cfg(test)]
mod enter_tests;
#[cfg(test)]
mod entry_counter_transaction_tests;
#[cfg(test)]
mod etb_flow_tests;
#[cfg(test)]
mod fight_tests;
#[cfg(test)]
mod flanking_tests;
#[cfg(test)]
mod flash_haste_flow_tests;
#[cfg(test)]
mod flashback_tests;
#[cfg(test)]
mod fog_disenchant_flow_tests;
#[cfg(test)]
mod for_each_count_tests;
#[cfg(test)]
mod graveyard_order_tests;
#[cfg(test)]
mod joint_tests;
#[cfg(test)]
mod pile_block_tests;
#[cfg(test)]
mod remove_from_combat_tests;
#[cfg(test)]
mod requirements_tests;
#[cfg(test)]
mod state_trigger_tests;
#[cfg(test)]
mod timing_window_tests;
#[cfg(test)]
mod upkeep_flow_tests;
#[cfg(test)]
mod upkeep_permission_tests;

#[cfg(test)]
mod archenemy_tests;
#[cfg(test)]
mod cancel_cast_tests;
#[cfg(test)]
mod cast_basics_tests;
#[cfg(test)]
mod coin_replacement_tests;
#[cfg(test)]
mod combat_flow_tests;
#[cfg(test)]
mod combat_skip_tests;
#[cfg(test)]
mod command_emblems_tests;
#[cfg(test)]
mod dual_kicker_tests;
#[cfg(test)]
mod end_step_tests;
#[cfg(test)]
mod enter_zone_tests;
#[cfg(test)]
mod event_object_damage_tests;
#[cfg(test)]
mod event_player_tests;
#[cfg(test)]
mod exile_keyword_tests;
#[cfg(test)]
mod extra_turn_tests;
#[cfg(test)]
mod foretell_tests;
#[cfg(test)]
mod game_end_tests;
#[cfg(test)]
mod granted_offer_tests;
#[cfg(test)]
mod granted_this_tests;
#[cfg(test)]
mod hand_effects_flow_tests;
#[cfg(test)]
mod hand_size_tests;
#[cfg(test)]
mod helix_flow_tests;
#[cfg(test)]
mod house_rules_tests;
#[cfg(test)]
mod if_you_do_tests;
#[cfg(test)]
mod investigate_tests;
#[cfg(test)]
mod keyword_tests;
#[cfg(test)]
mod kicker_shapes_tests;
#[cfg(test)]
mod land_drop_flow_tests;
#[cfg(test)]
mod land_mana_tests;
#[cfg(test)]
mod land_play_tests;
#[cfg(test)]
mod land_type_tests;
#[cfg(test)]
mod leave_probe_tests;
#[cfg(test)]
mod leave_tests;
#[cfg(test)]
mod loop_false_positive_tests;
#[cfg(test)]
mod loop_tests;
#[cfg(test)]
mod loyalty_flow_tests;
#[cfg(test)]
mod m2_tests;
#[cfg(test)]
mod madness_tests;
#[cfg(test)]
mod mana_criteria_tests;
#[cfg(test)]
mod mana_flow_tests;
#[cfg(test)]
mod mana_tests;
#[cfg(test)]
mod mass_flow_tests;
#[cfg(test)]
mod mdfc_tests;
#[cfg(test)]
mod mechanics_tests;
#[cfg(test)]
mod mind_twist_tests;
#[cfg(test)]
mod miracle_tests;
#[cfg(test)]
mod modal_flow_tests;
#[cfg(test)]
mod monarch_table_tests;
#[cfg(test)]
mod monarch_tests;
#[cfg(test)]
mod native_pack_tests;
#[cfg(test)]
mod offer_tests;
#[cfg(test)]
mod opening_rules_tests;
#[cfg(test)]
mod pact_payment_tests;
#[cfg(test)]
mod pay_in_cast_tests;
#[cfg(test)]
mod pay_window_tests;
#[cfg(test)]
mod per_turn_reset_tests;
#[cfg(test)]
mod phasing_tests;
#[cfg(test)]
mod planar_tests;
#[cfg(test)]
mod player_damage_tests;
#[cfg(test)]
mod printed_tests;
#[cfg(test)]
mod priority_after_resolve_tests;
#[cfg(test)]
mod priority_giant_tests;
#[cfg(test)]
mod priority_tests;
#[cfg(test)]
mod protection_flow_tests;
#[cfg(test)]
mod pump_flow_tests;
#[cfg(test)]
mod rebound_tests;
#[cfg(test)]
mod recorded_lockstep_tests;
#[cfg(test)]
mod redirection_tests;
#[cfg(test)]
mod reflexive_tests;
#[cfg(test)]
mod refusal_tests;
#[cfg(test)]
mod regen_flow_tests;
#[cfg(test)]
mod regenerate_tests;
#[cfg(test)]
mod removal_flow_tests;
#[cfg(test)]
mod replay_basics_tests;
#[cfg(test)]
mod resolution_tests;
#[cfg(test)]
mod restricted_offer_tests;
#[cfg(test)]
mod reveal_tests;
#[cfg(test)]
mod reversal_tests;
#[cfg(test)]
mod s3_tests;
#[cfg(test)]
mod s4_tests;
#[cfg(test)]
mod s6_tests;
#[cfg(test)]
mod s7_tests;
#[cfg(test)]
mod s7b_tests;
#[cfg(test)]
mod s7c_tests;
#[cfg(test)]
mod sacrifice_flow_tests;
#[cfg(test)]
mod saga_tests;
#[cfg(test)]
mod search_tests;
#[cfg(test)]
mod self_subject_tests;
#[cfg(test)]
mod sickness_tests;
#[cfg(test)]
mod simulation_tests;
#[cfg(test)]
mod speed_tests;
#[cfg(test)]
mod split_card_tests;
#[cfg(test)]
mod stack_flow_tests;
#[cfg(test)]
mod static_controller_tests;
#[cfg(test)]
mod static_flow_tests;
#[cfg(test)]
mod static_loop_tests;
#[cfg(test)]
mod strike_flow_tests;
#[cfg(test)]
mod suspend_cast_tests;
#[cfg(test)]
pub(crate) mod synthetic;
#[cfg(test)]
mod table_flow_tests;
#[cfg(test)]
mod target_tests;
#[cfg(test)]
mod targeting_flow_tests;
#[cfg(test)]
mod tax_window_tests;
#[cfg(test)]
mod team_tests;
#[cfg(test)]
#[allow(dead_code)] // part of it is for the card test crates (`baylee-card-testkit`)
pub(crate) mod testkit;
#[cfg(test)]
mod tests;
#[cfg(test)]
mod this_object_tests;
#[cfg(test)]
mod thrun_tests;
#[cfg(test)]
mod token_tests;
#[cfg(test)]
mod tower_supplies_tests;
#[cfg(test)]
mod trample_division_tests;
#[cfg(test)]
mod trigger_order_tests;
#[cfg(test)]
mod trigger_target_tests;
#[cfg(test)]
mod turn_basics_tests;
#[cfg(test)]
mod turn_giant_tests;
#[cfg(test)]
mod turn_start_tests;
#[cfg(test)]
mod twin_pump_tests;
#[cfg(test)]
mod undying_tests;
#[cfg(test)]
mod untap_tests;
#[cfg(test)]
mod vocabulary_tests;
#[cfg(test)]
mod vote_tests;
#[cfg(test)]
mod w1_tests;
#[cfg(test)]
mod walker_tests;
#[cfg(test)]
mod ward_tests;
#[cfg(test)]
mod waterbend_tests;
#[cfg(test)]
mod wave29_becomes_target_tests;
#[cfg(test)]
mod werewolf_tests;
#[cfg(test)]
mod x_flow_tests;

#[cfg(test)]
mod scrap_trawler_tests;

#[cfg(test)]
mod counter_flow_tests;
#[cfg(test)]
mod courser_tests;
#[cfg(test)]
mod tear_asunder_tests;
#[cfg(test)]
mod trick_flow_tests;

#[cfg(test)]
mod dauthi_tests;

#[cfg(test)]
mod variable_payment_tests;

#[cfg(test)]
mod self_target_tests;

#[cfg(test)]
mod damage_resume_tests;

#[cfg(test)]
mod source_resume_tests;

#[cfg(test)]
mod cost_source_lki_tests;

#[cfg(test)]
mod trigger_source_tests;

#[cfg(test)]
mod target_incarnation_tests;

#[cfg(test)]
mod granted_tests;

#[cfg(test)]
mod dungeon_tests;

#[cfg(test)]
mod ice_dynamic_limit_tests;
