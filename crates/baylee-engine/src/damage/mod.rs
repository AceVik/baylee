//! One simultaneous damage event: collect, replace/prevent, then commit.
//!
//! No damage result is written until every affected player's choices have
//! finished (CR 120.4, 510.2, 615.7, 616.1). Parts retain their identity and
//! application history through redirection; new recipients can therefore
//! choose their own effects without allowing a redirect to loop (CR 614.5).

use crate::choice::{
    DamageChoiceId, DamageEffectKind, DamageEffectOption, DamagePartView, Pending, PlayerAction,
};
use crate::event::DamageTarget;
use crate::prevention::{ShieldKind, ShieldOrigin};
use crate::state::GameState;
use baylee_cards_dsl::{CounterKind, KeywordSet};
use baylee_core::ids::{EffectId, ObjectId, PlayerId};

mod batch57;
mod candidates;
mod commit;
pub(crate) use commit::initial_excess_threshold;
mod counter_result;
mod ice_combat;
mod life_result;
#[cfg(test)]
mod prevention_tests;
mod recipient_lock;
#[cfg(test)]
mod tests;

/// Damage assigned before any replacement or prevention is applied.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[doc(hidden)]
pub struct Assignment {
    pub source: ObjectId,
    pub source_version: Option<u32>,
    pub recipient: DamageTarget,
    pub amount: u32,
    pub is_combat: bool,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
enum EffectKey {
    FaceUp(baylee_core::ids::DamageSourceRef),
    ShieldCounter(baylee_core::ids::DamageSourceRef),
    Shield(u64),
    ShieldSource(u64, baylee_core::ids::DamageSourceRef),
    Continuous(EffectId),
    ContinuousForSource(EffectId, baylee_core::ids::DamageSourceRef),
    SourcePrevention {
        effect: EffectId,
        source: baylee_core::ids::DamageSourceRef,
        scope: Option<DamageTarget>,
    },
    MayRedirect(EffectId),
    Paid,
}

/// The instruction that caused damage, independent of its damage source.
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub(crate) struct DamageCause {
    pub object: baylee_core::ids::DamageSourceRef,
    pub targets: Vec<baylee_core::ids::DamageSourceRef>,
}

#[derive(Clone, Debug, PartialEq, Eq, Hash)]
struct Part {
    view: DamagePartView,
    cause: Option<DamageCause>,
    source_version: Option<u32>,
    recipient_version: Option<u32>,
    keywords: KeywordSet,
    controller: PlayerId,
    applied: Vec<EffectKey>,
    // Per-point prevention can apply once to each point of unpreventable
    // damage. Such points remain present, so count those applications.
    counters_applied: Vec<(EffectKey, u32)>,
}

#[derive(Clone, Debug, PartialEq, Eq, Hash)]
struct Candidate {
    key: EffectKey,
    option: DamageEffectOption,
    recipient: DamageTarget,
}

#[derive(Clone, Debug, PartialEq, Eq)]
struct PreventThenRider {
    key: EffectKey,
    controller: PlayerId,
    source: ObjectId,
    source_version: Option<u32>,
    event_object: Option<ObjectId>,
    event_source_version: Option<u32>,
    damaged_player: Option<PlayerId>,
    damaged_object: Option<ObjectId>,
    prevented: u32,
    only_if_prevented: bool,
    text: crate::text_changes::TextChangeMap,
    chosen_subtype: Option<baylee_core::ids::SubtypeId>,
    chosen_color: Option<baylee_core::mana::ManaColor>,
    then: baylee_cards_dsl::DamageRider,
}

impl std::hash::Hash for PreventThenRider {
    fn hash<H: std::hash::Hasher>(&self, state: &mut H) {
        self.key.hash(state);
        self.controller.hash(state);
        self.source.hash(state);
        self.source_version.hash(state);
        self.event_object.hash(state);
        if let Some(ver) = self.event_source_version {
            (585_u16, 1_u8, ver).hash(state);
        }
        if let Some(player) = self.damaged_player {
            player.hash(state);
        }
        if let Some(obj) = self.damaged_object {
            (585_u16, obj).hash(state);
        }
        self.prevented.hash(state);
        if !self.only_if_prevented {
            (585_u16, 2_u8, false).hash(state);
        }
        self.text.hash(state);
        self.chosen_subtype.hash(state);
        self.chosen_color.hash(state);
        self.then.hash(state);
    }
}

pub(super) fn rider_damaged_player(
    recipient: DamageTarget,
    then: baylee_cards_dsl::DamageRider,
) -> Option<PlayerId> {
    use baylee_cards_dsl::{Effect, PlayerRel};
    let DamageTarget::Player(player) = recipient else {
        return None;
    };
    then.instruction()
        .iter()
        .any(|op| {
            matches!(
                op,
                Effect::ExileTop {
                    who: PlayerRel::DamagedPlayer | PlayerRel::EventPlayer,
                    ..
                } | Effect::Mill {
                    target: PlayerRel::DamagedPlayer | PlayerRel::EventPlayer,
                    ..
                } | Effect::Rad {
                    who: PlayerRel::DamagedPlayer | PlayerRel::EventPlayer,
                    ..
                } | Effect::DrawCardsFor {
                    who: PlayerRel::DamagedPlayer | PlayerRel::EventPlayer,
                    ..
                }
            )
        })
        .then_some(player)
}

pub(super) fn rider_damaged_object(
    recipient: DamageTarget,
    then: baylee_cards_dsl::DamageRider,
) -> Option<ObjectId> {
    use baylee_cards_dsl::Effect;
    let DamageTarget::Object(id) = recipient else {
        return None;
    };
    then.instruction()
        .iter()
        .any(|op| {
            matches!(
                op,
                Effect::AddCounterDamagedObject { .. } | Effect::ShuffleDamagedObjectIntoLibrary
            )
        })
        .then_some(id)
}

/// A damage event suspended only on its own replacement decisions.
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
#[doc(hidden)]
pub struct DamageWork {
    id: u64,
    step: u64,
    parts: Vec<Part>,
    option_keys: Vec<(EffectKey, DamageTarget)>,
    question: Option<PendingDamage>,
    paid: Option<(u32, ShieldOrigin, PlayerId)>,
    recipient_lock: Option<recipient_lock::RecipientLock>,
    unpreventable: bool,
    life_gains: Vec<(PlayerId, u32)>,
    then_riders: Vec<PreventThenRider>,
    consumed_shields: Vec<u64>,
    locked_matching_shields: Vec<(u64, baylee_core::ids::DamageSourceRef)>,
    source_prevention_used: Vec<(
        EffectId,
        baylee_core::ids::DamageSourceRef,
        Option<DamageTarget>,
        u32,
    )>,
    counter_removals: Vec<(ObjectId, u32, CounterKind, u32)>,
    result_plans: Option<Vec<crate::replacement::counter_order::CounterPlacementPlan>>,
    result_question: Option<usize>,
    complete: bool,
}

#[derive(Clone, Debug, PartialEq, Eq, Hash)]
enum PendingDamage {
    Effect(Vec<Candidate>),
    Allocation { candidate: Candidate, total: u32 },
    OptionalRedirect { candidate: Candidate },
}

#[cfg(test)]
thread_local! {
    /// Set, a chooser offered more than one effect is always asked their
    /// order: the engine as it was, for `protection_flow_tests`, which holds
    /// the change to removing that question and nothing else, and
    /// `recorded_lockstep_tests`.
    pub(crate) static ASK_EVERY_ORDER: std::cell::Cell<bool> =
        const { std::cell::Cell::new(false) };
}

/// Whether the order in which one chooser's `options` apply can change what
/// the event does, and so whether the chooser is asked for it.
///
/// CR 616.1 has the affected object's controller (or the affected player)
/// choose among the effects that try to modify how the event affects that
/// object or player. Effects that each modify damage no other option
/// touches, on behalf of an effect no other option shares, and that only
/// prevent it, give the same result in every order: protection from black
/// on two different creatures under Plague Spitter (Carbon's ladder game
/// hc-expert-b/game-0011, turn 13) is one effect on each creature and
/// nothing to choose between.
///
/// One redirection among them changes nothing either when what it sends
/// meets the same effects in every order: nothing at its destination may
/// spend a budget, so every option there is prevention that is never spent
/// (`never_spent`). Pariah sending seat 0's Pestilence damage to a Paladin
/// en-Vec beside the Paladin's own (hc-expert-d2/game-0010, turn 14): the
/// redirected point meets the Paladin's protection after either answer, and
/// both points are prevented. The rest keep the question as before: a
/// shared effect (one shield over several recipients, bought prevention)
/// spends one budget, a second redirection, a reflection, an amount
/// replacement or a face-up turn changes what the other effects see, a
/// redirection onto a shield decides what the shield is spent on, and a
/// counter removal applies point by point when it is chosen and all at once
/// when it is not.
fn order_matters(options: &[Candidate]) -> bool {
    #[cfg(test)]
    if ASK_EVERY_ORDER.with(std::cell::Cell::get) {
        return true;
    }
    let meet = options.iter().enumerate().any(|(at, option)| {
        options[..at].iter().any(|earlier| {
            earlier.key == option.key
                || matches!(
                    (earlier.key, option.key),
                    (EffectKey::ShieldSource(a, _), EffectKey::ShieldSource(b, _)) if a == b
                )
                || earlier
                    .option
                    .parts
                    .iter()
                    .any(|part| option.option.parts.contains(part))
        })
    });
    if meet {
        return true;
    }
    let mut redirections = options.iter().filter_map(|c| match c.option.kind {
        DamageEffectKind::Redirect { to } => Some(to),
        _ => None,
    });
    let destination = redirections.next();
    if redirections.next().is_some() {
        return true;
    }
    options.iter().any(|option| match option.option.kind {
        DamageEffectKind::Redirect { .. } => false,
        _ if never_spent(option) => false,
        DamageEffectKind::ReplaceAmount { .. }
            if matches!(option.key, EffectKey::ContinuousForSource(..))
                && destination.is_none() =>
        {
            false
        }
        kind => !only_prevents(kind) || Some(option.recipient) == destination,
    })
}

/// Prevention that prevents all the damage it applies to and is never spent
/// doing so (protection, Fog, "all damage that would be dealt by
/// artifacts"): damage a redirection brings to its recipient meets it the
/// same way whenever it arrives. Per-source prevention may instead carry an
/// amount threshold, so its eligibility can change with another replacement.
fn never_spent(candidate: &Candidate) -> bool {
    !matches!(candidate.key, EffectKey::ContinuousForSource(..))
        && matches!(
            candidate.option.kind,
            DamageEffectKind::Protection
                | DamageEffectKind::PreventAll
                | DamageEffectKind::PreventCombat
        )
}

/// An effect that prevents some or all of the damage it was offered for and
/// does nothing else to the event; a life gain it brings is a result held
/// to the commit (CR 120.4, 615.5).
fn only_prevents(kind: DamageEffectKind) -> bool {
    match kind {
        DamageEffectKind::PreventNext { .. }
        | DamageEffectKind::PreventThisEvent { .. }
        | DamageEffectKind::PreventCombat
        | DamageEffectKind::Protection
        | DamageEffectKind::PreventAll
        | DamageEffectKind::PreventFromSource { .. } => true,
        DamageEffectKind::ReplaceAmount { .. }
        | DamageEffectKind::MultiplyDamage { .. }
        | DamageEffectKind::AddDamage { .. }
        | DamageEffectKind::Reflect { .. }
        | DamageEffectKind::RemoveShieldCounter
        | DamageEffectKind::TurnFaceUp { .. }
        | DamageEffectKind::Redirect { .. }
        | DamageEffectKind::RedirectNext { .. }
        | DamageEffectKind::RemoveCounter { .. } => false,
    }
}

pub(super) fn recipient_forbids_prevention_or_redirection(
    state: &GameState,
    recipient: DamageTarget,
) -> bool {
    let DamageTarget::Object(id) = recipient else {
        return false;
    };
    let Some(obj) = state.object(id) else {
        return false;
    };
    state.effects.iter().any(|fx| {
        matches!(
            fx.modifier,
            baylee_cards_dsl::Modifier::DamageToItCantBePreventedOrRedirected
        ) && crate::effects::applies_to(state, fx, obj)
    })
}

impl DamageWork {
    pub(crate) fn is_waiting_yes_no(&self) -> bool {
        self.result_question.is_some()
            || matches!(self.question, Some(PendingDamage::OptionalRedirect { .. }))
    }

    #[doc(hidden)]
    pub fn new(state: &mut GameState, assignments: Vec<Assignment>) -> Self {
        let id = state.next_damage_batch;
        state.next_damage_batch = id.checked_add(1).expect("damage identity exhausted");
        let parts = assignments
            .into_iter()
            .filter(|a| a.amount > 0)
            .enumerate()
            .map(|(index, a)| {
                let object = state.damage_source(a.source, a.source_version);
                let chars = object.map(crate::object::GameObject::characteristics);
                Part {
                    cause: None,
                    view: DamagePartView {
                        id: u32::try_from(index).expect("too many damage parts"),
                        source: a.source,
                        recipient: a.recipient,
                        amount: a.amount,
                        is_combat: a.is_combat,
                        preventable: !crate::combat::unpreventable(state, a.source, a.is_combat)
                            && !recipient_forbids_prevention_or_redirection(state, a.recipient),
                    },
                    source_version: a.source_version.or_else(|| object.map(|o| o.version)),
                    recipient_version: match a.recipient {
                        DamageTarget::Player(_) => None,
                        DamageTarget::Object(id) => state.object(id).map(|o| o.version),
                    },
                    keywords: chars.map_or(KeywordSet::default(), |c| c.keywords),
                    controller: object
                        .map(|o| o.controller)
                        .or_else(|| {
                            state
                                .ltb_controllers
                                .iter()
                                .find(|(id, _)| *id == a.source)
                                .map(|(_, p)| *p)
                        })
                        .unwrap_or(state.turn.active),
                    applied: Vec::new(),
                    counters_applied: Vec::new(),
                }
            })
            .collect();
        Self {
            id,
            step: 0,
            parts,
            option_keys: Vec::new(),
            question: None,
            paid: None,
            recipient_lock: None,
            unpreventable: false,
            life_gains: Vec::new(),
            then_riders: Vec::new(),
            consumed_shields: Vec::new(),
            locked_matching_shields: Vec::new(),
            source_prevention_used: Vec::new(),
            counter_removals: Vec::new(),
            result_plans: None,
            result_question: None,
            complete: false,
        }
    }

    pub(crate) fn with_recipient_lock(
        mut self,
        filter: &'static baylee_cards_dsl::Filter,
        you: PlayerId,
        context: crate::text_changes::RuleContext,
    ) -> Self {
        self.recipient_lock = Some(recipient_lock::RecipientLock {
            filter,
            you,
            context,
        });
        self
    }

    /// Exclude prevention only; redirection and other replacements still apply.
    pub(crate) fn with_unpreventable(mut self) -> Self {
        self.unpreventable = true;
        for part in &mut self.parts {
            part.view.preventable = false;
        }
        self
    }

    fn recipient_locked(&self, state: &GameState, recipient: DamageTarget) -> bool {
        recipient_forbids_prevention_or_redirection(state, recipient)
            || self
                .recipient_lock
                .is_some_and(|lock| lock.matches(state, recipient))
    }

    /// Add prevention scoped to this event's lineage, including redirected
    /// descendants. It cannot leak into another instruction's damage.
    pub(crate) fn with_paid_prevention(
        mut self,
        amount: u32,
        origin: ShieldOrigin,
        player: PlayerId,
    ) -> Self {
        if amount > 0 {
            self.paid = Some((amount, origin, player));
        }
        self
    }

    pub(crate) fn fingerprint(&self) -> u64 {
        crate::state::structural_fingerprint(self)
    }

    fn choice_id(&self) -> DamageChoiceId {
        DamageChoiceId {
            batch: self.id,
            step: self.step,
        }
    }

    fn views(&self, ids: &[u32]) -> Vec<DamagePartView> {
        self.parts
            .iter()
            .filter(|p| ids.contains(&p.view.id))
            .map(|p| p.view.clone())
            .collect()
    }

    /// Continue until a meaningful player decision, or until damage is dealt.
    #[doc(hidden)]
    pub fn advance(&mut self, state: &mut GameState) -> Option<Pending> {
        if self.complete {
            return None;
        }
        if self.result_plans.is_none() {
            if let Some(pending) = self.prepare(state) {
                return Some(pending);
            }
            self.plan_counter_results(state);
        }
        if let Some(pending) = self.prepare_counter_results(state) {
            return Some(pending);
        }
        self.commit(state);
        self.complete = true;
        None
    }

    /// Resolve a non-combat cost damage batch (`CostPart::DealDamageToYou`) to
    /// completion, applying deterministic default answers if multiple
    /// competing replacement/prevention effects ask an ordering question.
    pub(crate) fn finish_cost_damage(&mut self, state: &mut GameState) {
        let mut pending = self.advance(state);
        while let Some(question) = pending {
            let answer = match question {
                Pending::ChooseDamageEffect {
                    choice, options, ..
                } => PlayerAction::ChooseDamageEffect {
                    choice,
                    effect: options[0].id,
                },
                Pending::AllocatePrevention {
                    choice,
                    damage,
                    total,
                    ..
                } => {
                    let mut left = total;
                    let allocation = damage
                        .iter()
                        .map(|part| {
                            let share = left.min(part.amount);
                            left -= share;
                            (part.id, share)
                        })
                        .collect();
                    PlayerAction::AllocatePrevention { choice, allocation }
                }
                Pending::YesNo { .. } => PlayerAction::YesNo(false),
                _ => unreachable!("unexpected pending during cost damage"),
            };
            pending = self.answer(state, &answer);
        }
    }

    fn prepare(&mut self, state: &mut GameState) -> Option<Pending> {
        loop {
            state.refresh_characteristics();
            for part in &mut self.parts {
                part.view.preventable = !self.unpreventable
                    && !crate::combat::unpreventable(state, part.view.source, part.view.is_combat)
                    && !recipient_forbids_prevention_or_redirection(state, part.view.recipient)
                    && !self
                        .recipient_lock
                        .is_some_and(|lock| lock.matches(state, part.view.recipient));
            }
            let mut options = self.candidates(state);
            if options.is_empty() {
                return None;
            }
            // CR 616.1 and 101.4d: restart APNAP if a later player's choice
            // makes an earlier player's effect applicable again.
            let first = options
                .iter()
                .map(|c| Self::chooser(state, c.recipient))
                .min_by_key(|p| Self::apnap(state, *p))
                .expect("nonempty effects");
            options.retain(|c| Self::chooser(state, c.recipient) == first);
            if options.iter().any(|c| c.key != options[0].key) && order_matters(&options) {
                self.step += 1;
                let mut ids: Vec<u32> = options
                    .iter()
                    .flat_map(|c| c.option.parts.iter().copied())
                    .collect();
                ids.sort_unstable();
                ids.dedup();
                let pending = Pending::ChooseDamageEffect {
                    player: first,
                    choice: self.choice_id(),
                    damage: self.views(&ids),
                    options: options.iter().map(|c| c.option.clone()).collect(),
                };
                self.question = Some(PendingDamage::Effect(options));
                return Some(pending);
            }
            let candidate = options.pop().expect("one effect");
            if let Some(pending) = self.select(state, candidate, true) {
                return Some(pending);
            }
        }
    }

    /// The answer has already passed `Pending::answer_fault`, including the
    /// complete allocation and exact decision identity, before mutation.
    pub(crate) fn answer(
        &mut self,
        state: &mut GameState,
        answer: &PlayerAction,
    ) -> Option<Pending> {
        if let Some(index) = self.result_question.take() {
            let PlayerAction::YesNo(apply) = answer else {
                unreachable!("validated counter result answer")
            };
            self.result_plans.as_mut().expect("results planned")[index].answer(*apply);
            return self.advance(state);
        }
        let question = self.question.take().expect("damage decision waiting");
        match (question, answer) {
            (PendingDamage::Effect(options), PlayerAction::ChooseDamageEffect { effect, .. }) => {
                let candidate = options
                    .into_iter()
                    .find(|c| c.option.id == *effect)
                    .expect("offered effect");
                if let Some(pending) = self.select(state, candidate, false) {
                    return Some(pending);
                }
            }
            (
                PendingDamage::Allocation { candidate, .. },
                PlayerAction::AllocatePrevention { allocation, .. },
            ) => {
                self.apply_allocated(state, &candidate, allocation);
            }
            (PendingDamage::OptionalRedirect { candidate }, PlayerAction::YesNo(apply)) => {
                if *apply {
                    self.apply_effect(state, &candidate);
                } else {
                    for part in &mut self.parts {
                        if candidate.option.parts.contains(&part.view.id) {
                            part.applied.push(candidate.key);
                        }
                    }
                }
            }
            _ => unreachable!("validated damage answer"),
        }
        self.advance(state)
    }

    /// Concession can remove recipients or change a permanent's controller.
    /// No unperformed choice is retained across that changed event.
    pub(crate) fn refresh(&mut self, state: &mut GameState) -> Option<Pending> {
        self.question = None;
        self.result_question = None;
        self.advance(state)
    }

    fn chooser(state: &GameState, recipient: DamageTarget) -> PlayerId {
        match recipient {
            DamageTarget::Player(player) => player,
            DamageTarget::Object(id) => {
                state.object(id).map_or(state.turn.active, |o| o.controller)
            }
        }
    }

    fn apnap(state: &GameState, player: PlayerId) -> usize {
        state.apnap_distance(player)
    }

    fn select(
        &mut self,
        state: &mut GameState,
        candidate: Candidate,
        forced: bool,
    ) -> Option<Pending> {
        if matches!(candidate.key, EffectKey::MayRedirect(_)) && forced {
            self.step += 1;
            let player = candidate.option.controller;
            self.question = Some(PendingDamage::OptionalRedirect { candidate });
            return Some(Pending::YesNo {
                player,
                prompt: crate::choice::YesNoPrompt::MayDo,
                source: None,
            });
        }
        let budget = match candidate.option.kind {
            DamageEffectKind::PreventNext { remaining }
            | DamageEffectKind::PreventThisEvent { remaining }
            | DamageEffectKind::RedirectNext { remaining, .. } => Some(remaining),
            DamageEffectKind::RemoveCounter { remaining, .. } => {
                Some(if forced { remaining } else { remaining.min(1) })
            }
            _ => None,
        };
        if let Some(budget) = budget {
            let damage: Vec<_> = self
                .views(&candidate.option.parts)
                .into_iter()
                .filter(|p| {
                    p.preventable
                        || matches!(
                            candidate.option.kind,
                            DamageEffectKind::RemoveCounter { .. }
                                | DamageEffectKind::RedirectNext { .. }
                        )
                })
                .map(|mut p| {
                    if !p.preventable
                        && matches!(
                            candidate.option.kind,
                            DamageEffectKind::RemoveCounter { .. }
                        )
                    {
                        let applied = self
                            .parts
                            .iter()
                            .find(|part| part.view.id == p.id)
                            .and_then(|part| {
                                part.counters_applied
                                    .iter()
                                    .find(|(key, _)| *key == candidate.key)
                            })
                            .map_or(0, |(_, n)| *n);
                        p.amount = p.amount.saturating_sub(applied);
                    }
                    p
                })
                .collect();
            let sum: u64 = damage.iter().map(|p| u64::from(p.amount)).sum();
            let total = u32::try_from(sum.min(u64::from(budget))).expect("bounded by shield");
            if damage.len() > 1 && total > 0 && u64::from(total) < sum {
                self.step += 1;
                let pending = Pending::AllocatePrevention {
                    player: Self::chooser(state, candidate.recipient),
                    choice: self.choice_id(),
                    effect: candidate.option.clone(),
                    damage,
                    total,
                };
                self.question = Some(PendingDamage::Allocation { candidate, total });
                return Some(pending);
            }
            let mut left = total;
            let allocation: Vec<_> = damage
                .iter()
                .map(|part| {
                    let share = left.min(part.amount);
                    left -= share;
                    (part.id, share)
                })
                .collect();
            self.apply_allocated(state, &candidate, &allocation);
        } else {
            self.apply_effect(state, &candidate);
        }
        None
    }

    fn apply_allocated(
        &mut self,
        state: &mut GameState,
        candidate: &Candidate,
        allocation: &[(u32, u32)],
    ) {
        if let DamageEffectKind::RedirectNext { to, .. } = candidate.option.kind {
            self.redirect_allocated(state, candidate, allocation, to);
            return;
        }
        if let DamageEffectKind::RemoveCounter { kind, .. } = candidate.option.kind {
            let DamageTarget::Object(target) = candidate.recipient else {
                unreachable!("counter recipient")
            };
            let version = state.object(target).expect("counter recipient").version;
            let mut remaining = self.counter_remaining(state, target, kind);
            let mut reserved = 0;
            for part in &mut self.parts {
                let Some(&(_, n)) = allocation.iter().find(|(id, _)| *id == part.view.id) else {
                    continue;
                };
                if n == 0 {
                    continue;
                }
                let taken = n.min(remaining);
                remaining -= taken;
                reserved += taken;
                if part.view.preventable {
                    part.view.amount -= taken;
                } else if let Some((_, applied)) = part
                    .counters_applied
                    .iter_mut()
                    .find(|(key, _)| *key == candidate.key)
                {
                    *applied += taken;
                } else {
                    part.counters_applied.push((candidate.key, taken));
                }
            }
            if let Some((_, _, _, n)) = self
                .counter_removals
                .iter_mut()
                .find(|(id, v, k, _)| *id == target && *v == version && *k == kind)
            {
                *n += reserved;
            } else {
                self.counter_removals
                    .push((target, version, kind, reserved));
            }
            return;
        }
        let mut prevented = 0_u32;
        for part in &mut self.parts {
            if !candidate.option.parts.contains(&part.view.id) {
                continue;
            }
            let n = allocation
                .iter()
                .find(|(id, _)| *id == part.view.id)
                .map_or(0, |(_, n)| *n);
            part.view.amount -= n;
            prevented += n;
            part.applied.push(candidate.key);
        }
        match candidate.key {
            EffectKey::Paid => {
                if let Some((left, _, _)) = &mut self.paid {
                    *left -= prevented;
                }
            }
            EffectKey::Shield(id) => {
                if let Some(i) = state.shields.position(id) {
                    let shield = state.shields[i];
                    let (ShieldKind::Next(n) | ShieldKind::NextAmountWithThen { remaining: n, .. }) =
                        shield.kind
                    else {
                        unreachable!("finite shield")
                    };
                    if n == prevented {
                        state.shields.remove(i);
                    } else {
                        match &mut state.shields[i].kind {
                            ShieldKind::Next(left)
                            | ShieldKind::NextAmountWithThen {
                                remaining: left, ..
                            } => *left = n - prevented,
                            _ => {}
                        }
                    }
                    self.ran_with_then(state, candidate, shield, prevented);
                }
            }
            EffectKey::SourcePrevention {
                effect,
                source,
                scope,
            } => self.record_source_prevention(effect, source, scope, prevented),
            EffectKey::Continuous(_)
            | EffectKey::ContinuousForSource(..)
            | EffectKey::ShieldSource(..)
            | EffectKey::MayRedirect(_)
            | EffectKey::FaceUp(_)
            | EffectKey::ShieldCounter(_) => {
                unreachable!("finite prevention")
            }
        }
    }

    fn record_source_prevention(
        &mut self,
        effect: EffectId,
        source: baylee_core::ids::DamageSourceRef,
        scope: Option<DamageTarget>,
        prevented: u32,
    ) {
        if prevented == 0 {
            return;
        }
        if let Some((_, _, _, used)) = self
            .source_prevention_used
            .iter_mut()
            .find(|(e, s, sc, _)| *e == effect && *s == source && *sc == scope)
        {
            *used = used.saturating_add(prevented);
        } else {
            self.source_prevention_used
                .push((effect, source, scope, prevented));
        }
    }

    fn redirect_allocated(
        &mut self,
        state: &mut GameState,
        candidate: &Candidate,
        allocation: &[(u32, u32)],
        to: DamageTarget,
    ) {
        let mut redirected = 0_u32;
        let mut split = Vec::new();
        let first_id = self.parts.len();
        for part in &mut self.parts {
            let n = allocation
                .iter()
                .find(|(id, _)| *id == part.view.id)
                .map_or(0, |(_, n)| *n);
            if n == 0 {
                continue;
            }
            let mut moved = part.clone();
            moved.view.id = u32::try_from(first_id + split.len()).expect("damage part count");
            moved.view.amount = n;
            moved.view.recipient = to;
            moved.recipient_version = match to {
                DamageTarget::Player(_) => None,
                DamageTarget::Object(id) => state.object(id).map(|o| o.version),
            };
            moved.applied.push(candidate.key);
            part.view.amount -= n;
            part.applied.push(candidate.key);
            redirected += n;
            split.push(moved);
        }
        self.parts.extend(split);
        if let EffectKey::Shield(id) = candidate.key
            && let Some(i) = state.shields.position(id)
        {
            match state.shields[i].kind {
                ShieldKind::RedirectNext { remaining, to } => {
                    if remaining == redirected {
                        state.shields.remove(i);
                    } else {
                        state.shields[i].kind = ShieldKind::RedirectNext {
                            remaining: remaining - redirected,
                            to,
                        };
                    }
                }
                ShieldKind::RedirectNextTo {
                    remaining,
                    to,
                    to_version,
                    source,
                } => {
                    if remaining == redirected {
                        state.shields.remove(i);
                    } else {
                        state.shields[i].kind = ShieldKind::RedirectNextTo {
                            remaining: remaining - redirected,
                            to,
                            to_version,
                            source,
                        };
                    }
                }
                _ => unreachable!("finite redirection shield"),
            }
        }
    }

    #[allow(clippy::too_many_lines)]
    fn apply_effect(&mut self, state: &mut GameState, candidate: &Candidate) {
        if self.apply_batch57(state, candidate) {
            return;
        }
        if let DamageEffectKind::TurnFaceUp { object } = candidate.option.kind {
            if state
                .object(object.object)
                .is_some_and(|current| current.version == object.version)
            {
                state.reveal_masked(object.object);
            }
            state.refresh_characteristics();
            for part in &mut self.parts {
                if candidate.option.parts.contains(&part.view.id) {
                    part.applied.push(candidate.key);
                }
                if part.view.source == object.object
                    && part.source_version == Some(object.version)
                    && let Some(source) = state.object(object.object)
                {
                    part.keywords = source.characteristics().keywords;
                    part.controller = source.controller;
                }
            }
            return;
        }

        let next_with_then_shield = match candidate.key {
            EffectKey::Shield(id) | EffectKey::ShieldSource(id, _) => state
                .shields
                .position(id)
                .and_then(|i| match state.shields[i].kind {
                    ShieldKind::NextWithThen {
                        then,
                        origin_source,
                        origin_version,
                        text,
                        chosen_subtype,
                        chosen_color,
                        ..
                    } => Some((
                        id,
                        state.shields[i].controller,
                        origin_source,
                        origin_version,
                        text,
                        chosen_subtype,
                        chosen_color,
                        then,
                    )),
                    _ => None,
                }),
            _ => None,
        };
        let (first_event_source, first_event_source_version) = candidate
            .option
            .parts
            .first()
            .and_then(|pid| self.parts.iter().find(|p| p.view.id == *pid))
            .map_or((None, None), |p| {
                (
                    Some(p.view.source),
                    p.source_version
                        .or_else(|| state.object(p.view.source).map(|o| o.version)),
                )
            });

        let mut prevented = 0_u32;
        let mut attempted = 0_u32;
        let mut used = false;
        let mut keep_left = match candidate.option.kind {
            DamageEffectKind::PreventFromSource { all_but, .. }
                if all_but != u32::from(u8::MAX) =>
            {
                all_but
            }
            _ => 0,
        };
        for part in &mut self.parts {
            if !candidate.option.parts.contains(&part.view.id) {
                continue;
            }
            let preventable = !self.unpreventable
                && !crate::combat::unpreventable(state, part.view.source, part.view.is_combat)
                && !recipient_forbids_prevention_or_redirection(state, part.view.recipient)
                && !self
                    .recipient_lock
                    .is_some_and(|lock| lock.matches(state, part.view.recipient));
            match candidate.option.kind {
                DamageEffectKind::Redirect { to } => {
                    part.view.recipient = to;
                    part.recipient_version = match to {
                        DamageTarget::Player(_) => None,
                        DamageTarget::Object(id) => state.object(id).map(|o| o.version),
                    };
                    part.applied.push(candidate.key);
                    used = true;
                }
                DamageEffectKind::TurnFaceUp { .. }
                | DamageEffectKind::ReplaceAmount { .. }
                | DamageEffectKind::MultiplyDamage { .. }
                | DamageEffectKind::AddDamage { .. }
                | DamageEffectKind::Reflect { .. }
                | DamageEffectKind::RemoveShieldCounter => unreachable!("handled first"),
                DamageEffectKind::RemoveCounter { .. } => unreachable!("allocated counters"),
                DamageEffectKind::PreventFromSource { all_but, .. } => {
                    let n = if !preventable {
                        0
                    } else if all_but == u32::from(u8::MAX) {
                        part.view.amount / 2
                    } else {
                        let keep = part.view.amount.min(keep_left);
                        keep_left -= keep;
                        part.view.amount - keep
                    };
                    part.view.amount -= n;
                    prevented = prevented.saturating_add(n);
                    used |= n > 0 || all_but == u32::from(u8::MAX);
                    part.applied.push(candidate.key);
                }
                DamageEffectKind::PreventCombat
                | DamageEffectKind::PreventAll
                | DamageEffectKind::Protection => {
                    attempted = attempted.saturating_add(part.view.amount);
                    if preventable {
                        prevented = prevented.saturating_add(part.view.amount);
                        part.view.amount = 0;
                    }
                    part.applied.push(candidate.key);
                }
                DamageEffectKind::PreventNext { .. }
                | DamageEffectKind::PreventThisEvent { .. }
                | DamageEffectKind::RedirectNext { .. } => unreachable!("allocated shield"),
            }
        }
        if used {
            match candidate.key {
                EffectKey::Shield(id) => {
                    if let Some(i) = state.shields.position(id)
                        && !matches!(
                            state.shields[i].kind,
                            ShieldKind::RedirectSource { next: false, .. }
                                | ShieldKind::RedirectCombat { .. }
                                | ShieldKind::AllFromWithLifeCondition { .. }
                        )
                    {
                        if matches!(
                            state.shields[i].protects,
                            crate::prevention::Shielded::Everything
                                | crate::prevention::Shielded::PlayerOrControlledPermanents(_)
                        ) && matches!(
                            state.shields[i].kind,
                            ShieldKind::NextFrom { .. } | ShieldKind::NextWithThen { .. }
                        ) {
                            if !self.consumed_shields.contains(&id) {
                                self.consumed_shields.push(id);
                            }
                        } else {
                            state.shields.remove(i);
                        }
                    }
                }
                EffectKey::ShieldSource(id, source_ref) if state.shields.position(id).is_some() => {
                    if !self.locked_matching_shields.contains(&(id, source_ref)) {
                        self.locked_matching_shields.push((id, source_ref));
                    }
                    if !self.consumed_shields.contains(&id) {
                        self.consumed_shields.push(id);
                    }
                }
                _ => {}
            }
        }
        if prevented > 0
            && let Some((
                shield_id,
                controller,
                origin_source,
                origin_version,
                text,
                chosen_subtype,
                chosen_color,
                then,
            )) = next_with_then_shield
        {
            self.record_then_rider(PreventThenRider {
                key: EffectKey::Shield(shield_id),
                controller,
                source: origin_source,
                source_version: origin_version,
                event_object: first_event_source,
                event_source_version: first_event_source_version,
                damaged_player: rider_damaged_player(candidate.recipient, then),
                damaged_object: rider_damaged_object(candidate.recipient, then),
                prevented,
                only_if_prevented: true,
                text,
                chosen_subtype,
                chosen_color,
                then,
            });
        }
        if matches!(candidate.option.kind, DamageEffectKind::PreventAll)
            && let EffectKey::Continuous(fx_id) | EffectKey::ContinuousForSource(fx_id, _) =
                candidate.key
            && let Some(fx) = state.effects.iter().find(|fx| fx.id == fx_id).cloned()
        {
            match fx.modifier {
                baylee_cards_dsl::Modifier::ReplaceOrPreventDamageWithThen {
                    is_replacement: false,
                    then,
                    ..
                } if prevented > 0 => {
                    self.record_then_rider(PreventThenRider {
                        key: candidate.key,
                        controller: fx.controller,
                        source: fx.source.unwrap_or(ObjectId::NO_SOURCE),
                        source_version: fx
                            .source
                            .and_then(|id| state.object(id).map(|o| o.version)),
                        event_object: first_event_source,
                        event_source_version: first_event_source_version,
                        damaged_player: rider_damaged_player(candidate.recipient, then),
                        damaged_object: rider_damaged_object(candidate.recipient, then),
                        prevented,
                        only_if_prevented: true,
                        text: state.effect_text(&fx),
                        chosen_subtype: fx.filter.chosen_subtype().or_else(|| {
                            fx.source
                                .and_then(|id| state.object(id))
                                .and_then(|o| o.chosen_subtype)
                        }),
                        chosen_color: fx
                            .source
                            .and_then(|id| state.object(id))
                            .and_then(|o| o.chosen_color),
                        then,
                    });
                }
                baylee_cards_dsl::Modifier::ReplaceOrPreventDamageScopedWithThen {
                    is_replacement: false,
                    only_if_prevented,
                    then,
                    ..
                } if (!only_if_prevented && attempted > 0) || prevented > 0 => {
                    self.record_then_rider(PreventThenRider {
                        key: candidate.key,
                        controller: fx.controller,
                        source: fx.source.unwrap_or(ObjectId::NO_SOURCE),
                        source_version: fx
                            .source
                            .and_then(|id| state.object(id).map(|o| o.version)),
                        event_object: first_event_source,
                        event_source_version: first_event_source_version,
                        damaged_player: rider_damaged_player(candidate.recipient, then),
                        damaged_object: rider_damaged_object(candidate.recipient, then),
                        prevented,
                        only_if_prevented,
                        text: state.effect_text(&fx),
                        chosen_subtype: fx.filter.chosen_subtype().or_else(|| {
                            fx.source
                                .and_then(|id| state.object(id))
                                .and_then(|o| o.chosen_subtype)
                        }),
                        chosen_color: fx
                            .source
                            .and_then(|id| state.object(id))
                            .and_then(|o| o.chosen_color),
                        then,
                    });
                }
                baylee_cards_dsl::Modifier::PreventDamageRemovingOneCounter { kind, .. }
                    if attempted > 0 =>
                {
                    if let DamageTarget::Object(target_id) = candidate.recipient
                        && self.counter_remaining(state, target_id, kind) > 0
                        && let Some(version) = state.object(target_id).map(|o| o.version)
                    {
                        self.counter_removals.push((target_id, version, kind, 1));
                    }
                }
                baylee_cards_dsl::Modifier::PreventDamageRemovingCounters { kind, then }
                    if attempted > 0 =>
                {
                    if let DamageTarget::Object(target_id) = candidate.recipient {
                        let remaining = self.counter_remaining(state, target_id, kind);
                        let removed = attempted.min(remaining);
                        if removed > 0
                            && let Some(version) = state.object(target_id).map(|o| o.version)
                        {
                            self.counter_removals
                                .push((target_id, version, kind, removed));
                            if let Some(then) = then {
                                self.record_then_rider(PreventThenRider {
                                    key: EffectKey::Continuous(fx_id),
                                    controller: fx.controller,
                                    source: fx.source.unwrap_or(target_id),
                                    source_version: fx
                                        .source
                                        .and_then(|id| state.object(id).map(|o| o.version)),
                                    event_object: first_event_source,
                                    event_source_version: first_event_source_version,
                                    damaged_player: None,
                                    damaged_object: rider_damaged_object(candidate.recipient, then),
                                    prevented: removed,
                                    only_if_prevented: true,
                                    text: state.effect_text(&fx),
                                    chosen_subtype: fx.filter.chosen_subtype().or_else(|| {
                                        fx.source
                                            .and_then(|id| state.object(id))
                                            .and_then(|o| o.chosen_subtype)
                                    }),
                                    chosen_color: fx
                                        .source
                                        .and_then(|id| state.object(id))
                                        .and_then(|o| o.chosen_color),
                                    then,
                                });
                            }
                        }
                    }
                }
                _ => {}
            }
        }
        if let DamageEffectKind::PreventFromSource {
            gain_life: true, ..
        } = candidate.option.kind
            && prevented > 0
        {
            if let Some((_, total)) = self
                .life_gains
                .iter_mut()
                .find(|(p, _)| *p == candidate.option.controller)
            {
                *total = total.saturating_add(prevented);
            } else {
                self.life_gains
                    .push((candidate.option.controller, prevented));
            }
        }
    }

    /// Notes what a finite shield does with the damage it has just prevented
    /// (CR 615.5): once for one damage event, whatever dealt it.
    fn ran_with_then(
        &mut self,
        state: &GameState,
        candidate: &Candidate,
        shield: crate::prevention::Shield,
        prevented: u32,
    ) {
        let ShieldKind::NextAmountWithThen {
            then,
            origin_source,
            origin_version,
            text,
            ..
        } = shield.kind
        else {
            return;
        };
        let first = candidate
            .option
            .parts
            .first()
            .and_then(|id| self.parts.iter().find(|part| part.view.id == *id));
        let event_object = first.map(|part| part.view.source);
        let event_source_version = first.and_then(|part| {
            part.source_version
                .or_else(|| state.object(part.view.source).map(|o| o.version))
        });
        self.record_then_rider(PreventThenRider {
            key: candidate.key,
            controller: shield.controller,
            source: origin_source,
            source_version: origin_version,
            event_object,
            event_source_version,
            damaged_player: rider_damaged_player(candidate.recipient, then),
            damaged_object: rider_damaged_object(candidate.recipient, then),
            prevented,
            only_if_prevented: true,
            text,
            chosen_subtype: None,
            chosen_color: None,
            then,
        });
    }

    fn record_then_rider(&mut self, rider: PreventThenRider) {
        if rider.only_if_prevented && rider.prevented == 0 {
            return;
        }
        if let Some(existing) = self.then_riders.iter_mut().find(|r| {
            r.key == rider.key
                && r.damaged_player == rider.damaged_player
                && r.damaged_object == rider.damaged_object
        }) {
            existing.prevented = existing.prevented.saturating_add(rider.prevented);
            existing.only_if_prevented &= rider.only_if_prevented;
        } else {
            self.then_riders.push(rider);
        }
    }

    fn counter_remaining(&self, state: &GameState, id: ObjectId, kind: CounterKind) -> u32 {
        let Some(obj) = state.object(id) else {
            return 0;
        };
        let reserved = self
            .counter_removals
            .iter()
            .filter(|(target, version, k, _)| {
                *target == id && *version == obj.version && *k == kind
            })
            .map(|(_, _, _, n)| *n)
            .fold(0, u32::saturating_add);
        u32::from(obj.counters.get(kind)).saturating_sub(reserved)
    }

    /// Damage actually dealt, after redirection and prevention.
    #[doc(hidden)]
    pub fn dealt(&self) -> u32 {
        self.parts
            .iter()
            .map(|p| p.view.amount)
            .fold(0, u32::saturating_add)
    }

    pub(crate) fn damaged_players(&self) -> Vec<(ObjectId, PlayerId)> {
        let mut out = Vec::new();
        for part in &self.parts {
            if part.view.amount > 0
                && part.view.is_combat
                && let DamageTarget::Player(player) = part.view.recipient
                && !out.contains(&(part.view.source, player))
            {
                out.push((part.view.source, player));
            }
        }
        out
    }
}

#[cfg(test)]
mod rider_hash_tests {
    use super::*;
    use baylee_cards_dsl::{Amount, DamageRider, Effect};

    #[test]
    fn prevent_then_rider_hash_sensitivity_tag_585() {
        static RIDER_OP: &[Effect; 1] = &[Effect::GainLife {
            amount: Amount::Fixed(1),
        }];
        let mut base = PreventThenRider {
            key: EffectKey::Shield(1),
            controller: PlayerId::new(0),
            source: ObjectId::new(10, 0),
            source_version: Some(1),
            event_object: Some(ObjectId::new(20, 0)),
            event_source_version: None,
            damaged_player: None,
            damaged_object: None,
            prevented: 3,
            only_if_prevented: true,
            text: crate::text_changes::TextChangeMap::default(),
            chosen_subtype: None,
            chosen_color: None,
            then: DamageRider::new(RIDER_OP),
        };
        let h_base = crate::state::structural_fingerprint(&base);

        base.damaged_object = Some(ObjectId::new(30, 0));
        let h_obj = crate::state::structural_fingerprint(&base);
        assert_ne!(h_obj, h_base, "damaged_object must affect hash (tag 585)");

        base.event_source_version = Some(4);
        let h_ver = crate::state::structural_fingerprint(&base);
        assert_ne!(
            h_ver, h_obj,
            "event_source_version must affect hash (tag 585)"
        );

        base.only_if_prevented = false;
        let h_uncond = crate::state::structural_fingerprint(&base);
        assert_ne!(
            h_uncond, h_ver,
            "only_if_prevented=false must affect hash (tag 585)"
        );
    }
}
