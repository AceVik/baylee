//! Full decision transaction for failures discovered during automatic resolution.
//!
//! Unlike an illegal UI answer, a numerical capacity failure can be discovered
//! after costs and nested effects ran. Restore the whole driver, not just the
//! payment pool. Exhaustive destructuring makes every new Engine field join it.
#[allow(clippy::wildcard_imports)]
use super::*;

#[allow(clippy::struct_excessive_bools)] // Exact snapshot of the driver's independent latches.
#[derive(Clone)]
#[doc(hidden)]
pub struct Checkpoint<D: LoopDetection = DetectLoops> {
    /// The game without its journal, which only grows (`Journal`): its
    /// length is kept instead, and a restore cuts it back to that, as
    /// `GameState::roll_back` does. A shared journal would be copied whole
    /// by the answer's first event, once per answer, as long as the game.
    state: GameState,
    journal: crate::event::JournalMark,
    pending: Pending,
    house_rules: HouseRules,
    passes: u8,
    priority_holder: Option<PlayerId>,
    resolve_next: bool,
    regrant_priority: Option<PlayerId>,
    mulligans: Option<Vec<mulligan::SeatMulligan>>,
    combat_declared: CombatDeclared,
    cleanup: Cleanup,
    loyalty_used_this_turn: Vec<baylee_core::ids::DamageSourceRef>,
    awaiting_answer: bool,
    resolution: Option<Resolution>,
    effect_plays: Vec<effect_play::EffectPlay>,
    player_control: player_control::PlayerControl,
    combat_damage: Option<crate::damage::DamageWork>,
    attack_sacrifice: Option<attack_sacrifice::AttackSacrificeWork>,
    mana_window: Option<PaymentWindow>,
    trigger_scan_seq: u64,
    pending_plan: Option<PlanKind>,
    library_action_tops: Option<Vec<Option<ObjectId>>>,
    loyalty_player_choice: Option<PlayerId>,
    loyalty_paid: Option<crate::object::PaidRecord>,
    activation: ActivationContinuations<D>,
    activation_target_players: Vec<PlayerId>,
    activation_cost_choices: Vec<Vec<ObjectId>>,
    activation_second_targets: Option<SmallVec<[ObjectId; 1]>>,
    activation_target_references: crate::sources::TargetReferences,
    activation_targets_answered: bool,
    activation_x: Option<u32>,
    activation_graveyard: Option<PlayerId>,
    related: Option<Box<super::related::RelatedTargets>>,
    activation_phyrexian: Vec<bool>,
    activation_either_branches: Vec<bool>,
    activation_counter_removals: Vec<(ObjectId, baylee_cards_dsl::CounterKind)>,
    activation_pending_counter_object: Option<ObjectId>,
    activation_division: Vec<u32>,
    activating_abilities: Option<(ObjectId, crate::object::AbilityList)>,
    activating_grant: Option<(ObjectId, u32, crate::effects::GrantedAbility)>,
    capabilities: Vec<baylee_core::preset::SeatCapabilities>,
    entry_scan_seq: u64,
    entry_questions: VecDeque<(ObjectId, PlayerId, progress::EntryAsk)>,
    delayed_queue: VecDeque<(PlayerId, crate::state::DelayedAction)>,
    synthetic_fx: rustc_hash::FxHashMap<ObjectId, &'static [baylee_cards_dsl::Effect]>,
    cast_wizard: Option<Box<cast_wizard::CastWizard>>,
    trigger_queue: VecDeque<trigger::PendingTrigger>,
    agreed_draw: bool,
    automation: Vec<crate::choice::SeatAutomation>,
    loop_control: D,
}

impl<D: LoopDetection> Checkpoint<D> {
    /// Saved game and the trigger prefix restored when a payment is cancelled.
    pub(super) fn payment_fingerprint(&self) -> u64 {
        crate::state::structural_fingerprint(&(
            self.state.snapshot_hash(),
            self.journal.entries,
            self.trigger_scan_seq,
            self.trigger_queue.len(),
            self.priority_holder,
            self.passes,
        ))
    }

    #[allow(clippy::too_many_lines)] // one line per engine field: the list is the guard
    #[doc(hidden)]
    pub fn capture<L: CardLookup>(engine: &Engine<L, D>) -> Self {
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
            activation_target_choice: _,
            target_total: _,
            activation_payment: _,
            activation_mode: _,
            activation_target_players,
            activation_cost_choices,
            activation_second_targets,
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
        } = engine;
        Self {
            state: clone_without_journal(state),
            journal: state.journal.mark(),
            pending: pending.clone(),
            house_rules: house_rules.clone(),
            passes: *passes,
            priority_holder: *priority_holder,
            resolve_next: *resolve_next,
            regrant_priority: *regrant_priority,
            mulligans: mulligans.clone(),
            combat_declared: *combat_declared,
            cleanup: *cleanup,
            loyalty_used_this_turn: loyalty_used_this_turn.clone(),
            awaiting_answer: *awaiting_answer,
            resolution: resolution.clone(),
            effect_plays: effect_plays.clone(),
            player_control: player_control.clone(),
            combat_damage: combat_damage.clone(),
            attack_sacrifice: attack_sacrifice.clone(),
            mana_window: mana_window.clone(),
            trigger_scan_seq: *trigger_scan_seq,
            pending_plan: pending_plan.clone(),
            library_action_tops: library_action_tops.clone(),
            loyalty_player_choice: *loyalty_player_choice,
            loyalty_paid: loyalty_paid.clone(),
            activation: ActivationContinuations::capture(engine),
            activation_target_players: activation_target_players.clone(),
            activation_cost_choices: activation_cost_choices.clone(),
            activation_second_targets: activation_second_targets.clone(),
            activation_target_references: activation_target_references.clone(),
            activation_targets_answered: *activation_targets_answered,
            activation_x: *activation_x,
            activation_graveyard: *activation_graveyard,
            related: related.clone(),
            activation_phyrexian: activation_phyrexian.clone(),
            activation_either_branches: activation_either_branches.clone(),
            activation_counter_removals: activation_counter_removals.clone(),
            activation_pending_counter_object: *activation_pending_counter_object,
            activation_division: activation_division.clone(),
            activating_abilities: activating_abilities.clone(),
            activating_grant: *activating_grant,
            capabilities: capabilities.clone(),
            entry_scan_seq: *entry_scan_seq,
            entry_questions: entry_questions.clone(),
            delayed_queue: delayed_queue.clone(),
            synthetic_fx: synthetic_fx.clone(),
            cast_wizard: cast_wizard.clone(),
            trigger_queue: trigger_queue.clone(),
            agreed_draw: *agreed_draw,
            automation: automation.clone(),
            loop_control: loop_control.clone(),
        }
    }

    #[allow(clippy::too_many_lines)] // one line per engine field: the list is the guard
    #[doc(hidden)]
    pub fn restore<L: CardLookup>(self, engine: &mut Engine<L, D>) {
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
            activation_target_choice: _,
            target_total: _,
            activation_payment: _,
            activation_mode: _,
            activation_target_players,
            activation_cost_choices,
            activation_second_targets,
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
        } = engine;
        let mut journal = std::mem::take(&mut state.journal);
        journal.return_to(self.journal);
        *state = self.state;
        state.journal = journal;
        *pending = self.pending;
        *house_rules = self.house_rules;
        *passes = self.passes;
        *priority_holder = self.priority_holder;
        *resolve_next = self.resolve_next;
        *regrant_priority = self.regrant_priority;
        *mulligans = self.mulligans;
        *combat_declared = self.combat_declared;
        *cleanup = self.cleanup;
        *loyalty_used_this_turn = self.loyalty_used_this_turn;
        *awaiting_answer = self.awaiting_answer;
        *resolution = self.resolution;
        *effect_plays = self.effect_plays;
        *player_control = self.player_control;
        *combat_damage = self.combat_damage;
        *attack_sacrifice = self.attack_sacrifice;
        *mana_window = self.mana_window;
        *trigger_scan_seq = self.trigger_scan_seq;
        *pending_plan = self.pending_plan;
        *library_action_tops = self.library_action_tops;
        *loyalty_player_choice = self.loyalty_player_choice;
        *loyalty_paid = self.loyalty_paid;
        *activation_target_players = self.activation_target_players;
        *activation_cost_choices = self.activation_cost_choices;
        *activation_second_targets = self.activation_second_targets;
        *activation_target_references = self.activation_target_references;
        *activation_targets_answered = self.activation_targets_answered;
        *activation_x = self.activation_x;
        *activation_graveyard = self.activation_graveyard;
        *related = self.related;
        *activation_phyrexian = self.activation_phyrexian;
        *activation_either_branches = self.activation_either_branches;
        *activation_counter_removals = self.activation_counter_removals;
        *activation_pending_counter_object = self.activation_pending_counter_object;
        *activation_division = self.activation_division;
        *activating_abilities = self.activating_abilities;
        *activating_grant = self.activating_grant;
        *capabilities = self.capabilities;
        *entry_scan_seq = self.entry_scan_seq;
        *entry_questions = self.entry_questions;
        *delayed_queue = self.delayed_queue;
        *synthetic_fx = self.synthetic_fx;
        *cast_wizard = self.cast_wizard;
        *trigger_queue = self.trigger_queue;
        *agreed_draw = self.agreed_draw;
        *automation = self.automation;
        *loop_control = self.loop_control;
        self.activation.restore(engine);
    }
}

/// Release the shared journal immediately so the next event can append in place.
fn clone_without_journal(state: &GameState) -> GameState {
    let mut kept = state.clone();
    drop(std::mem::take(&mut kept.journal));
    kept
}

/// The activation continuations retained across questions and suspended payment.
#[derive(Clone)]
struct ActivationContinuations<D: LoopDetection> {
    target_choice: targeting::ActivationTargetChoice,
    target_total: Option<Box<super::target_total::TargetTotal>>,
    payment: Option<abilities::ActivationPayment<D>>,
    mode: Option<abilities::ActivationMode>,
}

impl<D: LoopDetection> ActivationContinuations<D> {
    fn capture<L: CardLookup>(engine: &Engine<L, D>) -> Self {
        Self {
            target_choice: engine.activation_target_choice.clone(),
            target_total: engine.target_total.clone(),
            payment: engine.activation_payment.clone(),
            mode: engine.activation_mode,
        }
    }

    fn restore<L: CardLookup>(self, engine: &mut Engine<L, D>) {
        engine.activation_target_choice = self.target_choice;
        engine.target_total = self.target_total;
        engine.activation_payment = self.payment;
        engine.activation_mode = self.mode;
    }
}
