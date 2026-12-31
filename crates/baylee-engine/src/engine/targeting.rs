//! Explicit shortcuts over an existing sequence of target decisions.
#[cfg(test)]
mod event_player_tests;
use super::{
    CardLookup, Engine, EngineError, ObjectId, Pending, PerOpponent, PlanKind, PlayerAction,
    PlayerId, SmallVec,
};
use crate::choice::TargetPrompt;
use crate::eval;
use crate::trigger::PendingTrigger;

/// Same source, controller, captured rules and chosen mode. Each occurrence
/// keeps its own event payload; only the explicit targets are shared.
fn same(a: &PendingTrigger, b: &PendingTrigger) -> bool {
    a.source == b.source
        && a.text == b.text
        && a.source_version == b.source_version
        && a.event_object_identity == b.event_object_identity
        && a.event_ability == b.event_ability
        && a.counter_source_version == b.counter_source_version
        && a.timestamp == b.timestamp
        && a.ability_index == b.ability_index
        && a.abilities
            .as_ref()
            .map(|v| (v.printed, v.acquisition, &v.abilities))
            == b.abilities
                .as_ref()
                .map(|v| (v.printed, v.acquisition, &v.abilities))
        && a.controller == b.controller
        && a.event_player == b.event_player
        && a.chosen_mode == b.chosen_mode
        && a.implicit_target == b.implicit_target
        && !a.once_per_turn
        && !b.once_per_turn
        && a.synthetic_effects.is_none()
        && b.synthetic_effects.is_none()
}

/// `spec` with "that player" read off the first instance of "target" of the
/// ability `obj` on the stack: the player it named, or the controller of the
/// permanent it named (last known, if it has left since). Every other spec
/// comes back as it was.
fn bind_to_first_targets_player(
    state: &crate::state::GameState,
    obj: &crate::object::GameObject,
    spec: baylee_cards_dsl::TargetSpec,
) -> baylee_cards_dsl::TargetSpec {
    let named = super::that_player::named(state, obj.target_players.iter(), &obj.targets);
    super::that_player::bind(spec, named)
}

impl<L: CardLookup, D: crate::engine::LoopDetection> Engine<L, D> {
    /// `controller`'s opponents, starting with the next seat in turn order
    /// (CR 101.4's order, the one a table reads round).
    pub(super) fn opponents_in_turn_order(&self, controller: PlayerId) -> Vec<PlayerId> {
        let seats = self.state.players.len();
        (1..seats)
            .map(|step| self.state.turn_order_player(controller, step))
            .filter(|p| self.state.is_opponent(*p, controller))
            .collect()
    }

    /// Asks the next seat's target for a `TargetSpec::ObjectOfEachOpponent` or
    /// `TargetConstraint::OnePerPlayer` prompt. The former skips seats
    /// without legal candidates. The latter checks feasibility up front.
    ///
    /// `None` means a question is now pending; `Some` hands back the completed
    /// `PerOpponent` (with `gathered` targets and `groups`) once all seats have
    /// been processed.
    pub(super) fn ask_next_opponent_with_context(
        &mut self,
        controller: PlayerId,
        context: crate::text_changes::RuleContext,
        x: Option<u32>,
        wall_only: bool,
        mut asking: PerOpponent,
        plan: impl FnOnce(Box<PerOpponent>) -> PlanKind,
    ) -> Option<PerOpponent> {
        while !asking.remaining.is_empty() {
            let seat = asking.remaining.remove(0);
            let options: Vec<ObjectId> = eval::target_options_in_domain(
                &asking.spec,
                &self.state,
                controller,
                context,
                x,
                wall_only,
            )
            .into_iter()
            .filter(|&id| {
                if asking.use_zone_group {
                    eval::same_controller_group(&self.state, id) == Some(seat)
                } else {
                    self.state.object(id).is_some_and(|o| o.controller == seat)
                }
            })
            .collect();
            if options.is_empty() {
                continue;
            }
            asking.current = Some(seat);
            let chooser = asking.chooser;
            let min = asking.min_per_player;
            self.pending_plan = Some(plan(Box::new(asking)));
            self.pending = Pending::ChooseTargets {
                player: chooser,
                options,
                player_options: Vec::new(),
                min,
                max: 1,
                reason: TargetPrompt::Targets,
            };
            self.awaiting_answer = true;
            return None;
        }
        Some(asking)
    }

    /// Continues a `OnePerPlayer` prompt for an activated/loyalty ability
    /// (storing remaining state in `self.activation_target_choice.per_player`).
    #[allow(clippy::too_many_arguments)]
    pub(super) fn ask_next_activation_per_player(
        &mut self,
        controller: PlayerId,
        context: crate::text_changes::RuleContext,
        x: Option<u32>,
        wall_only: bool,
        mut asking: PerOpponent,
        plan: PlanKind,
    ) -> Option<PerOpponent> {
        while !asking.remaining.is_empty() {
            let seat = asking.remaining.remove(0);
            let options: Vec<ObjectId> = eval::target_options_in_domain(
                &asking.spec,
                &self.state,
                controller,
                context,
                x,
                wall_only,
            )
            .into_iter()
            .filter(|&id| eval::same_controller_group(&self.state, id) == Some(seat))
            .collect();
            if options.is_empty() {
                continue;
            }
            asking.current = Some(seat);
            let chooser = asking.chooser;
            let min = asking.min_per_player;
            self.activation_target_choice.per_player = Some(Box::new(asking));
            self.pending_plan = Some(plan);
            self.pending = Pending::ChooseTargets {
                player: chooser,
                options,
                player_options: Vec::new(),
                min,
                max: 1,
                reason: TargetPrompt::Targets,
            };
            self.awaiting_answer = true;
            return None;
        }
        Some(asking)
    }

    /// Continues a `OnePerPlayer` prompt for a stacked trigger's second target
    /// clause.
    pub(super) fn ask_next_trigger_second_per_player(
        &mut self,
        on_stack: ObjectId,
        mut asking: PerOpponent,
    ) -> Option<PerOpponent> {
        let obj = self.state.object(on_stack)?.clone();
        let reference = obj
            .targets
            .first()
            .and_then(|id| self.state.source_identity(*id));
        let (all_options, _) =
            eval::stack_target_options_relative(&self.state, &obj, &asking.spec, reference);
        while !asking.remaining.is_empty() {
            let seat = asking.remaining.remove(0);
            let options: Vec<ObjectId> = all_options
                .iter()
                .copied()
                .filter(|&id| eval::same_controller_group(&self.state, id) == Some(seat))
                .collect();
            if options.is_empty() {
                continue;
            }
            asking.current = Some(seat);
            let chooser = asking.chooser;
            let min = asking.min_per_player;
            self.pending_plan = Some(PlanKind::TriggerSecondTarget {
                on_stack,
                per_opponent: Some(Box::new(asking)),
            });
            self.pending = Pending::ChooseTargets {
                player: chooser,
                options,
                player_options: Vec::new(),
                min,
                max: 1,
                reason: TargetPrompt::Targets,
            };
            self.awaiting_answer = true;
            return None;
        }
        Some(asking)
    }

    /// Asks the second instance of "target" of the triggered ability that was
    /// just put on the stack, if it prints one.
    ///
    /// CR 603.3d makes putting a trigger on the stack the casting process
    /// from 601.2c on, and 601.2c announces the targets instance by instance,
    /// so the second is asked after the first is chosen — which is what lets
    /// "target creature **that player or that planeswalker's controller**
    /// controls" (Ravager of the Fells) name a player at all. The spec is
    /// bound to that player here and written onto the stack object, so the
    /// resolution-time re-check (CR 608.2b) asks the question the offer did.
    ///
    /// Returns whether a question is now pending.
    #[allow(clippy::too_many_lines)]
    pub(crate) fn ask_trigger_second_target(&mut self) -> bool {
        let Some(top) = self
            .state
            .zones
            .list(crate::zone::ZoneLocation::Stack)
            .last()
            .copied()
        else {
            return false;
        };
        let Some(obj) = self.state.object(top) else {
            return false;
        };
        if obj.kind != crate::object::ObjectKind::AbilityOnStack
            || obj.second_target_req().is_some()
        {
            return false;
        }
        let Some(mut req) = self.stack_second_target_req(top) else {
            return self.ask_trigger_third_target();
        };
        req = self.settle_stacked_count(top, req);
        req.spec = bind_to_first_targets_player(&self.state, obj, req.spec);
        let event_player = obj.riders.iter().find_map(|rider| match rider {
            crate::object::Rider::EventPlayer(player) => Some(*player),
            _ => None,
        });
        if let (baylee_cards_dsl::TargetSpec::ObjectOfEventPlayer(filter), Some(player)) =
            (req.spec, event_player)
        {
            req.spec = baylee_cards_dsl::TargetSpec::ObjectControlledBy(filter, player);
        }
        let controller = obj.controller;
        let chooser = match req.chooser {
            baylee_cards_dsl::TargetChooser::Controller
            | baylee_cards_dsl::TargetChooser::AtRandom
            | baylee_cards_dsl::TargetChooser::ConstrainedController(_) => controller,
            baylee_cards_dsl::TargetChooser::EventPlayer => {
                event_player.expect("event-player target chooser requires a captured event player")
            }
            baylee_cards_dsl::TargetChooser::Opponent => {
                panic!("opponent chooser requires an activation announcement")
            }
        };
        let reference = obj
            .targets
            .first()
            .and_then(|id| self.state.source_identity(*id));
        let (mut options, mut player_options) =
            eval::stack_target_options_relative(&self.state, obj, &req.spec, reference);
        self.state
            .restrict_choices(chooser, &mut options, &mut player_options);
        let prior_objs: Vec<ObjectId> = obj.targets.iter().copied().collect();
        let prior_players = eval::first_target_players(obj);
        let later_pools: Vec<eval::DistinctGroupPool> = self
            .stack_third_target_req(top)
            .into_iter()
            .map(|r3| {
                let r3 = self.settle_stacked_count(top, r3);
                let mut spec3 = bind_to_first_targets_player(&self.state, obj, r3.spec);
                if let (baylee_cards_dsl::TargetSpec::ObjectOfEventPlayer(filter), Some(player)) =
                    (spec3, event_player)
                {
                    spec3 = baylee_cards_dsl::TargetSpec::ObjectControlledBy(filter, player);
                }
                let (objs3, pls3) =
                    eval::stack_target_options_relative(&self.state, obj, &spec3, reference);
                eval::DistinctGroupPool {
                    needed: usize::from(r3.min),
                    distinct_from_prior: r3.constraint()
                        == Some(baylee_cards_dsl::TargetConstraint::DistinctFromPriorTargetGroups),
                    objects: objs3,
                    players: pls3,
                }
            })
            .collect();
        eval::retain_distinct_group_options(
            req,
            &mut options,
            &mut player_options,
            &prior_objs,
            prior_players,
            &later_pools,
        );
        let (min, max) = req.bounds(0);
        if req.constraint() == Some(baylee_cards_dsl::TargetConstraint::OnePerPlayer) {
            if !eval::one_per_player_satisfied(
                &self.state,
                &req.spec,
                controller,
                &options,
                req.min,
            ) {
                self.cleanup_check_acted();
                self.state
                    .zones
                    .remove(top, crate::zone::ZoneLocation::Stack);
                let _ = self.state.arena.remove(top);
                return false;
            }
            if let Some(obj) = self.state.object_mut(top) {
                obj.set_second(SmallVec::new(), Some(req));
            }
            if req.max == 0 {
                return self.ask_trigger_third_target();
            }
            let seats = eval::one_per_player_seats(&self.state, &req.spec, controller);
            let asking = PerOpponent::one_per_player(req.spec, seats, req.min, chooser);
            if let Some(done) = self.ask_next_trigger_second_per_player(top, asking) {
                if let Some(obj) = self.state.object_mut(top) {
                    obj.set_second(done.gathered.into_iter().collect(), Some(req));
                }
                self.state.capture_source_references();
                if !done.groups.is_empty() {
                    self.state.bind_one_per_player_groups(top, 1, &done.groups);
                }
                return self.ask_trigger_third_target();
            }
            return true;
        }
        eval::related::retain(&self.state, req, min, &mut options);
        if req.constraint() == Some(baylee_cards_dsl::TargetConstraint::SameController) {
            if let Some(chosen) = self.activation_graveyard.take() {
                options.retain(|id| eval::same_controller_group(&self.state, *id) == Some(chosen));
            } else {
                let groups = eval::eligible_same_controller_groups(&self.state, &options, min);
                match groups.as_slice() {
                    [] => options.clear(),
                    [only] => {
                        options.retain(|id| {
                            eval::same_controller_group(&self.state, *id) == Some(*only)
                        });
                    }
                    _ => {
                        self.pending_plan =
                            Some(PlanKind::ChooseTriggerSecondGroup { on_stack: top });
                        self.pending = Pending::ChoosePlayer {
                            player: chooser,
                            options: groups,
                        };
                        self.awaiting_answer = true;
                        return true;
                    }
                }
            }
        }
        if let Some(obj) = self.state.object_mut(top) {
            obj.set_second(SmallVec::new(), Some(req));
        }
        let mut max =
            max.min(u32::try_from(options.len() + player_options.len()).unwrap_or(u32::MAX));
        // What is divided among them gives each at least 1 (CR 601.2d).
        if let Some(division) = self.stack_divided_spec(top)
            && division.second
        {
            max = max.min(division.total);
        }
        let total = self.limit_total_on_stack(top, req, max, &mut options);
        if max < u32::from(req.min) || options.len() + player_options.len() < usize::from(req.min) {
            // No legal choice for a required target: "the ability is simply
            // removed from the stack" (CR 603.3d).
            self.cleanup_check_acted();
            self.state
                .zones
                .remove(top, crate::zone::ZoneLocation::Stack);
            let _ = self.state.arena.remove(top);
            return false;
        }
        if max == 0 {
            // "Up to one" with nothing to point at: nothing to decide.
            return self.ask_trigger_third_target();
        }
        self.pending_plan = Some(PlanKind::TriggerSecondTarget {
            on_stack: top,
            per_opponent: None,
        });
        self.pending = Pending::ChooseTargets {
            player: chooser,
            options,
            player_options,
            min,
            max,
            reason: TargetPrompt::Targets,
        };
        self.awaiting_answer = true;
        self.relate_targets(req);
        self.begin_total(total);
        true
    }

    pub(super) fn ask_next_trigger_third_per_player(
        &mut self,
        on_stack: ObjectId,
        mut asking: PerOpponent,
    ) -> Option<PerOpponent> {
        let obj = self.state.object(on_stack)?.clone();
        let reference = obj
            .second_targets()
            .first()
            .or_else(|| obj.targets.first())
            .and_then(|id| self.state.source_identity(*id));
        let (all_options, _) =
            eval::stack_target_options_relative(&self.state, &obj, &asking.spec, reference);
        while !asking.remaining.is_empty() {
            let seat = asking.remaining.remove(0);
            let options: Vec<ObjectId> = all_options
                .iter()
                .copied()
                .filter(|&id| eval::same_controller_group(&self.state, id) == Some(seat))
                .collect();
            if options.is_empty() {
                continue;
            }
            asking.current = Some(seat);
            let chooser = asking.chooser;
            let min = asking.min_per_player;
            self.pending_plan = Some(PlanKind::TriggerThirdTarget {
                on_stack,
                per_opponent: Some(Box::new(asking)),
            });
            self.pending = Pending::ChooseTargets {
                player: chooser,
                options,
                player_options: Vec::new(),
                min,
                max: 1,
                reason: TargetPrompt::Targets,
            };
            self.awaiting_answer = true;
            return None;
        }
        Some(asking)
    }

    /// Asks the third instance of "target" of the triggered ability on top of
    /// the stack, if it prints one (CR 603.3d, CR 115.3).
    #[allow(clippy::too_many_lines)]
    pub(crate) fn ask_trigger_third_target(&mut self) -> bool {
        let Some(top) = self
            .state
            .zones
            .list(crate::zone::ZoneLocation::Stack)
            .last()
            .copied()
        else {
            return false;
        };
        let Some(obj) = self.state.object(top) else {
            return false;
        };
        if obj.kind != crate::object::ObjectKind::AbilityOnStack || obj.third_target_req().is_some()
        {
            return false;
        }
        let Some(mut req) = self.stack_third_target_req(top) else {
            return false;
        };
        req = self.settle_stacked_count(top, req);
        req.spec = bind_to_first_targets_player(&self.state, obj, req.spec);
        let event_player = obj.riders.iter().find_map(|rider| match rider {
            crate::object::Rider::EventPlayer(player) => Some(*player),
            _ => None,
        });
        if let (baylee_cards_dsl::TargetSpec::ObjectOfEventPlayer(filter), Some(player)) =
            (req.spec, event_player)
        {
            req.spec = baylee_cards_dsl::TargetSpec::ObjectControlledBy(filter, player);
        }
        let controller = obj.controller;
        let chooser = match req.chooser {
            baylee_cards_dsl::TargetChooser::Controller
            | baylee_cards_dsl::TargetChooser::AtRandom
            | baylee_cards_dsl::TargetChooser::ConstrainedController(_) => controller,
            baylee_cards_dsl::TargetChooser::EventPlayer => {
                event_player.expect("event-player target chooser requires a captured event player")
            }
            baylee_cards_dsl::TargetChooser::Opponent => {
                panic!("opponent chooser requires an activation announcement")
            }
        };
        let reference = obj
            .second_targets()
            .first()
            .or_else(|| obj.targets.first())
            .and_then(|id| self.state.source_identity(*id));
        let (mut options, mut player_options) =
            eval::stack_target_options_relative(&self.state, obj, &req.spec, reference);
        self.state
            .restrict_choices(chooser, &mut options, &mut player_options);
        let mut prior_objs: Vec<ObjectId> = obj.targets.iter().copied().collect();
        for &id in obj.second_targets() {
            if !prior_objs.contains(&id) {
                prior_objs.push(id);
            }
        }
        let mut prior_players = eval::first_target_players(obj);
        for p in obj.second_target_players().iter() {
            prior_players.insert(p);
        }
        eval::retain_distinct_group_options(
            req,
            &mut options,
            &mut player_options,
            &prior_objs,
            prior_players,
            &[],
        );
        let (min, max) = req.bounds(0);
        if req.constraint() == Some(baylee_cards_dsl::TargetConstraint::OnePerPlayer) {
            if !eval::one_per_player_satisfied(
                &self.state,
                &req.spec,
                controller,
                &options,
                req.min,
            ) {
                self.cleanup_check_acted();
                self.state
                    .zones
                    .remove(top, crate::zone::ZoneLocation::Stack);
                let _ = self.state.arena.remove(top);
                return false;
            }
            if let Some(obj) = self.state.object_mut(top) {
                obj.set_third(SmallVec::new(), Some(req));
            }
            if req.max == 0 {
                return false;
            }
            let seats = eval::one_per_player_seats(&self.state, &req.spec, controller);
            let asking = PerOpponent::one_per_player(req.spec, seats, req.min, chooser);
            if let Some(done) = self.ask_next_trigger_third_per_player(top, asking) {
                if let Some(obj) = self.state.object_mut(top) {
                    obj.set_third(done.gathered.into_iter().collect(), Some(req));
                }
                self.state.capture_source_references();
                if !done.groups.is_empty() {
                    self.state.bind_one_per_player_groups(top, 2, &done.groups);
                }
                return false;
            }
            return true;
        }
        eval::related::retain(&self.state, req, min, &mut options);
        if req.constraint() == Some(baylee_cards_dsl::TargetConstraint::SameController) {
            if let Some(chosen) = self.activation_graveyard.take() {
                options.retain(|id| eval::same_controller_group(&self.state, *id) == Some(chosen));
            } else {
                let groups = eval::eligible_same_controller_groups(&self.state, &options, min);
                match groups.as_slice() {
                    [] => options.clear(),
                    [only] => {
                        options.retain(|id| {
                            eval::same_controller_group(&self.state, *id) == Some(*only)
                        });
                    }
                    _ => {
                        self.pending_plan =
                            Some(PlanKind::ChooseTriggerThirdGroup { on_stack: top });
                        self.pending = Pending::ChoosePlayer {
                            player: chooser,
                            options: groups,
                        };
                        self.awaiting_answer = true;
                        return true;
                    }
                }
            }
        }
        if let Some(obj) = self.state.object_mut(top) {
            obj.set_third(SmallVec::new(), Some(req));
        }
        let total = self.limit_total_on_stack(top, req, max, &mut options);
        if options.len() + player_options.len() < usize::from(req.min) {
            self.cleanup_check_acted();
            self.state
                .zones
                .remove(top, crate::zone::ZoneLocation::Stack);
            let _ = self.state.arena.remove(top);
            return false;
        }
        if (options.is_empty() && player_options.is_empty()) || req.max == 0 {
            return false;
        }
        let max = max.min(u32::try_from(options.len() + player_options.len()).unwrap_or(u32::MAX));
        self.pending_plan = Some(PlanKind::TriggerThirdTarget {
            on_stack: top,
            per_opponent: None,
        });
        self.pending = Pending::ChooseTargets {
            player: chooser,
            options,
            player_options,
            min,
            max,
            reason: TargetPrompt::Targets,
        };
        self.awaiting_answer = true;
        self.relate_targets(req);
        self.begin_total(total);
        true
    }

    /// Number of consecutive occurrences of the exact current trigger.
    /// Non-trigger questions (including payments and modal choices) never
    /// qualify. Only the already collected queue is examined.
    #[must_use]
    pub fn target_batch_count(&self) -> u32 {
        // A question per opponent, or per target of a group in a relation or
        // with a limited total, is one trigger's several answers, never
        // several triggers' one.
        if self.related.is_some()
            || self.target_total.is_some()
            || !matches!(self.pending, Pending::ChooseTargets { .. })
            || !matches!(
                self.pending_plan,
                Some(PlanKind::Trigger {
                    per_opponent: None,
                    ..
                })
            )
        {
            return 0;
        }
        let Some(first) = self.trigger_queue.front() else {
            return 0;
        };
        // A trigger that asks a second instance of "target" asks it between
        // one occurrence and the next, so the series is not one answer
        // repeated.
        if crate::object::ability_second_target_req(
            self.trigger_abilities(first),
            first.ability_index,
            first.chosen_mode,
        )
        .is_some()
            || crate::object::ability_third_target_req(
                self.trigger_abilities(first),
                first.ability_index,
                first.chosen_mode,
            )
            .is_some()
        {
            return 0;
        }
        u32::try_from(
            self.trigger_queue
                .iter()
                .take_while(|t| same(first, t))
                .count(),
        )
        .unwrap_or(u32::MAX)
    }

    pub(super) fn apply_target_batch(
        &mut self,
        player: PlayerId,
        objects: &[ObjectId],
        players: &[PlayerId],
        count: u32,
    ) -> Result<(), EngineError> {
        if self.decision_actor() != Some(player) {
            return Err(EngineError::MismatchedAction);
        }
        let subject = self.pending.asked();
        let available = self.target_batch_count();
        if count < 2 || count > available {
            return Err(EngineError::IllegalAction("target series changed"));
        }
        let first = self
            .trigger_queue
            .front()
            .cloned()
            .expect("nonempty target series");
        for at in 0..count {
            if at > 0
                && (!matches!(
                    self.pending_plan,
                    Some(PlanKind::Trigger {
                        per_opponent: None,
                        ..
                    })
                ) || !self.trigger_queue.front().is_some_and(|t| same(&first, t)))
            {
                break;
            }
            let valid = matches!(&self.pending, Pending::ChooseTargets { player: chooser, options, player_options, min, max, .. }
                if Some(*chooser) == subject
                    && (u64::from(*min)..=u64::from(*max)).contains(&u64::try_from(objects.len() + players.len()).unwrap_or(u64::MAX))
                    && objects.iter().all(|o| options.contains(o))
                    && players.iter().all(|p| player_options.contains(p))
                    && objects.iter().enumerate().all(|(i,o)| !objects[..i].contains(o))
                    && players.iter().enumerate().all(|(i,p)| !players[..i].contains(p)));
            if !valid {
                if at == 0 {
                    return Err(EngineError::IllegalAction("invalid target selection"));
                }
                break;
            }
            let answered = self.apply(
                player,
                PlayerAction::ChooseTargets {
                    objects: objects.to_vec(),
                    players: players.to_vec(),
                },
            );
            // Only the first answer may refuse the batch: past it, earlier
            // answers are taken, and a refusal would tell the record the
            // batch changed nothing when it did (the batch ends here instead,
            // as it does on an answer that stops fitting).
            if answered.is_err() {
                if at == 0 {
                    return answered;
                }
                break;
            }
        }
        Ok(())
    }
}

/// Announcement state retained while a different seat chooses targets.
#[derive(Clone, Debug, Default)]
pub(super) struct ActivationTargetChoice {
    pub controller: Option<PlayerId>,
    pub opponent: Option<PlayerId>,
    pub second_players: baylee_core::ids::SeatSet,
    pub third_targets: Option<SmallVec<[ObjectId; 2]>>,
    pub third_players: baylee_core::ids::SeatSet,
    pub per_player: Option<Box<PerOpponent>>,
    pub first_groups: SmallVec<[PlayerId; 4]>,
    pub second_groups: SmallVec<[PlayerId; 4]>,
    pub third_groups: SmallVec<[PlayerId; 4]>,
}

impl std::hash::Hash for ActivationTargetChoice {
    fn hash<H: std::hash::Hasher>(&self, state: &mut H) {
        self.controller.hash(state);
        self.opponent.hash(state);
        self.second_players.hash(state);
        if self.per_player.is_some()
            || !self.first_groups.is_empty()
            || !self.second_groups.is_empty()
        {
            self.per_player.hash(state);
            self.first_groups.hash(state);
            self.second_groups.hash(state);
        }
        if self.third_targets.is_some()
            || !self.third_players.is_empty()
            || !self.third_groups.is_empty()
        {
            342_u16.hash(state);
            self.third_targets.hash(state);
            self.third_players.hash(state);
            self.third_groups.hash(state);
        }
    }
}

impl<L: CardLookup, D: crate::engine::LoopDetection> Engine<L, D> {
    /// Pick the target chooser while retaining the activator's rules context.
    pub(super) fn activation_target_chooser(
        &mut self,
        req: baylee_cards_dsl::TargetReq,
        controller: PlayerId,
        plan: PlanKind,
    ) -> Result<Option<PlayerId>, EngineError> {
        match req.chooser {
            baylee_cards_dsl::TargetChooser::Controller
            | baylee_cards_dsl::TargetChooser::AtRandom
            | baylee_cards_dsl::TargetChooser::ConstrainedController(_) => {
                return Ok(Some(controller));
            }
            baylee_cards_dsl::TargetChooser::EventPlayer => {
                return Err(EngineError::IllegalAction(
                    "an activation has no triggering event player",
                ));
            }
            baylee_cards_dsl::TargetChooser::Opponent => {}
        }
        if let Some(opponent) = self.activation_target_choice.opponent {
            return Ok(Some(opponent));
        }
        let opponents = self.opponents_in_turn_order(controller);
        self.ask_target_opponent(controller, plan, opponents)
    }

    /// "Target creature of an opponent's choice they control" (Preacher,
    /// Arena). Choose a player with a legal creature, then let that player
    /// choose only among their own. Keep the controller binding for a change
    /// of targets and for the legality check on resolution (CR 608.2b).
    pub(super) fn activation_object_chooser(
        &mut self,
        req: baylee_cards_dsl::TargetReq,
        controller: PlayerId,
        plan: PlanKind,
        options: &mut Vec<ObjectId>,
    ) -> Result<Option<PlayerId>, EngineError> {
        use baylee_cards_dsl::{Filter, TargetReq, TargetSpec};

        // COMPAT(rules_revision 9): the opponent used to choose among all
        // opponents' creatures. An unrestricted choice (Nova Pentacle) still
        // uses the activator's entire target pool.
        if self.state.rules_revision < 9
            || req
                != TargetReq::one(TargetSpec::Object(&Filter::OPPONENT_CREATURE))
                    .chosen_by_opponent()
        {
            return self.activation_target_chooser(req, controller, plan);
        }
        let chooser = if let Some(player) = self.activation_target_choice.opponent {
            player
        } else {
            let mut opponents = self.opponents_in_turn_order(controller);
            opponents.retain(|seat| {
                options
                    .iter()
                    .any(|&id| eval::same_controller_group(&self.state, id) == Some(*seat))
            });
            let Some(player) = self.ask_target_opponent(controller, plan.clone(), opponents)?
            else {
                return Ok(None);
            };
            player
        };
        options.retain(|&id| eval::same_controller_group(&self.state, id) == Some(chooser));
        let choice = &mut self.activation_target_choice;
        let groups = match plan {
            PlanKind::ActivateAbility { .. } => &mut choice.first_groups,
            PlanKind::ActivateAbilitySecondTargets { .. } => &mut choice.second_groups,
            PlanKind::ActivateAbilityThirdTargets { .. } => &mut choice.third_groups,
            _ => unreachable!("only activated abilities ask for these targets"),
        };
        groups.clear();
        groups.push(chooser);
        Ok(Some(chooser))
    }

    fn ask_target_opponent(
        &mut self,
        controller: PlayerId,
        plan: PlanKind,
        mut opponents: Vec<PlayerId>,
    ) -> Result<Option<PlayerId>, EngineError> {
        self.state.restrict_choosers(controller, &mut opponents);
        match opponents.as_slice() {
            [] => Err(EngineError::IllegalAction("no opponent can choose targets")),
            [only] => {
                self.activation_target_choice.opponent = Some(*only);
                Ok(Some(*only))
            }
            _ => {
                self.pending_plan = Some(plan);
                self.pending = Pending::ChoosePlayer {
                    player: controller,
                    options: opponents,
                };
                self.awaiting_answer = true;
                Ok(None)
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::engine::testkit::*;
    use baylee_core::ids::CardIndex;

    fn card(name: &str) -> CardIndex {
        baylee_cards::generated::ALL
            .iter()
            .find(|(_, c)| c.name() == name)
            .unwrap()
            .1
            .index
    }

    fn frozen_granted_targets(per_opponent: bool) -> (Engine<RegistryLookup>, [ObjectId; 2]) {
        use crate::effects::{ContinuousEffect, EffectFilter, EffectOrigin};
        use crate::event::GameEvent;
        use crate::text_changes::TextReplacement;
        use baylee_cards_dsl::{
            Duration, Effect, Filter, Layer, Modifier, PlayerRel, StepKind, TargetSpec,
            TextWordKind, Trigger,
        };
        use baylee_core::color::{Color, ColorSet};
        use baylee_core::ids::EffectId;

        static GREEN: Filter = Filter::HasColor(ColorSet::of(Color::Green));
        let player = PlayerId::new(0);
        let mut engine = Duel::table(927, card("Forest"), 3)
            .battlefield(0, &[card("Forest"), card("Llanowar Elves")])
            .battlefield(1, &[card("Hill Giant"), card("Air Elemental")])
            .battlefield(2, &[card("Hill Giant"), card("Air Elemental")])
            .start();
        keep_mulligans(&mut engine);
        reach_main_phase(&mut engine, player);
        let grantor = on_battlefield(&engine, player, card("Forest")).unwrap();
        let recipient = on_battlefield(&engine, player, card("Llanowar Elves")).unwrap();
        let red = [1, 2]
            .map(|seat| on_battlefield(&engine, PlayerId::new(seat), card("Hill Giant")).unwrap());
        for (source, color) in [(grantor, Color::Red), (recipient, Color::Blue)] {
            let reference = engine.state.source_identity(source).unwrap();
            assert!(engine.state.text_changes.replace(
                reference,
                TextReplacement {
                    kind: TextWordKind::Color,
                    from: Color::Green as u8,
                    to: color as u8,
                }
            ));
        }
        engine.state.effects.register(ContinuousEffect {
            id: EffectId::new(0),
            source: Some(grantor),
            controller: player,
            origin: EffectOrigin::Static,
            layer: Layer::Ability,
            timestamp: 1,
            duration: Duration::WhileSourceOnBattlefield,
            filter: EffectFilter::object(&engine.state, recipient),
            modifier: Modifier::GrantTriggered {
                trigger: Trigger::StepBegin {
                    step: StepKind::Upkeep,
                    whose: PlayerRel::You,
                },
                effects: &[Effect::TapTarget],
                target: Some(if per_opponent {
                    TargetSpec::ObjectOfEachOpponent(&GREEN)
                } else {
                    TargetSpec::Object(&GREEN)
                }),
            },
        });
        let from = engine.state.journal.last_seq();
        engine.state.journal.record(GameEvent::StepChanged {
            active: engine.state.turn.active,
            phase: crate::turn::Phase::Beginning,
            step: crate::turn::Step::Upkeep,
        });
        let captured = crate::trigger::collect(&engine.state, &engine.lookup, from);
        assert_eq!(captured.len(), 1);
        engine.trigger_queue.extend(captured);
        engine.trigger_scan_seq = engine.state.journal.last_seq();
        // Neither the recipient's blue wording nor the grantor's later
        // change may replace the red target criterion already captured.
        let reference = engine.state.source_identity(grantor).unwrap();
        assert!(engine.state.text_changes.replace(
            reference,
            TextReplacement {
                kind: TextWordKind::Color,
                from: Color::Red as u8,
                to: Color::Blue as u8,
            }
        ));
        engine.collect_triggers();
        (engine, red)
    }

    #[test]
    fn granted_trigger_target_offers_use_frozen_grantor_words() {
        let (engine, red) = frozen_granted_targets(false);
        let Pending::ChooseTargets { options, .. } = engine.pending() else {
            panic!("the granted trigger asks for its target");
        };
        assert_eq!(options.as_slice(), &red);
    }

    #[test]
    fn each_opponents_granted_targets_keep_the_same_frozen_words() {
        let (mut engine, red) = frozen_granted_targets(true);
        for target in red {
            let Pending::ChooseTargets { options, .. } = engine.pending() else {
                panic!("one frozen target question per opponent");
            };
            assert_eq!(options, &[target]);
            engine
                .apply(
                    PlayerId::new(0),
                    PlayerAction::ChooseObjects {
                        objects: vec![target],
                    },
                )
                .unwrap();
        }
        let stack = engine.state.zones.list(crate::zone::ZoneLocation::Stack);
        let ability = engine.state.object(*stack.last().unwrap()).unwrap();
        assert_eq!(ability.targets.as_slice(), &red);
    }
    // A real targeted ETB, then repeat its collected occurrence as trigger
    // multipliers do. Compare the shortcut with the ordinary answer door.
    fn series(seats: usize, count: usize) -> Engine<RegistryLookup> {
        let mut e = Duel::table(913, card("Swamp"), seats)
            .battlefield(0, &[card("Swamp"); 3])
            .hand(0, &[card("Boggart Trawler")])
            .start();
        keep_mulligans(&mut e);
        reach_main_phase(&mut e, PlayerId::new(0));
        cast_from_hand(&mut e, PlayerId::new(0), card("Boggart Trawler"));
        pass_until(&mut e, |e| {
            matches!(e.pending(), Pending::ChooseTargets { .. })
        });
        assert_eq!(e.trigger_queue.len(), 1);
        let first = e.trigger_queue.front().unwrap().clone();
        e.trigger_queue
            .extend(std::iter::repeat_n(first, count - 1));
        e
    }
    #[test]
    fn fifty_answers_equal_fifty_manual_answers_in_duels_and_multiplayer() {
        for seats in [2, 3, 6] {
            let mut batch = series(seats, 50);
            let mut manual = series(seats, 50);
            let target = PlayerId::new(u8::try_from(seats - 1).unwrap());
            assert_eq!(batch.target_batch_count(), 50);
            batch
                .apply(
                    PlayerId::new(0),
                    PlayerAction::ChooseTargetBatch {
                        objects: vec![],
                        players: vec![target],
                        count: 50,
                    },
                )
                .unwrap();
            for _ in 0..50 {
                manual
                    .apply(
                        PlayerId::new(0),
                        PlayerAction::ChooseTargets {
                            objects: vec![],
                            players: vec![target],
                        },
                    )
                    .unwrap();
            }
            assert_eq!(batch.snapshot_hash(), manual.snapshot_hash());
            assert_eq!(
                batch
                    .state()
                    .zones
                    .list(crate::zone::ZoneLocation::Stack)
                    .len(),
                50
            );
            assert_eq!(batch.target_batch_count(), 0);
        }
    }
    #[test]
    fn batch_rejects_stale_count_wrong_seat_and_duplicate_targets_without_mutation() {
        let mut e = series(3, 4);
        let before = e.snapshot_hash();
        for (seat, players, count) in [
            (0, vec![PlayerId::new(1)], 5),
            (1, vec![PlayerId::new(1)], 4),
            (0, vec![PlayerId::new(1); 2], 4),
            (0, vec![PlayerId::new(7)], 4),
        ] {
            assert!(
                e.apply(
                    PlayerId::new(seat),
                    PlayerAction::ChooseTargetBatch {
                        objects: vec![],
                        players,
                        count
                    }
                )
                .is_err()
            );
            assert_eq!(e.snapshot_hash(), before);
            assert_eq!(e.target_batch_count(), 4);
        }
    }
    #[test]
    fn explicit_count_and_different_abilities_bound_the_shortcut() {
        let mut e = series(3, 5);
        e.trigger_queue[3].ability_index += 1;
        assert_eq!(e.target_batch_count(), 3);
        e.apply(
            PlayerId::new(0),
            PlayerAction::ChooseTargetBatch {
                objects: vec![],
                players: vec![PlayerId::new(2)],
                count: 2,
            },
        )
        .unwrap();
        assert_eq!(e.trigger_queue.len(), 3);
        assert_eq!(e.target_batch_count(), 1);
        assert!(matches!(e.pending(), Pending::ChooseTargets { .. }));
    }
}
