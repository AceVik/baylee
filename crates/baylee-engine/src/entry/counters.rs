//! Counter events are replaced against the prospective permanent before entry.
#[allow(clippy::wildcard_imports)]
use super::*;
use crate::object::Rider;

pub(super) fn needs_entry(state: &GameState, id: ObjectId) -> bool {
    // External instructions attach counters after requesting the move. Keep that
    // move open whenever replacement ordering could need a decision. Intrinsic
    // counters alone keep their synchronous path when arithmetic is unambiguous.
    super::has_pre_counter_choice(super::modifiers(state, id))
        || state
            .object(id)
            .is_some_and(|object| compleated_minus(object) > 0)
        || super::scoped::any(state)
        || super::modifiers(state, id).iter().any(|m| {
            matches!(
                m,
                EnterModifier::ChooseCounterPerEntryCount(_)
                    | EnterModifier::Amplify(_)
                    | EnterModifier::Devour { .. }
                    | EnterModifier::Sunburst
                    | EnterModifier::Tribute(_)
                    | EnterModifier::WithDiceRollCounters { .. }
                    | EnterModifier::DrainAllCountersIntoSelf
            )
        })
        || state.effects.iter().any(|effect| {
            matches!(
                effect.modifier,
                baylee_cards_dsl::Modifier::AdditionalCounterPlacement { n: 1.. }
                    | baylee_cards_dsl::Modifier::AdditionalCounterOnEntryByCount { .. }
                    | baylee_cards_dsl::Modifier::DoubleCountersPlacedByYou
                    | baylee_cards_dsl::Modifier::GrantBloodthirst(1..)
                    | baylee_cards_dsl::Modifier::GrantSunburst
            )
        })
        || state.replacement_rules.iter().any(|entry| {
            matches!(
                entry.rule,
                baylee_cards_dsl::ReplacementRule::EnterWithCountersFromSource { .. }
            )
        })
}

/// How many loyalty counters fewer a compleated planeswalker enters with: two
/// for each Phyrexian mana symbol of its cost paid with life (CR 702.150a).
fn compleated_minus(object: &crate::object::GameObject) -> u16 {
    object
        .riders
        .iter()
        .filter_map(|rider| match rider {
            Rider::CompleatedWithLife(symbols) => Some(u16::from(*symbols) * 2),
            _ => None,
        })
        .sum()
}

fn less_loyalty(counters: &mut [(CounterKind, u16)], minus: u16) {
    for (_, amount) in counters
        .iter_mut()
        .filter(|(kind, _)| *kind == CounterKind::Loyalty)
    {
        *amount = amount.saturating_sub(minus);
    }
}

/// Compleated beside other effects that change the number of counters: the
/// permanent's controller says which applies first (CR 616.1), and one order is
/// never worse for them. After what adds and doubles, before what halves. What
/// is still to be taken off at the end is given back.
fn take_compleated(
    plan: &mut crate::replacement::counter_order::CounterPlacementPlan,
    minus: u16,
) -> u16 {
    let halved = plan
        .modifiers
        .iter()
        .any(|step| step.op == baylee_cards_dsl::CounterReplaceOp::HalveFloor);
    if halved {
        less_loyalty(&mut plan.counters, minus);
        return 0;
    }
    minus
}

pub(super) fn question(state: &mut GameState, entry: &mut Attempt) -> Option<Pending> {
    if entry.is_cancelled() {
        return None;
    }
    if !entry.counters_prepared {
        prepare(state, entry);
        entry.counters_prepared = true;
    }
    while let Some(plan) = entry.counter_plans.get_mut(entry.next_counter) {
        if let Some(additional) = plan.question() {
            return Some(Pending::YesNo {
                player: entry.controller,
                prompt: YesNoPrompt::ApplyAdditionalCountersNext {
                    permanent: entry.object,
                    additional: additional.n,
                    kind: additional.kind,
                },
                source: None,
            });
        }
        entry.next_counter += 1;
    }
    None
}

pub(crate) fn drain_all_counters(state: &mut GameState, controller: PlayerId) -> u16 {
    let mut drained: u16 = 0;
    for id in state.battlefield_view() {
        let held: Vec<_> = state
            .object(id)
            .map_or_default(|o| o.counters.iter().collect());
        for (kind, n) in held {
            drained = drained.saturating_add(crate::replacement::remove_counters_by(
                state,
                id,
                kind,
                n,
                Some(controller),
            ));
        }
    }
    drained
}

fn collect_modifier_counters(
    state: &mut GameState,
    entry: &mut Attempt,
    prospective: &crate::object::GameObject,
    from_stack: bool,
    x: u32,
) {
    for modifier in entry.modifiers {
        match modifier {
            EnterModifier::DrainAllCountersIntoSelf => {
                let n = drain_all_counters(state, entry.controller);
                if n > 0 {
                    entry.counters.push((None, CounterKind::P1P1, n));
                }
            }
            EnterModifier::WithCounters { kind, amount } => {
                let n = crate::eval::amount(amount, state, entry.controller, entry.object, Some(x));
                if n > 0 {
                    entry
                        .counters
                        .push((None, *kind, u16::try_from(n).unwrap_or(u16::MAX)));
                }
            }
            EnterModifier::WithDiceRollCounters { kind, count, sides } => {
                let dice =
                    crate::eval::amount(count, state, entry.controller, entry.object, Some(x));
                let rolled = crate::resolve::dice::roll_dice_for_entry(
                    state,
                    entry.controller,
                    dice,
                    *sides,
                );
                if rolled > 0 {
                    entry
                        .counters
                        .push((None, *kind, u16::try_from(rolled).unwrap_or(u16::MAX)));
                }
            }
            EnterModifier::WithCountersIf {
                kind,
                count,
                condition,
            } => {
                if crate::eval::condition_holds(state, entry.controller, entry.object, *condition) {
                    let n =
                        crate::eval::amount(count, state, entry.controller, entry.object, Some(x));
                    if n > 0 {
                        entry
                            .counters
                            .push((None, *kind, u16::try_from(n).unwrap_or(u16::MAX)));
                    }
                }
            }
            EnterModifier::IfKicked {
                index, counters, ..
            } if from_stack
                && *counters > 0
                && index.map_or_else(|| prospective.kicked(), |i| prospective.kicked_with(i)) =>
            {
                entry
                    .counters
                    .push((None, CounterKind::P1P1, u16::from(*counters)));
            }
            EnterModifier::Bloodthirst(amount)
                if crate::eval::condition_holds(
                    state,
                    entry.controller,
                    entry.object,
                    baylee_cards_dsl::Condition::OpponentDealtDamageThisTurn,
                ) =>
            {
                let n = crate::eval::amount(amount, state, entry.controller, entry.object, Some(x));
                if n > 0 {
                    entry.counters.push((
                        None,
                        CounterKind::P1P1,
                        u16::try_from(n).unwrap_or(u16::MAX),
                    ));
                }
            }
            EnterModifier::Sunburst if from_stack => {
                let colors = prospective
                    .paid
                    .as_ref()
                    .map_or(0, |p| p.colors_spent.len());
                if colors > 0 {
                    let is_creature = crate::layers::copiable_values(state, entry.object)
                        .map_or_else(|| prospective.base.types, |values| values.types)
                        .contains(baylee_core::types::TypeSet::CREATURE);
                    let kind = if is_creature {
                        CounterKind::P1P1
                    } else {
                        CounterKind::Charge
                    };
                    entry.counters.push((None, kind, u16::from(colors)));
                }
            }
            _ => {}
        }
    }
}

/// Entry counters from Layer 6 continuous effects that grant Bloodthirst (CR 702.54)
/// or Sunburst (CR 702.44), including stack-to-battlefield effects (CR 400.7b).
fn collect_granted_entry_counters(
    state: &GameState,
    entry: &mut Attempt,
    prospective: &crate::object::GameObject,
    from_stack: bool,
) {
    let chars = prospective.characteristics();
    let lost = chars.abilities_lost;
    let bloodthirst_active = crate::eval::condition_holds(
        state,
        entry.controller,
        entry.object,
        baylee_cards_dsl::Condition::OpponentDealtDamageThisTurn,
    );
    let sunburst_colors = if from_stack {
        prospective
            .paid
            .as_ref()
            .map_or(0, |p| p.colors_spent.len())
    } else {
        0
    };
    let is_creature = chars.types.contains(baylee_core::types::TypeSet::CREATURE);
    for fx in state.effects.as_slice() {
        match fx.modifier {
            baylee_cards_dsl::Modifier::GrantBloodthirst(n) if n > 0 && bloodthirst_active => {
                if lost.is_some_and(|l| crate::object::Characteristics::lost_at(fx.timestamp) <= l)
                    || !crate::effects::applies_to(state, fx, prospective)
                {
                    continue;
                }
                entry.counters.push((None, CounterKind::P1P1, u16::from(n)));
            }
            baylee_cards_dsl::Modifier::GrantSunburst if sunburst_colors > 0 => {
                if lost.is_some_and(|l| crate::object::Characteristics::lost_at(fx.timestamp) <= l)
                    || !crate::effects::applies_to(state, fx, prospective)
                {
                    continue;
                }
                let kind = if is_creature {
                    CounterKind::P1P1
                } else {
                    CounterKind::Charge
                };
                entry
                    .counters
                    .push((None, kind, u16::from(sunburst_colors)));
            }
            _ => {}
        }
    }
    for (kind, count) in super::scoped::counters_for(state, prospective) {
        entry.counters.push((None, kind, count));
    }
}

#[allow(
    clippy::too_many_lines,
    reason = "one pass over everything a permanent can enter with, in rules order"
)]
fn prepare(state: &mut GameState, entry: &mut Attempt) {
    let Some(mut prospective) = state.object(entry.object).cloned() else {
        return;
    };
    let from_stack = prospective.zone == Zone::Stack;
    let x = if from_stack || entry.copy == CopyStatus::Handled {
        prospective.x_value
    } else {
        0
    };
    if let Some(values) = crate::layers::copiable_values(state, entry.object)
        && values
            .types
            .contains(baylee_core::types::TypeSet::PLANESWALKER)
        && let Some(loyalty) = values.loyalty
    {
        entry.counters.push((None, CounterKind::Loyalty, loyalty));
    }
    if from_stack {
        for rider in &prospective.riders {
            if let Rider::EntryP1P1(amount) = rider {
                let Ok(amount) = u16::try_from(*amount) else {
                    state.numeric_failure = Some("mana entry counter amount exceeds u16");
                    continue;
                };
                entry.counters.push((None, CounterKind::P1P1, amount));
            }
            if let Rider::EntryCounters(kind, amount) = rider {
                entry.counters.push((None, *kind, *amount));
            }
        }
        if prospective.riders.contains(&Rider::ImpendingPaid)
            && let Some((n @ 1.., _)) = prospective
                .printed_face()
                .and_then(|face| {
                    state
                        .bases
                        .card(face.card())
                        .and_then(|card| card.faces.get(usize::from(face.face())))
                })
                .and_then(|face| face.impending)
        {
            entry.counters.push((None, CounterKind::Time, u16::from(n)));
        }
    }
    let entered_version = prospective.version.wrapping_add(1);
    prospective.zone = Zone::Battlefield;
    // CR 400.7b: resolution effects on the stack spell carry over onto the
    // entering permanent (`EffectTable::follow_into_permanent` rebinds them
    // inside `move_object`), so keep the spell's version while projecting a
    // stack-to-battlefield entry and reading stack-applied modifiers.
    if !from_stack {
        prospective.version = entered_version;
    }
    let layers = crate::layers::LayerPlan::before_entries(&state.effects, unavailable(state));
    let projection = crate::layers::recompute_with(state, &prospective, &layers);
    prospective
        .cache
        .store(projection.characteristics, &prospective.base);
    prospective.controller = projection.controller;
    entry.controller = projection.controller;
    collect_modifier_counters(state, entry, &prospective, from_stack, x);
    collect_granted_entry_counters(state, entry, &prospective, from_stack);
    if prospective
        .abilities(state.bases.as_ref())
        .iter()
        .any(AbilityDef::is_saga_chapter)
    {
        let lore = u16::from(entry.saga_chapter.unwrap_or(1));
        entry.counters.push((None, CounterKind::Lore, lore));
    }
    if let Some(defense) = crate::battle::intrinsic_defense(&prospective) {
        entry.counters.push((None, CounterKind::Defense, defense));
    }
    entry.counter_caps = prospective_caps(state, &prospective);
    let compleated = if from_stack {
        compleated_minus(&prospective)
    } else {
        0
    };
    // `counter_order::build_plan` stamps `plan.recipient` with the post-move
    // battlefield incarnation version checked by `counters::commit`.
    prospective.version = entered_version;
    let mut groups: Vec<(PlayerId, Vec<(CounterKind, u16)>)> = Vec::new();
    for (by, kind, count) in std::mem::take(&mut entry.counters) {
        // A prohibition removes the placement before replacement ordering.
        if entry.counter_caps.contains(&(kind, 0)) {
            continue;
        }
        let by = by.unwrap_or(entry.controller);
        if let Some((_, counters)) = groups.iter_mut().find(|(player, _)| *player == by) {
            if let Some((_, total)) = counters.iter_mut().find(|(existing, _)| *existing == kind) {
                *total = total.saturating_add(count);
            } else {
                counters.push((kind, count));
            }
        } else {
            groups.push((by, vec![(kind, count)]));
        }
    }
    // An external entry replacement can introduce the event's first counters.
    // Give the entering permanent's controller an empty group to build that
    // plan even when neither the card nor another instruction placed any.
    if !groups.iter().any(|(by, _)| *by == entry.controller) {
        groups.push((entry.controller, Vec::new()));
    }
    for (by, counters) in groups {
        if let Some(mut plan) = crate::replacement::counter_order::build_plan(
            state,
            by,
            &prospective,
            counters,
            true,
            None,
            true,
        ) {
            if by == entry.controller && compleated > 0 {
                entry.compleated_minus = take_compleated(&mut plan, compleated);
            }
            entry.counter_plans.push(plan);
        }
    }
}

fn prospective_caps(
    state: &GameState,
    object: &crate::object::GameObject,
) -> Vec<(CounterKind, u16)> {
    let mut caps = own_caps(state, object);
    caps.extend(state.effects.iter().filter_map(|effect| {
        let baylee_cards_dsl::Modifier::CounterMaximum { kind, maximum } = effect.modifier else {
            return None;
        };
        crate::effects::applies_to(state, effect, object).then_some((kind, maximum))
    }));
    caps
}

// An entering permanent's own prohibitions apply to its prospective body;
// they must constrain the placement before its static effects are registered.
fn own_caps(state: &GameState, object: &crate::object::GameObject) -> Vec<(CounterKind, u16)> {
    object
        .abilities(state.bases.as_ref())
        .iter()
        .filter_map(|ability| {
            let AbilityDef::Static(ability) = ability else {
                return None;
            };
            let baylee_cards_dsl::Modifier::CounterMaximum { kind, maximum } = ability.modifier
            else {
                return None;
            };
            (crate::zone::Zone::Battlefield.matches_ref(ability.source_zone)
                && matches!(ability.filter, Filter::This)
                && ability.condition.is_none_or(|condition| {
                    crate::eval::condition_holds(state, object.controller, object.id, condition)
                }))
            .then_some((kind, maximum))
        })
        .collect()
}

pub(super) fn commit(state: &mut GameState, entry: Attempt) {
    if entry.counter_plans.is_empty() {
        return;
    }
    let recipient = crate::replacement::counter_order::counter_recipient(state, entry.object);
    let mut compleated = entry.compleated_minus;
    for mut plan in entry.counter_plans {
        if plan.by == entry.controller {
            less_loyalty(&mut plan.counters, std::mem::take(&mut compleated));
        }
        for (kind, amount) in &mut plan.counters {
            if let Some(maximum) = entry
                .counter_caps
                .iter()
                .filter_map(|(capped, maximum)| (*capped == *kind).then_some(*maximum))
                .min()
            {
                let already = state
                    .object(entry.object)
                    .map_or(0, |object| object.counters.get(*kind));
                *amount = (*amount).min(maximum.saturating_sub(already));
            }
        }
        crate::replacement::counter_order::commit_plan(state, plan, recipient);
    }
}
