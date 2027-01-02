//! Counters and power/toughness effects: counter placement (with
//! Doubling-Season replacement), counter drains, pump/set P/T effects.

#[allow(clippy::wildcard_imports)] // family modules share the resolve vocabulary
use super::*;

/// Whether two instructions that follow each other are one sentence that
/// puts counters of two kinds ("put a +1/+1 counter and a flying counter on
/// it"): what they put is one placement.
pub(super) fn same_placement(before: &Effect, now: &Effect) -> bool {
    match (before, now) {
        (Effect::AddCounter { .. }, Effect::AddCounter { .. }) => true,
        (
            Effect::AddCounterFilter { filter: first, .. },
            Effect::AddCounterFilter { filter: second, .. },
        ) => first == second,
        _ => false,
    }
}

/// Who takes counters. "That creature" names one incarnation (CR 400.7),
/// even inside a compound filter such as "if it's a Spider".
struct Recipients {
    context: crate::text_changes::RuleContext,
    /// The permanent under the event object's id that is not that object
    /// any more. Everything else still compares with the event's object as
    /// it last existed (its power, its name, who controlled it).
    successor: Option<ObjectId>,
}

impl Recipients {
    fn of(state: &GameState, res: &Resolution, filter: &baylee_cards_dsl::Filter) -> Option<Self> {
        // COMPAT(rules_revision 1): "this" used to follow the arena id.
        if state.rules_revision >= 1 && matches!(filter, baylee_cards_dsl::Filter::This) {
            subjects::source_to_affect(state, res)?;
        }
        // COMPAT(rules_revision 9): the event's id used to suffice too.
        // An object target takes precedence. An effect that moved its own
        // subject can still find the successor it made (CR 400.7j).
        let successor = res
            .event_object
            .filter(|_| state.rules_revision >= 9 && res.targets.is_empty())
            .filter(|_| {
                subjects::event(state, res)
                    .is_none_or(|event| !subjects::on_battlefield(state, event))
            });
        Some(Self {
            context: res.rule_context(),
            successor,
        })
    }

    /// The context one permanent is matched in.
    fn context(&self, candidate: ObjectId) -> crate::text_changes::RuleContext {
        let mut context = self.context;
        if self.successor == Some(candidate) {
            context.reference = None;
        }
        context
    }
}

/// An amount as a **signed** P/T modifier.
///
/// The one place a pump's direction is decided, because it was three: the
/// `SetPTFilter`, `PumpFilter` and `PumpTarget` arms below each carried a
/// closure of its own, and each spelled the sign as
/// `matches!(a, Amount::NegX | Amount::NegXFixed(_))` — a positive list over
/// an enum, three times over. `Amount::is_negative` is the one answer to that
/// question and this is the one caller of it here, so a negative amount added
/// to the DSL cannot be read as a bonus by two arms out of three.
///
/// The magnitude is `amount2`'s and is unsigned on purpose. The engine
/// consumes an evaluated amount at eighteen sites and asks the sign at
/// exactly one — this one; the other seventeen are counting cards to draw,
/// tokens to make or life to gain, where a negative number has no meaning to
/// give.
pub(super) fn signed_amount(a: &Amount, state: &GameState, you: PlayerId, res: &Resolution) -> i16 {
    signed(a, state, you, res)
}

fn signed(a: &Amount, state: &GameState, you: PlayerId, res: &Resolution) -> i16 {
    if let Amount::IfCondition {
        condition,
        then,
        otherwise,
    } = a
    {
        let branch = if immediate::resolution_condition(state, res, **condition) {
            then
        } else {
            otherwise
        };
        return signed(branch, state, you, res);
    }
    if matches!(a, Amount::TargetPower) {
        return target_chars(res, state).and_then(|c| c.power).unwrap_or(0);
    }
    if matches!(a, Amount::TargetToughness) {
        return target_chars(res, state)
            .and_then(|c| c.toughness)
            .unwrap_or(0);
    }
    if matches!(a, Amount::SourcePower) {
        return state
            .damage_source(res.source, source_version(state, res))
            .and_then(|s| s.characteristics().power)
            .unwrap_or(0);
    }
    if matches!(a, Amount::SourceToughness) {
        return state
            .damage_source(res.source, source_version(state, res))
            .and_then(|s| s.characteristics().toughness)
            .unwrap_or(0);
    }
    let v = i16::try_from(amount2(a, state, you, res)).unwrap_or(i16::MAX);
    if a.is_negative() { -v } else { v }
}

pub(super) fn modify_source(
    state: &mut GameState,
    res: &Resolution,
    modifier: baylee_cards_dsl::Modifier,
    duration: baylee_cards_dsl::Duration,
) {
    let Some(source) = subjects::source(state, res).filter(|r| subjects::on_battlefield(state, *r))
    else {
        return;
    };
    let timestamp = state.next_timestamp();
    let filter = crate::effects::EffectFilter::object(state, source.object);
    if !state.source_duration_holds(duration, res.source, res.controller, filter) {
        return;
    }
    state.effects.register(crate::effects::ContinuousEffect {
        id: baylee_core::ids::EffectId::new(0),
        source: Some(res.source),
        controller: res.controller,
        origin: crate::effects::EffectOrigin::Resolution,
        layer: modifier.layer(),
        timestamp,
        duration,
        filter,
        modifier,
    });
    if matches!(modifier, baylee_cards_dsl::Modifier::GrantStatic { .. }) {
        state.refresh_characteristics();
        crate::effects::sync_granted_statics(state);
    }
}

/// Executes one counter/P-T effect.
#[allow(clippy::too_many_lines)] // the family is one flat table
pub(super) fn exec(state: &mut GameState, res: &mut Resolution, op: Effect) -> Option<Pending> {
    let you = res.controller;
    match op {
        Effect::ChangeAttachedCounters {
            kind,
            amount,
            remove,
        } => {
            let host = eval::attached_for_ability(
                state,
                res.source,
                source_version(state, res),
                source_attachment_lki(state, res.on_stack),
            )?;
            let reference = baylee_core::ids::DamageSourceRef {
                object: host.id,
                version: host.version,
            };
            if subjects::on_battlefield(state, reference) {
                let amount = u16::try_from(amount2(&amount, state, you, res)).unwrap_or(u16::MAX);
                if remove {
                    crate::replacement::remove_counters_by(
                        state,
                        reference.object,
                        kind,
                        amount,
                        Some(res.controller),
                    );
                } else {
                    crate::replacement::put_counters_by(
                        state,
                        res.controller,
                        reference.object,
                        kind,
                        amount,
                    );
                }
            }
            None
        }
        Effect::ModifyAttached { modifier, duration } => {
            let host = eval::attached_for_ability(
                state,
                res.source,
                source_version(state, res),
                source_attachment_lki(state, res.on_stack),
            )?;
            let reference = baylee_core::ids::DamageSourceRef {
                object: host.id,
                version: host.version,
            };
            if subjects::on_battlefield(state, reference) {
                let filter =
                    crate::effects::EffectFilter::ObjectIs(reference.object, reference.version);
                if state.source_duration_holds(duration, res.source, you, filter) {
                    let timestamp = state.next_timestamp();
                    state.effects.register(crate::effects::ContinuousEffect {
                        id: baylee_core::ids::EffectId::new(0),
                        source: Some(res.source),
                        controller: you,
                        origin: crate::effects::EffectOrigin::Resolution,
                        layer: modifier.layer(),
                        timestamp,
                        duration,
                        filter,
                        modifier,
                    });
                }
            }
            None
        }
        Effect::SetSourcePTFromTarget { duration } => {
            if let Some(chars) = target_chars(res, state) {
                let modifier = baylee_cards_dsl::Modifier::SetPT(
                    chars.power.unwrap_or(0),
                    chars.toughness.unwrap_or(0),
                );
                modify_source(state, res, modifier, duration);
            }
            None
        }
        Effect::ModifySource { modifier, duration } => {
            modify_source(state, res, modifier, duration);
            None
        }
        Effect::SetSourceToughness {
            base,
            offset,
            duration,
        } => {
            let value = signed(&base, state, you, res).saturating_add(offset);
            modify_source(
                state,
                res,
                baylee_cards_dsl::Modifier::SetToughness(value),
                duration,
            );
            None
        }
        Effect::MoveCounter { from, to, kind } => {
            super::counter_move::start(state, res, from, to, kind)
        }
        Effect::MoveCounterToEvent { kind } => {
            let source = subjects::source(state, res)?;
            let target = baylee_core::ids::DamageSourceRef {
                object: res.event_object?,
                version: event_object_identity(state, res)?.0,
            };
            let moved =
                crate::replacement::move_counters(state, res.controller, source, target, kind, 1);
            res.subject.counters_moved =
                res.subject.counters_moved.saturating_add(u32::from(moved));
            None
        }
        Effect::MoveCounters {
            from,
            to,
            kind,
            count,
        } => super::counter_move::start_multi(state, res, from, to, kind, count),
        Effect::RemoveCounters {
            subject,
            kind,
            count,
        } => super::counter_removal::start_generic(state, res, subject, kind, count),
        Effect::MultiplyCounters {
            subject,
            kind,
            factor,
        } => {
            multiply_counters(state, res, subject, kind, factor);
            None
        }
        Effect::AddCounterSource { kind, amount } => {
            let source = subjects::source(state, res)?;
            if subjects::on_battlefield(state, source) {
                let n = u16::try_from(amount2(&amount, state, you, res)).unwrap_or(u16::MAX);
                crate::replacement::put_counters_by(state, res.controller, source.object, kind, n);
            }
            None
        }
        Effect::AddCountersUpTo {
            kind,
            amount,
            maximum,
        } => {
            let target = this_to_affect(state, res)?;
            let obj = state.object(target)?;
            if obj.zone != crate::zone::Zone::Battlefield {
                return None;
            }
            let room = maximum.saturating_sub(obj.counters.get(kind));
            let max = amount2(&amount, state, you, res).min(u32::from(room));
            if max == 0 {
                return None;
            }
            res.awaiting = Some(AwaitingOp::Counters {
                target,
                version: obj.version,
                kind,
                maximum,
            });
            Some(Pending::ChooseNumber {
                player: you,
                min: 0,
                max,
                reason: crate::choice::NumberPrompt::Counters { target, kind },
            })
        }
        Effect::AddCounter { kind, amount } => {
            // Only a station ability puts charge counters equal to the power of
            // the creature tapped for it (CR 702.184a), and rules may count
            // another number there (CR 702.184c).
            let n = if kind == baylee_cards_dsl::CounterKind::Charge
                && matches!(amount, Amount::TappedPower)
            {
                crate::static_rules::station_power(state, res.on_stack, res.source)
            } else {
                amount2(&amount, state, you, res)
            };
            let n = u16::try_from(n).unwrap_or(u16::MAX);
            // "Put a +1/+1 counter on **each of** up to two target
            // creatures": every target, not the first. `this_object` answers
            // `res.targets.first()`, which is the whole truth for a
            // one-subject effect and silently dropped the second of
            // Rishkar, Peema Renegade's two — the only card in the pool that
            // names more than one. `Effect::UntapTarget` has walked
            // `res.targets` since it was written, so this is a sibling
            // reader that asked fewer questions rather than a rule nobody
            // had.
            //
            // The untargeted spelling still falls back to the source, which
            // is what "put a counter on this creature" needs; and a targeted
            // ability whose targets all became illegal resolves with an
            // empty list and puts nothing anywhere, which is the same
            // no-subject answer `this_object` gave by returning `None`.
            // A player-only target does not redirect an instruction about
            // the source (Jinxed Choker); an empty optional *object* target
            // still names nothing (Karn's +1, Yawgmoth's activation), and
            // neither does an object target that became illegal beside a
            // legal player (`subjects::names_targets`, CR 608.2b).
            if subjects::names_targets(state, res) {
                let plans = res
                    .targets
                    .iter()
                    .filter_map(|&target| {
                        subjects::target(state, res, target)
                            .filter(|&reference| subjects::is_current(state, reference))?;
                        crate::replacement::counter_order::plan(
                            state,
                            res.controller,
                            target,
                            vec![(kind, n)],
                            true,
                            None,
                        )
                    })
                    .collect();
                crate::replacement::counter_order::enqueue_batch(state, plans, Vec::new());
            } else {
                let target = this_to_affect(state, res)?;
                crate::replacement::put_counters_by(state, res.controller, target, kind, n);
            }
            None
        }
        Effect::PutCountersOnChosenControlled {
            who,
            filter,
            kind,
            count,
        } => {
            let n = u16::try_from(amount2(&count, state, you, res)).unwrap_or(u16::MAX);
            if n == 0 {
                return None;
            }
            let mut players = players_of(who, state, you, res);
            super::chosen::order_apnap(state, &mut players);
            let (player, options) =
                super::chosen::next_asked(state, &mut players, filter, you, res.source)?;
            res.awaiting = Some(AwaitingOp::PutCountersOnChosenControlled {
                asked: player,
                filter,
                kind,
                count: n,
                remaining: players,
                chosen: Vec::new(),
            });
            Some(Pending::ChooseCards {
                player,
                options,
                min: 1,
                max: 1,
                prompt: crate::choice::ChoicePrompt::Generic,
                total: None,
            })
        }
        Effect::PutEachCounterKindFromSource { target } => {
            let counters: Vec<(baylee_cards_dsl::CounterKind, u16)> = state
                .damage_source(res.source, source_version(state, res))
                .map_or_else(Vec::new, |src| {
                    src.counters
                        .iter()
                        .filter_map(|(kind, count)| (count > 0).then_some((kind, 1)))
                        .collect()
                });
            if counters.is_empty() {
                return None;
            }
            let recipients: smallvec::SmallVec<[ObjectId; 2]> = match target {
                baylee_cards_dsl::TargetSpec::ThisObject => subjects::source(state, res)
                    .filter(|&r| subjects::on_battlefield(state, r))
                    .map(|r| r.object)
                    .into_iter()
                    .collect(),
                baylee_cards_dsl::TargetSpec::EventObject => subjects::event(state, res)
                    .filter(|&r| subjects::on_battlefield(state, r))
                    .map(|r| r.object)
                    .into_iter()
                    .collect(),
                _ => zones::spec_objects(state, res, target)
                    .into_iter()
                    .filter(|&target_id| {
                        subjects::target(state, res, target_id)
                            .is_some_and(|r| subjects::is_current(state, r))
                            && state
                                .object(target_id)
                                .is_some_and(|o| o.zone == crate::zone::Zone::Battlefield)
                    })
                    .collect(),
            };
            let plans: Vec<_> = recipients
                .into_iter()
                .filter_map(|recipient| {
                    crate::replacement::counter_order::plan(
                        state,
                        res.controller,
                        recipient,
                        counters.clone(),
                        true,
                        None,
                    )
                })
                .collect();
            if !plans.is_empty() {
                crate::replacement::counter_order::enqueue_batch(state, plans, Vec::new());
            }
            None
        }
        Effect::PutAllCountersFrom { donor, target } => {
            let counters = donor_all_counters(state, res, donor);
            if counters.is_empty() {
                return None;
            }
            let recipients: smallvec::SmallVec<[ObjectId; 2]> = match target {
                baylee_cards_dsl::TargetSpec::ThisObject => subjects::source(state, res)
                    .filter(|&r| subjects::on_battlefield(state, r))
                    .map(|r| r.object)
                    .into_iter()
                    .collect(),
                baylee_cards_dsl::TargetSpec::EventObject => subjects::event(state, res)
                    .filter(|&r| subjects::on_battlefield(state, r))
                    .map(|r| r.object)
                    .into_iter()
                    .collect(),
                _ => zones::spec_objects(state, res, target)
                    .into_iter()
                    .filter(|&target_id| {
                        subjects::target(state, res, target_id)
                            .is_some_and(|r| subjects::is_current(state, r))
                            && state
                                .object(target_id)
                                .is_some_and(|o| o.zone == crate::zone::Zone::Battlefield)
                    })
                    .collect(),
            };
            enqueue_counter_plans(state, res.controller, recipients, &counters);
            None
        }
        Effect::PutAllCountersFromIntoFound { donor } => {
            let counters = donor_all_counters(state, res, donor);
            if counters.is_empty() {
                return None;
            }
            let recipients: smallvec::SmallVec<[ObjectId; 2]> = res
                .subject
                .found
                .iter()
                .copied()
                .filter(|&r| subjects::on_battlefield(state, r))
                .map(|r| r.object)
                .collect();
            enqueue_counter_plans(state, res.controller, recipients, &counters);
            None
        }
        // As an effect, remove as many as possible (CR 609.3). A `MayDo`
        // cost separately checks that the complete removal is possible.
        Effect::RemoveCounterSelf { kind, n } => {
            if !subjects::source(state, res).is_some_and(|r| {
                subjects::on_battlefield(state, r)
                    || (subjects::is_current(state, r)
                        && state
                            .object(r.object)
                            .is_some_and(|o| o.zone == crate::zone::Zone::Exile))
            }) {
                return None;
            }
            crate::replacement::remove_counters_by(
                state,
                res.source,
                kind,
                n,
                Some(res.controller),
            );
            None
        }
        Effect::RemoveAllCountersSelf { kind } => {
            let source = subjects::source(state, res)?;
            if subjects::on_battlefield(state, source) {
                let n = state.object(source.object)?.counters.get(kind);
                crate::replacement::remove_counters_by(
                    state,
                    source.object,
                    kind,
                    n,
                    Some(res.controller),
                );
            }
            None
        }
        Effect::RemoveAllCountersFilter { filter, kind } => {
            let matching: Vec<ObjectId> = state
                .battlefield_seen()
                .filter(|&id| {
                    state.object(id).is_some_and(|object| {
                        crate::eval::matches_with_context(
                            filter,
                            state,
                            object,
                            res.controller,
                            res.rule_context(),
                        )
                    })
                })
                .collect();
            for id in matching {
                let Some(amount) = state.object(id).map(|object| object.counters.get(kind)) else {
                    continue;
                };
                if amount > 0 {
                    crate::replacement::remove_counters_by(
                        state,
                        id,
                        kind,
                        amount,
                        Some(res.controller),
                    );
                }
            }
            None
        }
        Effect::RemoveAllCountersTarget => super::counter_removal::start(state, res, None),
        Effect::RemoveUpToCountersTarget { maximum } => {
            super::counter_removal::start(state, res, Some(maximum))
        }
        Effect::AddCounterFilter {
            filter,
            kind,
            amount,
        } => {
            let recipients = Recipients::of(state, res, filter)?;
            let n = u16::try_from(amount2(&amount, state, you, res)).unwrap_or(u16::MAX);
            let targeted = crate::target_side::asks_the_targeted_player(filter);
            let objects: Vec<ObjectId> = state
                .battlefield_seen()
                .filter(|id| {
                    state.object(*id).is_some_and(|o| {
                        if targeted {
                            super::matches_in_resolution(filter, state, o, you, res, None)
                        } else {
                            eval::matches_with_context(
                                filter,
                                state,
                                o,
                                you,
                                recipients.context(*id),
                            )
                        }
                    })
                })
                .collect();
            // Per object, not once for the sweep: "a permanent you control"
            // is asked of each permanent the counters land on, so a board
            // holding one of mine and one of theirs gets two answers.
            let plans = objects
                .into_iter()
                .filter_map(|id| {
                    crate::replacement::counter_order::plan(
                        state,
                        res.controller,
                        id,
                        vec![(kind, n)],
                        true,
                        None,
                    )
                })
                .collect();
            crate::replacement::counter_order::enqueue_batch(state, plans, Vec::new());
            None
        }
        Effect::AddCounterCreatedTokens { kind, amount } => {
            let n = u16::try_from(amount2(&amount, state, you, res)).unwrap_or(u16::MAX);
            for id in super::this_way::created_tokens(state, res) {
                crate::entry::put_counters(state, res.controller, id, kind, n);
            }
            None
        }
        Effect::DoubleCountersFilter { filter, kind } => {
            let recipients = Recipients::of(state, res, filter)?;
            // Each count is read before any counter lands, and each
            // permanent gets as many as it had (CR 701.10e) — a doubler in
            // play doubles what arrives, not what was there. A phased-out
            // creature is treated as though it doesn't exist (CR 702.26b).
            let objects: Vec<(ObjectId, u16)> = state
                .battlefield_seen()
                .filter_map(|id| {
                    let o = state.object(id)?;
                    eval::matches_with_context(filter, state, o, you, recipients.context(id))
                        .then(|| (id, o.counters.get(kind)))
                })
                .filter(|(_, n)| *n > 0)
                .collect();
            let plans = objects
                .into_iter()
                .filter_map(|(id, n)| {
                    crate::replacement::counter_order::plan(
                        state,
                        res.controller,
                        id,
                        vec![(kind, n)],
                        true,
                        None,
                    )
                })
                .collect();
            crate::replacement::counter_order::enqueue_batch(state, plans, Vec::new());
            None
        }
        Effect::DrainAllCountersIntoSelf => {
            // COMPAT(rules_revision 9): Thief of Blood used to trigger after entry.
            let drained = crate::entry::drain_all_counters(state, res.controller);
            if drained > 0 {
                crate::replacement::put_counters_by(
                    state,
                    res.controller,
                    res.source,
                    baylee_cards_dsl::CounterKind::P1P1,
                    drained,
                );
            }
            // Kept beside the door's own invalidation: the drain is a
            // characteristic change too, and it happens whether or not
            // anything is placed afterwards.
            state.invalidate_projections();
            None
        }
        Effect::SetPTFilter {
            filter,
            power,
            toughness,
            duration,
        } => {
            // Read before anything is registered: an ability that said
            // "target" and got none, or whose object is gone, sets the power
            // and toughness of nobody.
            let this = if matches!(filter, baylee_cards_dsl::Filter::This) {
                this_to_affect(state, res)?
            } else {
                res.source
            };
            let p = signed(&power, state, you, res);
            let t = signed(&toughness, state, you, res);
            let ts = state.next_timestamp();
            let modifier = baylee_cards_dsl::Modifier::SetPT(p, t);
            // `This` means the target here, exactly as it does in
            // `CreateContinuousEffect` — the two are written as one
            // sentence on a card ("becomes a creature with power and
            // toughness equal to its mana value") and had to be able to
            // name the same object. Without this arm the only way to
            // write the P/T half was a filter describing the *kind* of
            // permanent, which then set the P/T of every permanent of
            // that kind on every battlefield. Karn's +1 on an artifact
            // land is what found it: the land's mana value is nought, so
            // every noncreature artifact in the game became a 0/0 and
            // was put into a graveyard by the next state-based check.
            let filters = if matches!(filter, baylee_cards_dsl::Filter::This) {
                smallvec::smallvec![crate::effects::EffectFilter::object(state, this)]
            } else {
                super::bound_now_with_context(
                    state,
                    filter,
                    &modifier,
                    you,
                    res.rule_context(),
                    None,
                )
            };
            for filter in filters {
                state.effects.register(crate::effects::ContinuousEffect {
                    id: baylee_core::ids::EffectId::new(0),
                    source: Some(res.source),
                    controller: you,
                    origin: crate::effects::EffectOrigin::Resolution,
                    layer: baylee_cards_dsl::Layer::PtSet,
                    timestamp: ts,
                    duration,
                    filter,
                    modifier,
                });
            }
            None
        }
        Effect::SetPTByCountFilter {
            filter,
            power,
            toughness,
            duration,
        } => {
            let probe = baylee_cards_dsl::Modifier::SetPT(0, 0);
            let filters = if matches!(filter, baylee_cards_dsl::Filter::This) {
                let this = this_to_affect(state, res)?;
                smallvec::smallvec![crate::effects::EffectFilter::object(state, this)]
            } else {
                super::bound_now_with_context(state, filter, &probe, you, res.rule_context(), None)
            };
            if filters.is_empty() {
                return None;
            }
            let ts = state.next_timestamp();
            let context = res.rule_context();
            for ef in filters {
                let crate::effects::EffectFilter::ObjectIs(id, _) = ef else {
                    continue;
                };
                let Some(obj) = state.object(id) else {
                    continue;
                };
                let p = crate::layers::pt_count_for_resolution(state, obj, you, power, context);
                let t = crate::layers::pt_count_for_resolution(state, obj, you, toughness, context);
                state.effects.register(crate::effects::ContinuousEffect {
                    id: baylee_core::ids::EffectId::new(0),
                    source: Some(res.source),
                    controller: you,
                    origin: crate::effects::EffectOrigin::Resolution,
                    layer: baylee_cards_dsl::Layer::PtSet,
                    timestamp: ts,
                    duration,
                    filter: ef,
                    modifier: baylee_cards_dsl::Modifier::SetPT(p, t),
                });
            }
            None
        }
        Effect::PutCountersDivided { kind, .. } => {
            let shares: smallvec::SmallVec<[(ObjectId, u16); 4]> = state
                .divided
                .iter()
                .find(|(id, _)| *id == res.on_stack)
                .map_or_default(|(_, shares)| {
                    shares
                        .iter()
                        .filter_map(|(target, n)| match *target {
                            crate::choice::TargetRef::Object(reference)
                                if res.targets.contains(&reference.object)
                                    && state.source_identity(reference.object)
                                        == Some(reference) =>
                            {
                                Some((reference.object, u16::try_from(*n).unwrap_or(u16::MAX)))
                            }
                            _ => None,
                        })
                        .collect()
                });
            for (id, count) in shares {
                if count > 0 {
                    crate::replacement::put_counters_by(state, res.controller, id, kind, count);
                }
            }
            None
        }
        Effect::ModifyFilter {
            filter,
            controlled_by,
            modifier,
            duration,
        } => {
            let seats = controlled_by.map(|rel| super::players_of(rel, state, you, res));
            let filters = if matches!(filter, baylee_cards_dsl::Filter::This) {
                let this = this_to_affect(state, res)?;
                if seats.as_ref().is_some_and(|seats| {
                    state
                        .object(this)
                        .is_none_or(|object| !seats.contains(&object.controller))
                }) {
                    return None;
                }
                smallvec::smallvec![crate::effects::EffectFilter::object(state, this)]
            } else {
                super::bound_now_with_context(
                    state,
                    filter,
                    &modifier,
                    you,
                    res.rule_context(),
                    seats.as_deref(),
                )
            };
            let timestamp = state.next_timestamp();
            for filter in filters {
                state.effects.register(crate::effects::ContinuousEffect {
                    id: baylee_core::ids::EffectId::new(0),
                    source: Some(res.source),
                    controller: you,
                    origin: crate::effects::EffectOrigin::Resolution,
                    layer: modifier.layer(),
                    timestamp,
                    duration,
                    filter,
                    modifier,
                });
            }
            None
        }
        Effect::PumpFilter {
            filter,
            controlled_by,
            power,
            toughness,
            keywords,
            duration,
        } => {
            let p = signed(&power, state, you, res);
            let t = signed(&toughness, state, you, res);
            // "Creatures target player controls get -2/-2": the seat is
            // read here, where the resolution knows what it chose, and the
            // set is the one it names on the battlefield now — the same
            // moment CR 611.2c fixes it at. A relation naming nobody (a
            // trigger that lost its target) shrinks nothing, which is the
            // whole sentence doing nothing rather than half of it.
            let seats = controlled_by.map(|rel| super::players_of(rel, state, you, res));
            let filters = if matches!(filter, baylee_cards_dsl::Filter::This) {
                // `PumpFilter { filter: &Filter::This }` always names the ability's
                // source (single-target pumps use `Effect::PumpTarget`), even when
                // the same ability also targets another object (e.g. Kogla, Drana,
                // Fleshformer, Hoard-Smelter Dragon).
                let this = subjects::source_to_affect(state, res)?;
                if seats.as_ref().is_some_and(|seats| {
                    state
                        .object(this)
                        .is_none_or(|o| !seats.contains(&o.controller))
                }) {
                    return None;
                }
                smallvec::smallvec![crate::effects::EffectFilter::object(state, this)]
            } else if matches!(filter, baylee_cards_dsl::Filter::AttachedToBySource) {
                // "Enchanted creature gets +3/+3": the host now, or the one it
                // had as it left, sacrificed to pay for this (Briar Shield).
                // A trigger's "it" is the creature the event was about, as
                // `sweep_filter` reads it, wherever the Aura has gone since.
                let host = match super::subjects::event_subject(state, res) {
                    Some(subject) if super::subjects::on_battlefield(state, subject) => {
                        subject.object
                    }
                    Some(_) => return None,
                    None => super::attached_host(state, res)?.0,
                };
                if seats.as_ref().is_some_and(|seats| {
                    state
                        .object(host)
                        .is_none_or(|o| !seats.contains(&o.controller))
                }) {
                    return None;
                }
                smallvec::smallvec![crate::effects::EffectFilter::object(state, host)]
            } else {
                // COMPAT(rules_revision 9): a bare blocking restriction
                // used to bind like a +0/+0 change of characteristics.
                let modifier = if state.rules_revision >= 9
                    && matches!((power, toughness), (Amount::Fixed(0), Amount::Fixed(0)))
                    && keywords == baylee_cards_dsl::KeywordSet::CANT_BLOCK
                {
                    baylee_cards_dsl::Modifier::AddKeyword(keywords)
                } else {
                    baylee_cards_dsl::Modifier::ModifyPT(p, t)
                };
                super::bound_now_with_context(
                    state,
                    filter,
                    &modifier,
                    you,
                    res.rule_context(),
                    seats.as_deref(),
                )
            };
            pump(state, res, you, &filters, (p, t), keywords, duration);
            None
        }
        Effect::PumpFilterPerKeyword {
            filter,
            keywords,
            count_protection,
            duration,
        } => {
            // Bind the set before calculating any bonus (CR 611.2c). Each
            // member keeps its own count, so one effect cannot use a shared
            // `Amount` the way an ordinary PumpFilter does.
            let bound = super::bound_now_with_context(
                state,
                filter,
                &baylee_cards_dsl::Modifier::ModifyPT(1, 1),
                you,
                res.rule_context(),
                None,
            );
            for filter in bound {
                let crate::effects::EffectFilter::ObjectIs(id, version) = filter else {
                    continue;
                };
                let Some(object) = state.object(id) else {
                    continue;
                };
                let n = listed_ability_count(state, object, keywords, count_protection);
                if n > 0 {
                    pump(
                        state,
                        res,
                        you,
                        &[crate::effects::EffectFilter::ObjectIs(id, version)],
                        (n, n),
                        baylee_cards_dsl::KeywordSet::EMPTY,
                        duration,
                    );
                }
            }
            None
        }
        Effect::PumpTarget {
            power,
            toughness,
            keywords,
            duration,
        }
        | Effect::PumpEventObject {
            power,
            toughness,
            keywords,
            duration,
        } => {
            let p = signed(&power, state, you, res);
            let t = signed(&toughness, state, you, res);
            let filters: SmallVec<[crate::effects::EffectFilter; 4]> =
                if matches!(op, Effect::PumpTarget { .. }) {
                    // Every target, not just the first: a spell that pumps two
                    // creatures is one effect per creature, because an
                    // `EffectFilter` names exactly one object.
                    res.targets
                        .iter()
                        .map(|target| crate::effects::EffectFilter::object(state, *target))
                        .collect()
                } else {
                    // "It gets ..." is not a target. Retain the triggering
                    // incarnation, and do nothing if it left or returned.
                    super::subjects::event(state, res)
                        .filter(|reference| super::subjects::on_battlefield(state, *reference))
                        .map(|reference| {
                            crate::effects::EffectFilter::ObjectIs(
                                reference.object,
                                reference.version,
                            )
                        })
                        .into_iter()
                        .collect()
                };
            pump(state, res, you, &filters, (p, t), keywords, duration);
            None
        }
        Effect::PumpTargetSlot {
            slot,
            power,
            toughness,
            keywords,
            duration,
        } => {
            let p = signed(&power, state, you, res);
            let t = signed(&toughness, state, you, res);
            let filters = pump_slot_filters(state, res, slot);
            pump(state, res, you, &filters, (p, t), keywords, duration);
            None
        }
        Effect::DoublePT {
            subject,
            double_power,
            double_toughness,
            keywords,
            duration,
        } => {
            if matches!(
                duration,
                baylee_cards_dsl::Duration::WhileSourceTapped { .. }
            ) && !source_still_tapped(state, res)
            {
                return None;
            }
            let bound: SmallVec<[crate::effects::EffectFilter; 4]> = match subject {
                baylee_cards_dsl::DoublePtSubject::Source => super::subjects::source(state, res)
                    .filter(|reference| super::subjects::on_battlefield(state, *reference))
                    .map(|reference| {
                        crate::effects::EffectFilter::ObjectIs(reference.object, reference.version)
                    })
                    .into_iter()
                    .collect(),
                baylee_cards_dsl::DoublePtSubject::Attached => {
                    let host = match super::subjects::event_subject(state, res) {
                        Some(reference) if super::subjects::on_battlefield(state, reference) => {
                            reference.object
                        }
                        Some(_) => return None,
                        None => super::attached_host(state, res)?.0,
                    };
                    smallvec::smallvec![crate::effects::EffectFilter::object(state, host)]
                }
                baylee_cards_dsl::DoublePtSubject::EventObject => {
                    super::subjects::event(state, res)
                        .filter(|reference| super::subjects::on_battlefield(state, *reference))
                        .map(|reference| {
                            crate::effects::EffectFilter::ObjectIs(
                                reference.object,
                                reference.version,
                            )
                        })
                        .into_iter()
                        .collect()
                }
                baylee_cards_dsl::DoublePtSubject::Targets => res
                    .targets
                    .iter()
                    .filter(|&&target| {
                        state
                            .object(target)
                            .is_some_and(|o| o.zone == crate::zone::Zone::Battlefield)
                    })
                    .map(|&target| crate::effects::EffectFilter::object(state, target))
                    .collect(),
                baylee_cards_dsl::DoublePtSubject::Filter(filter) => super::bound_now_with_context(
                    state,
                    filter,
                    &baylee_cards_dsl::Modifier::ModifyPT(1, 1),
                    you,
                    res.rule_context(),
                    None,
                ),
            };
            // CR 611.2c & CR 701.10b–c: read each affected permanent's current
            // power/toughness before registering any continuous effect, then
            // register all halves under one shared timestamp (CR 613.7).
            let snapshots: SmallVec<[(crate::effects::EffectFilter, i16, i16); 4]> = bound
                .into_iter()
                .filter_map(|filter| {
                    let crate::effects::EffectFilter::ObjectIs(id, version) = filter else {
                        return None;
                    };
                    let object = state.object(id)?;
                    let chars = object.characteristics();
                    let dp = if double_power {
                        chars.power.unwrap_or(0)
                    } else {
                        0
                    };
                    let dt = if double_toughness {
                        chars.toughness.unwrap_or(0)
                    } else {
                        0
                    };
                    Some((crate::effects::EffectFilter::ObjectIs(id, version), dp, dt))
                })
                .collect();
            if snapshots.is_empty() {
                return None;
            }
            let timestamp = state.next_timestamp();
            for (filter, dp, dt) in snapshots {
                let mut fx = crate::effects::ContinuousEffect {
                    id: baylee_core::ids::EffectId::new(0),
                    source: Some(res.source),
                    controller: you,
                    origin: crate::effects::EffectOrigin::Resolution,
                    layer: baylee_cards_dsl::Layer::PtModify,
                    timestamp,
                    duration,
                    filter,
                    modifier: baylee_cards_dsl::Modifier::ModifyPT(dp, dt),
                };
                if (dp, dt) != (0, 0) {
                    state.effects.register(fx.clone());
                }
                if !keywords.is_empty() {
                    fx.layer = baylee_cards_dsl::Layer::Ability;
                    fx.modifier = baylee_cards_dsl::Modifier::AddKeyword(keywords);
                    state.effects.register(fx);
                }
            }
            None
        }
        _ => unreachable!("not a counter/P-T effect"),
    }
}

/// A target instance never slides into the other one's place after pruning.
fn pump_slot_filters(
    state: &GameState,
    res: &Resolution,
    slot: baylee_cards_dsl::TargetSlot,
) -> SmallVec<[crate::effects::EffectFilter; 4]> {
    use baylee_cards_dsl::TargetSlot;
    let bind = |reference: baylee_core::ids::DamageSourceRef| {
        crate::effects::EffectFilter::ObjectIs(reference.object, reference.version)
    };
    if slot == TargetSlot::This {
        return super::subjects::source(state, res)
            .filter(|reference| super::subjects::on_battlefield(state, *reference))
            .map(bind)
            .into_iter()
            .collect();
    }
    let targets = res.slot_targets(slot);
    targets
        .iter()
        .filter_map(|target| super::subjects::target(state, res, *target))
        .filter(|reference| super::subjects::on_battlefield(state, *reference))
        .map(bind)
        .collect()
}

/// Counts distinct listed abilities on one projected object. Protection is
/// deliberately a boolean: "protection from black" and "protection from red"
/// are two variants of the one ability a card such as Akroma lists. The old
/// protection keyword bit and parameterized protection modifiers therefore
/// share that single contribution rather than being added independently.
fn listed_ability_count(
    state: &GameState,
    object: &crate::object::GameObject,
    listed: baylee_cards_dsl::KeywordSet,
    count_protection: bool,
) -> i16 {
    let projected = object.characteristics().keywords;
    let protection_bit = baylee_cards_dsl::KeywordSet::PROTECTION_BLACK;
    let mut counted = projected.bits() & listed.bits();
    if count_protection {
        counted &= !protection_bit.bits();
    }
    let has_protection = count_protection
        && (projected.contains(protection_bit)
            || state.effects.iter().any(|effect| {
                matches!(
                    effect.modifier,
                    baylee_cards_dsl::Modifier::ProtectionFrom(_)
                        | baylee_cards_dsl::Modifier::ProtectionFromExiledWithSourceTypes
                ) && crate::effects::applies_to(state, effect, object)
            }));
    i16::try_from(counted.count_ones() + u32::from(has_protection)).unwrap_or(i16::MAX)
}

/// Registers one pump: a P/T modifier, and a keyword grant beside it when
/// the effect carries keywords.
///
/// The two are separate `ContinuousEffect`s because they sit in different
/// layers — keywords in layer 6, P/T in 7c (CR 613.1) — and a `Modifier`
/// carries one change. They share a timestamp so nothing can order itself
/// between the halves of a single pump.
fn pump(
    state: &mut GameState,
    res: &Resolution,
    you: baylee_core::ids::PlayerId,
    filters: &[crate::effects::EffectFilter],
    pt: (i16, i16),
    keywords: baylee_cards_dsl::KeywordSet,
    duration: baylee_cards_dsl::Duration,
) {
    // CR 611.2b: "for as long as this remains tapped" that is already over
    // as the pump would begin does nothing.
    if matches!(
        duration,
        baylee_cards_dsl::Duration::WhileSourceTapped { .. }
    ) && !source_still_tapped(state, res)
    {
        return;
    }
    let timestamp = state.next_timestamp();
    for filter in filters {
        let mut fx = crate::effects::ContinuousEffect {
            id: baylee_core::ids::EffectId::new(0),
            source: Some(res.source),
            controller: you,
            origin: crate::effects::EffectOrigin::Resolution,
            layer: baylee_cards_dsl::Layer::PtModify,
            timestamp,
            duration,
            filter: *filter,
            modifier: baylee_cards_dsl::Modifier::ModifyPT(pt.0, pt.1),
        };
        // A pump of +0/+0 with keywords is Rush of Blood's shape, not a bug:
        // register the P/T half only when it moves something.
        if pt != (0, 0) {
            state.effects.register(fx.clone());
        }
        if !keywords.is_empty() {
            fx.layer = baylee_cards_dsl::Layer::Ability;
            fx.modifier = baylee_cards_dsl::Modifier::AddKeyword(keywords);
            state.effects.register(fx);
        }
    }
}

/// The event's permanent as it was on the battlefield, also once it has left
/// (CR 608.2h).
pub(super) fn event_permanent<'a>(
    state: &'a GameState,
    res: &Resolution,
) -> Option<&'a crate::object::GameObject> {
    let event = res.event_object?;
    let on_battlefield =
        |object: &&crate::object::GameObject| object.zone == crate::zone::Zone::Battlefield;
    super::event_object_identity(state, res)
        .and_then(|(version, _)| {
            state
                .damage_source(event, Some(version))
                .filter(on_battlefield)
                .or_else(|| {
                    state
                        .damage_source(event, Some(version.checked_sub(1)?))
                        .filter(on_battlefield)
                })
        })
        .or_else(|| {
            state
                .damage_sources
                .iter()
                .rev()
                .map(|object| &**object)
                .find(|object| object.id == event && on_battlefield(object))
        })
}

fn donor_all_counters(
    state: &GameState,
    res: &Resolution,
    donor: baylee_cards_dsl::CounterDonor,
) -> Vec<(baylee_cards_dsl::CounterKind, u16)> {
    let donor_obj = match donor {
        baylee_cards_dsl::CounterDonor::JustPut { one_of_each } => {
            let riders = state.object(res.on_stack).map(|o| o.riders.iter());
            return riders
                .into_iter()
                .flatten()
                .filter_map(|rider| match *rider {
                    crate::object::Rider::CounterJustPut(kind, n) => {
                        Some((kind, if one_of_each { 1 } else { n }))
                    }
                    _ => None,
                })
                .collect();
        }
        baylee_cards_dsl::CounterDonor::Source => {
            state.damage_source(res.source, source_version(state, res))
        }
        baylee_cards_dsl::CounterDonor::Event => event_permanent(state, res),
    };
    donor_obj.map_or_else(Vec::new, |src| {
        src.counters
            .iter()
            .filter_map(|(kind, count)| (count > 0).then_some((kind, count)))
            .collect()
    })
}

fn enqueue_counter_plans(
    state: &mut GameState,
    controller: PlayerId,
    recipients: smallvec::SmallVec<[ObjectId; 2]>,
    counters: &[(baylee_cards_dsl::CounterKind, u16)],
) {
    let plans: Vec<_> = recipients
        .into_iter()
        .filter_map(|recipient| {
            crate::replacement::counter_order::plan(
                state,
                controller,
                recipient,
                counters.to_vec(),
                true,
                None,
            )
        })
        .collect();
    if !plans.is_empty() {
        crate::replacement::counter_order::enqueue_batch(state, plans, Vec::new());
    }
}

/// Multiplies counters of `kind` (or all counter kinds when `kind` is `None`)
/// on `subject` by `factor` (`CR 701.9e`), reading all counts before placing
/// any counters and routing placements through replacement effects.
#[allow(clippy::too_many_lines)]
fn multiply_counters(
    state: &mut GameState,
    res: &Resolution,
    subject: baylee_cards_dsl::CounterSubject,
    kind: Option<baylee_cards_dsl::CounterKind>,
    factor: u16,
) {
    let extra_mult = factor.saturating_sub(1);
    if extra_mult == 0 {
        return;
    }
    let you = res.controller;
    let mut objects: Vec<ObjectId> = Vec::new();
    let mut players: Vec<PlayerId> = Vec::new();
    match subject {
        baylee_cards_dsl::CounterSubject::Targets => {
            for &id in &res.targets {
                if let Some(r) =
                    subjects::target(state, res, id).filter(|r| subjects::on_battlefield(state, *r))
                {
                    objects.push(r.object);
                }
            }
            for p in res.target_players.iter() {
                if !state.has_left(p) {
                    players.push(p);
                }
            }
            if objects.is_empty()
                && players.is_empty()
                && let Some(p) = res.chosen_player
                && !state.has_left(p)
            {
                players.push(p);
            }
        }
        baylee_cards_dsl::CounterSubject::Source => {
            if let Some(r) =
                subjects::source(state, res).filter(|r| subjects::on_battlefield(state, *r))
            {
                objects.push(r.object);
            }
        }
        baylee_cards_dsl::CounterSubject::Attached => {
            if let Some(host) = eval::attached_for_ability(
                state,
                res.source,
                source_version(state, res),
                source_attachment_lki(state, res.on_stack),
            ) {
                let r = baylee_core::ids::DamageSourceRef {
                    object: host.id,
                    version: host.version,
                };
                if subjects::on_battlefield(state, r) {
                    objects.push(r.object);
                }
            }
        }
        baylee_cards_dsl::CounterSubject::EventObject => {
            if let Some(object) = res.event_object
                && let Some((version, _)) = event_object_identity(state, res)
            {
                let r = baylee_core::ids::DamageSourceRef { object, version };
                if subjects::on_battlefield(state, r) {
                    objects.push(r.object);
                }
            }
        }
        baylee_cards_dsl::CounterSubject::Player(who) => {
            for p in players_of(who, state, you, res) {
                if !state.has_left(p) {
                    players.push(p);
                }
            }
        }
    }
    let object_batches: Vec<(ObjectId, Vec<(baylee_cards_dsl::CounterKind, u16)>)> = objects
        .into_iter()
        .filter_map(|id| {
            let obj = state.object(id)?;
            let additions: Vec<(baylee_cards_dsl::CounterKind, u16)> = obj
                .counters
                .iter()
                .filter(|&(k, n)| n > 0 && kind.is_none_or(|w| w == k))
                .map(|(k, n)| (k, n.saturating_mul(extra_mult)))
                .filter(|&(_, add)| add > 0)
                .collect();
            (!additions.is_empty()).then_some((id, additions))
        })
        .collect();
    let player_batches: Vec<(PlayerId, Vec<(baylee_cards_dsl::CounterKind, u16)>)> = players
        .into_iter()
        .filter_map(|p| {
            let additions: Vec<(baylee_cards_dsl::CounterKind, u16)> = state.players
                [usize::from(p.get())]
            .counters()
            .into_iter()
            .filter(|&(k, n)| n > 0 && kind.is_none_or(|w| w == k))
            .map(|(k, n)| (k, n.saturating_mul(extra_mult)))
            .filter(|&(_, add)| add > 0)
            .collect();
            (!additions.is_empty()).then_some((p, additions))
        })
        .collect();
    let plans = object_batches
        .into_iter()
        .filter_map(|(id, additions)| {
            crate::replacement::counter_order::plan(
                state,
                res.controller,
                id,
                additions,
                true,
                None,
            )
        })
        .collect();
    crate::replacement::counter_order::enqueue_batch(state, plans, Vec::new());
    for (p, additions) in player_batches {
        for (k, add) in additions {
            state.put_player_counters_by(res.controller, p, k, u32::from(add));
        }
    }
}

#[cfg(test)]
mod pump_tests {
    #[allow(clippy::wildcard_imports)] // the family vocabulary, as above
    use super::*;
    use crate::engine::synthetic::{SyntheticLookup, preset};
    use baylee_cards_dsl::{Duration, Filter, KeywordSet, Layer, Modifier, PlayerRel};

    fn me() -> PlayerId {
        PlayerId::new(0)
    }

    fn state() -> GameState {
        GameState::from_preset(&preset(11, &[]), &SyntheticLookup::new(vec![]))
            .expect("a two-seat game")
    }

    /// A permanent with a controller and nothing else: what a pump reads is
    /// the battlefield list and the controller, and a printed card would put
    /// four other characteristics in front of the question.
    fn permanent(state: &mut GameState, seat: PlayerId, name: &str) -> ObjectId {
        let name = state.names.intern(name);
        state.create_bare(seat, ObjectKind::Permanent, name, ZoneLocation::Battlefield)
    }

    /// A resolution of `source`, controlled by seat 0, pointing at
    /// `targets`.
    fn resolution(source: ObjectId, targets: &[ObjectId]) -> Resolution {
        Resolution {
            source,
            on_stack: source,
            controller: me(),
            effects: vec![],
            pc: 0,
            targets: targets.iter().copied().collect(),
            second_targets: SmallVec::new(),
            x: None,
            chosen_player: None,
            target_players: baylee_core::ids::SeatSet::new(),
            event_object: None,
            awaiting: None,
            targeted: !targets.is_empty(),
            mana_ability: false,
            countered_source: None,
            target_lki: None,
            subject: crate::resolve::SubjectContext::default(),
            text: crate::text_changes::TextChangeMap::IDENTITY,
            event_mana: None,
            retarget_left: None,
            loot: None,
            draw_watch: None,
            this_way_from: None,
            coin_stake: None,
        }
    }

    /// `(layer, modifier, timestamp)` of everything registered, in order.
    fn registered(state: &GameState) -> Vec<(Layer, Modifier, u64)> {
        state
            .effects
            .iter()
            .map(|fx| (fx.layer, fx.modifier, fx.timestamp))
            .collect()
    }

    fn pump_target(power: Amount, toughness: Amount, keywords: KeywordSet) -> Effect {
        Effect::PumpTarget {
            power,
            toughness,
            keywords,
            duration: Duration::UntilEndOfTurn,
        }
    }

    #[test]
    fn event_object_pump_binds_the_triggering_incarnation_without_targeting() {
        let mut state = state();
        let creature = permanent(&mut state, me(), "blocking creature");
        let source = permanent(&mut state, me(), "Battle Cry trigger");
        let identity = state.source_identity(creature).unwrap();
        let mut res = resolution(source, &[]);
        res.event_object = Some(creature);
        res.subject.set_event_identity(Some((identity, 1)));

        exec(
            &mut state,
            &mut res,
            Effect::PumpEventObject {
                power: Amount::Fixed(0),
                toughness: Amount::Fixed(1),
                keywords: KeywordSet::EMPTY,
                duration: Duration::UntilEndOfTurn,
            },
        );

        assert!(res.targets.is_empty());
        assert!(!res.targeted);
        let effects: Vec<_> = state.effects.iter().collect();
        assert_eq!(effects.len(), 1);
        assert_eq!(effects[0].modifier, Modifier::ModifyPT(0, 1));
        let crate::effects::EffectFilter::ObjectIs(object, version) = effects[0].filter else {
            panic!("the pump is bound to one exact object");
        };
        assert_eq!((object, version), (creature, identity.version));
    }

    #[test]
    fn event_object_pump_does_not_follow_a_new_incarnation() {
        let mut state = state();
        let creature = permanent(&mut state, me(), "blocking creature");
        let source = permanent(&mut state, me(), "Battle Cry trigger");
        let identity = state.source_identity(creature).unwrap();
        let mut res = resolution(source, &[]);
        res.event_object = Some(creature);
        res.subject.set_event_identity(Some((identity, 1)));
        state
            .move_object(
                creature,
                ZoneLocation::Graveyard(me()),
                ZonePosition::Top,
                crate::event::Cause::Effect,
            )
            .unwrap();
        state
            .move_object(
                creature,
                ZoneLocation::Battlefield,
                ZonePosition::Top,
                crate::event::Cause::Effect,
            )
            .unwrap();

        exec(
            &mut state,
            &mut res,
            Effect::PumpEventObject {
                power: Amount::Fixed(0),
                toughness: Amount::Fixed(1),
                keywords: KeywordSet::EMPTY,
                duration: Duration::UntilEndOfTurn,
            },
        );

        assert!(state.effects.is_empty());
    }

    #[test]
    fn doubling_uses_the_live_target_or_the_exact_event_object() {
        use baylee_cards_dsl::CounterKind;
        use baylee_core::preset::RULES_REVISION;

        let kind = CounterKind::P1P1;
        for (revision, expected) in [(RULES_REVISION, 2), (8, 4)] {
            let mut state = state();
            state.rules_revision = revision;
            let creature = permanent(&mut state, me(), "attacker");
            let source = permanent(&mut state, me(), "observer");
            let identity = state.source_identity(creature).unwrap();
            let mut res = resolution(source, &[]);
            res.event_object = Some(creature);
            res.subject.set_event_identity(Some((identity, 1)));
            for zone in [ZoneLocation::Exile(me()), ZoneLocation::Battlefield] {
                state
                    .move_object(
                        creature,
                        zone,
                        ZonePosition::Top,
                        crate::event::Cause::Effect,
                    )
                    .unwrap();
            }
            state.object_mut(creature).unwrap().counters.add(kind, 2);
            let double = Effect::DoubleCountersFilter {
                filter: &Filter::Reference,
                kind,
            };
            exec(&mut state, &mut res, double);
            assert_eq!(state.object(creature).unwrap().counters.get(kind), expected);

            let target = permanent(&mut state, me(), "target");
            state.object_mut(target).unwrap().counters.add(kind, 1);
            res.targets.push(target);
            res.targeted = true;
            exec(&mut state, &mut res, double);
            assert_eq!(state.object(target).unwrap().counters.get(kind), 2);
        }
    }

    #[test]
    fn explicit_pump_slots_do_not_slide_when_either_target_instance_is_illegal() {
        use baylee_cards_dsl::TargetSlot;
        for absent in [None, Some(TargetSlot::First), Some(TargetSlot::Second)] {
            let mut state = state();
            let first = permanent(&mut state, me(), "first target");
            let second = permanent(&mut state, me(), "second target");
            let source = permanent(&mut state, me(), "spell");
            let mut res = resolution(source, &[first]);
            res.second_targets.push(second);
            if absent == Some(TargetSlot::First) {
                res.targets.clear();
            } else if absent == Some(TargetSlot::Second) {
                res.second_targets.clear();
            }
            for (slot, power, toughness) in [
                (TargetSlot::First, Amount::NegXFixed(2), Amount::Fixed(0)),
                (TargetSlot::Second, Amount::Fixed(0), Amount::NegXFixed(5)),
            ] {
                exec(
                    &mut state,
                    &mut res,
                    Effect::PumpTargetSlot {
                        slot,
                        power,
                        toughness,
                        keywords: KeywordSet::EMPTY,
                        duration: Duration::UntilEndOfTurn,
                    },
                );
            }
            let effects: Vec<_> = state.effects.iter().collect();
            assert_eq!(effects.len(), if absent.is_some() { 1 } else { 2 });
            for effect in effects {
                let crate::effects::EffectFilter::ObjectIs(target, _) = effect.filter else {
                    panic!("pump is bound to an exact target");
                };
                assert_eq!(
                    effect.modifier,
                    if target == first {
                        assert_ne!(absent, Some(TargetSlot::First));
                        Modifier::ModifyPT(-2, 0)
                    } else {
                        assert_eq!(target, second);
                        assert_ne!(absent, Some(TargetSlot::Second));
                        Modifier::ModifyPT(0, -5)
                    }
                );
            }
        }
    }

    /// **One printed sentence, two continuous effects, one timestamp.**
    ///
    /// "Target creature gets +2/+2 and gains flying until end of turn" is a
    /// single pump, and a `Modifier` carries one change — so it has to be
    /// registered twice. CR 613.1 puts the two halves in different layers
    /// and applies them in layer order, keywords (6) before power and
    /// toughness (7c), which is why they cannot be one effect however much
    /// the card reads like one thing.
    ///
    /// The shared timestamp is the half that is invisible until something
    /// else happens in between. Timestamps order effects *within* a layer
    /// (CR 613.7), so two calls to `next_timestamp` here would leave a gap
    /// another effect could be registered into — and the two halves of one
    /// sentence would then be ordered on either side of an effect that
    /// arrived after both of them.
    #[test]
    fn a_pump_with_keywords_is_two_effects_in_two_layers_under_one_timestamp() {
        let mut state = state();
        let bear = permanent(&mut state, me(), "Grizzly Bears");
        let source = permanent(&mut state, me(), "Giant Growth");
        let mut res = resolution(source, &[bear]);

        assert!(state.effects.is_empty(), "nothing is registered yet");
        exec(
            &mut state,
            &mut res,
            pump_target(Amount::Fixed(2), Amount::Fixed(2), KeywordSet::FLYING),
        );

        let fx = registered(&state);
        assert_eq!(fx.len(), 2, "one sentence, two effects");
        assert_eq!(fx[0].0, Layer::PtModify);
        assert_eq!(fx[0].1, Modifier::ModifyPT(2, 2));
        assert_eq!(fx[1].0, Layer::Ability);
        assert_eq!(fx[1].1, Modifier::AddKeyword(KeywordSet::FLYING));
        assert_eq!(
            fx[0].2, fx[1].2,
            "the halves of one pump share a timestamp, so nothing can be \
             ordered between them"
        );

        // And the two are about the creature that was targeted, not about
        // the spell that did the targeting.
        for effect in state.effects.iter() {
            assert!(
                matches!(effect.filter, crate::effects::EffectFilter::ObjectIs(id, _) if id == bear),
                "a pump names its target: {:?}",
                effect.filter
            );
            assert_eq!(effect.controller, me());
            assert_eq!(effect.duration, Duration::UntilEndOfTurn);
        }
    }

    /// **Each half is registered only when it moves something**, which is
    /// what makes Rush of Blood's shape — a `+0/+0` carrying keywords —
    /// something other than a defect.
    ///
    /// The P/T half of that would be a continuous effect in layer 7c adding
    /// nought to a power and nought to a toughness: it changes no
    /// characteristic and still takes a timestamp, so it is a rank in the
    /// layer's ordering that nothing printed asked for. The keyword half of
    /// a plain Giant Growth is the same nothing from the other side.
    #[test]
    fn a_pump_registers_the_halves_that_move_something_and_no_others() {
        let cases: [(Amount, KeywordSet, &[Layer]); 4] = [
            (
                Amount::Fixed(0),
                KeywordSet::FLYING,
                &[Layer::Ability], // Rush of Blood: keywords and no numbers
            ),
            (
                Amount::Fixed(2),
                KeywordSet::EMPTY,
                &[Layer::PtModify], // Giant Growth: numbers and no keywords
            ),
            (
                Amount::Fixed(2),
                KeywordSet::FLYING,
                &[Layer::PtModify, Layer::Ability],
            ),
            (Amount::Fixed(0), KeywordSet::EMPTY, &[]),
        ];

        for (amount, keywords, expected) in cases {
            let mut state = state();
            let bear = permanent(&mut state, me(), "Grizzly Bears");
            let source = permanent(&mut state, me(), "Rush of Blood");
            let mut res = resolution(source, &[bear]);
            exec(&mut state, &mut res, pump_target(amount, amount, keywords));

            let layers: Vec<Layer> = registered(&state).into_iter().map(|f| f.0).collect();
            assert_eq!(
                layers, expected,
                "{amount:?} with {keywords:?} registers the wrong halves"
            );
        }
    }

    /// **The sign is read per half.** `signed` is the one place a pump's
    /// direction is decided, and it is called once for the power and once
    /// for the toughness — a reader that took the direction from one of them
    /// and applied it to both would be right on every symmetric pump in the
    /// pool and wrong on the asymmetric ones, which is a great many cards
    /// reading `+2/-2`.
    ///
    /// The magnitude is unsigned on purpose, so `NegXFixed(2)` is a two that
    /// happens to point downwards rather than a minus two.
    #[test]
    fn each_half_of_a_pump_carries_its_own_direction() {
        for (power, toughness, expected) in [
            (Amount::Fixed(2), Amount::Fixed(2), Modifier::ModifyPT(2, 2)),
            (
                Amount::NegXFixed(2),
                Amount::NegXFixed(2),
                Modifier::ModifyPT(-2, -2),
            ),
            (
                Amount::Fixed(2),
                Amount::NegXFixed(2),
                Modifier::ModifyPT(2, -2),
            ),
            (
                Amount::NegXFixed(3),
                Amount::Fixed(1),
                Modifier::ModifyPT(-3, 1),
            ),
        ] {
            let mut state = state();
            let bear = permanent(&mut state, me(), "Grizzly Bears");
            let source = permanent(&mut state, me(), "the spell");
            let mut res = resolution(source, &[bear]);
            exec(
                &mut state,
                &mut res,
                pump_target(power, toughness, KeywordSet::EMPTY),
            );

            let fx = registered(&state);
            assert_eq!(fx.len(), 1);
            assert_eq!(fx[0].1, expected, "{power:?}/{toughness:?}");
        }
    }

    /// **Every target, not just the first.** An `EffectFilter` names exactly
    /// one object, so a spell that pumps two creatures is two effects — and
    /// a reader that registered against `targets.first()` would leave the
    /// second creature unchanged while the spell resolved and the journal
    /// said it had.
    #[test]
    fn a_pump_is_registered_once_per_target() {
        let mut state = state();
        let first = permanent(&mut state, me(), "Grizzly Bears");
        let second = permanent(&mut state, me(), "Runeclaw Bear");
        let source = permanent(&mut state, me(), "the spell");
        let mut res = resolution(source, &[first, second]);

        exec(
            &mut state,
            &mut res,
            pump_target(Amount::Fixed(1), Amount::Fixed(1), KeywordSet::EMPTY),
        );

        let named: Vec<ObjectId> = state
            .effects
            .iter()
            .map(|fx| match fx.filter {
                crate::effects::EffectFilter::ObjectIs(id, _) => id,
                crate::effects::EffectFilter::Dsl(f)
                | crate::effects::EffectFilter::DslAbout(f, ..)
                | crate::effects::EffectFilter::DslControlledBy(f, ..)
                | crate::effects::EffectFilter::DslWithSubtype(f, ..) => {
                    panic!("a dynamic filter: {f:?}")
                }
            })
            .collect();
        assert_eq!(named, vec![first, second]);
    }

    #[test]
    fn blocking_rule_keeps_the_chosen_seat_even_without_creatures() {
        let mut state = state();
        state.rules_revision = baylee_core::preset::RULES_REVISION;
        let source = permanent(&mut state, me(), "the spell");
        let mut res = resolution(source, &[]);
        let seat = PlayerId::new(1);
        res.chosen_player = Some(seat);
        exec(
            &mut state,
            &mut res,
            Effect::PumpFilter {
                filter: &Filter::CREATURE,
                controlled_by: Some(PlayerRel::Chosen),
                power: Amount::Fixed(0),
                toughness: Amount::Fixed(0),
                keywords: KeywordSet::CANT_BLOCK,
                duration: Duration::UntilEndOfTurn,
            },
        );
        assert!(state.effects.iter().any(|fx| matches!(&fx.filter,
            crate::effects::EffectFilter::DslControlledBy(_, seats) if *seats == [seat].into_iter().collect())));
    }

    /// **A relation that names nobody shrinks nothing**, which is the whole
    /// sentence doing nothing rather than half of it.
    ///
    /// "Creatures target player controls get -2/-2" reads its seat where the
    /// resolution knows what it chose. A trigger that lost its target
    /// chooses no player, and the set is then empty rather than absent — the
    /// difference between shrinking nobody's creatures and shrinking
    /// everybody's, because a `None` seat list is what `PumpFilter` passes
    /// when the sentence names no player at all.
    #[test]
    fn a_pump_at_a_player_nobody_chose_touches_no_creature() {
        static CREATURES: Filter = Filter::CREATURE;

        let mut state = state();
        let mine = permanent(&mut state, me(), "Grizzly Bears");
        let theirs = permanent(&mut state, PlayerId::new(1), "Runeclaw Bear");
        for id in [mine, theirs] {
            state.object_mut(id).expect("just created").base_mut().types =
                baylee_core::types::TypeSet::CREATURE;
        }
        let source = permanent(&mut state, me(), "the trigger");
        let mut res = resolution(source, &[]);
        res.chosen_player = None;

        let shrink = Effect::PumpFilter {
            filter: &CREATURES,
            controlled_by: Some(PlayerRel::Chosen),
            power: Amount::NegXFixed(2),
            toughness: Amount::NegXFixed(2),
            keywords: KeywordSet::EMPTY,
            duration: Duration::UntilEndOfTurn,
        };
        exec(&mut state, &mut res, shrink);
        assert!(
            state.effects.is_empty(),
            "no player was chosen, so no creature was named"
        );

        // The counter-evidence: the same sentence with a player behind it
        // reaches that player's creatures and nobody else's.
        res.chosen_player = Some(PlayerId::new(1));
        exec(&mut state, &mut res, shrink);
        let named: Vec<ObjectId> = state
            .effects
            .iter()
            .map(|fx| match fx.filter {
                crate::effects::EffectFilter::ObjectIs(id, _) => id,
                crate::effects::EffectFilter::Dsl(f)
                | crate::effects::EffectFilter::DslAbout(f, ..)
                | crate::effects::EffectFilter::DslControlledBy(f, ..)
                | crate::effects::EffectFilter::DslWithSubtype(f, ..) => {
                    panic!("a dynamic filter: {f:?}")
                }
            })
            .collect();
        assert_eq!(named, vec![theirs]);
    }
    #[test]
    fn bounded_counter_choice_finishes_once_and_never_removes_existing_counters() {
        use baylee_cards_dsl::CounterKind;
        for (existing, chosen, expected) in [(5, 0, 5), (5, 2, 7), (9, 0, 9)] {
            let mut state = state();
            let source = permanent(&mut state, me(), "Bounded counters");
            state
                .object_mut(source)
                .unwrap()
                .counters
                .add(CounterKind::P1P1, existing);
            let before = state.players[0].life;
            let mut res = resolution(source, &[]);
            res.effects = vec![
                Effect::AddCountersUpTo {
                    kind: CounterKind::P1P1,
                    amount: Amount::Fixed(4),
                    maximum: 7,
                },
                Effect::GainLife {
                    amount: Amount::Fixed(1),
                },
            ];
            let flow = run(&mut state, &mut res);
            if existing < 7 {
                assert!(matches!(
                    flow,
                    Flow::Wait(Pending::ChooseNumber { min: 0, max: 2, .. })
                ));
                assert!(matches!(
                    resume_with_number(&mut state, &mut res, chosen),
                    Flow::Complete
                ));
            } else {
                assert!(matches!(flow, Flow::Complete));
            }
            assert_eq!(
                state
                    .object(source)
                    .unwrap()
                    .counters
                    .get(CounterKind::P1P1),
                expected
            );
            assert_eq!(
                state.players[0].life,
                before + 1,
                "the next instruction runs exactly once"
            );
        }
    }
}
