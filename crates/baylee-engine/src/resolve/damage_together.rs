//! One sentence of damage is one event (CR 120.4, 608.2c).
//!
//! "It deals 2 damage to any target and 3 damage to you" is written as two
//! damage instructions in one list, and "each of those creatures deals
//! damage equal to its power" as an iteration of one. Dealt one after the
//! other, a creature dies before it deals its share, a shield is asked for
//! twice, and "whenever one or more creatures are dealt damage" counts each.
//!
//! [`program`] folds adjacent damage instructions of one static list into
//! one `Effect::Sequence`, which no other list leaves in a running program,
//! and an iteration that does nothing but deal damage collects what each
//! turn would deal and deals it after the last.

use super::{Resolution, flatten, life};
use crate::choice::Pending;
use crate::damage::Assignment;
use crate::state::GameState;
use baylee_cards_dsl::{Amount, Effect, Filter, ThisWay};

/// The effects of one list as a resolution runs them.
///
/// Two lists never fold into each other: two chosen modes, or an
/// instruction and a branch taken before it, are sentences of their own, and
/// so is a nested `Effect::Sequence`.
#[must_use]
pub fn program(state: &GameState, effects: &'static [Effect]) -> Vec<Effect> {
    // COMPAT(rules_revision 6): below it each instruction was an event, but
    // for the pair `life::simultaneous_player_half` knows.
    if state.rules_revision < 6 {
        return flatten(effects);
    }
    // COMPAT(rules_revision 9): these other sentences were each several
    // events. Inspect a single printed list before modes are concatenated.
    if state.rules_revision >= 9
        && let Some(program) = super::one_event::program(effects)
    {
        return program;
    }
    let mut out = Vec::with_capacity(effects.len());
    fold(effects, &mut out);
    out
}

fn fold(effects: &'static [Effect], out: &mut Vec<Effect>) {
    let mut at = 0;
    while at < effects.len() {
        let first = first_amount(&effects[at]);
        let run = effects[at..]
            .iter()
            .enumerate()
            .take_while(|(n, effect)| {
                *n == 0 && joins(effect, false) || *n > 0 && continues(effect, first)
            })
            .count();
        if run > 1 {
            out.push(Effect::Sequence(&effects[at..at + run]));
            at += run;
            continue;
        }
        if let Effect::Sequence(parts) = &effects[at] {
            fold(parts, out);
        } else {
            out.push(effects[at]);
        }
        at += 1;
    }
}

/// How many instructions of the printed list an `effect` that has run stands
/// for. A sentence with a second target puts its parts behind itself
/// ([`sentence`]), and those are the ones that count.
#[must_use]
pub fn printed_width(effect: &Effect) -> usize {
    match effect {
        Effect::Sequence(parts) if parts.iter().any(|part| of_a_group(part).is_some()) => 0,
        Effect::Sequence(parts) => parts.len(),
        _ => 1,
    }
}

/// What a clause does to its own group of targets: "… and 2 damage to
/// another target".
fn of_a_group(effect: &Effect) -> Option<&'static [Effect]> {
    match effect {
        Effect::WithSecondTarget(inner)
        | Effect::WithThirdTarget(inner)
        | Effect::WithAllTargets(inner) => Some(*inner),
        _ => None,
    }
}

/// Whether `effect` is damage that can be part of one event with its
/// neighbours. A later part must not read what an earlier one did.
fn joins(effect: &Effect, later: bool) -> bool {
    if let Some(inner) = of_a_group(effect) {
        return !inner.is_empty() && inner.iter().all(|part| joins(part, true));
    }
    match amount_of(effect) {
        Some(amount) => !later || !reads_an_outcome(amount, 0),
        None => matches!(effect, Effect::EventObjectDealsDamageEqualToPower { .. }),
    }
}

/// Whether `effect` goes on with the sentence whose first amount is `first`.
///
/// The list does not say where a sentence ends. An amount damage can change
/// ("damage equal to your life total") is read again by a sentence of its
/// own, so it goes on only where the sentence prints one amount for all of
/// its parts ("damage equal to its power to that creature and to you").
fn continues(effect: &Effect, first: Option<&Amount>) -> bool {
    if let Some(inner) = of_a_group(effect) {
        return !inner.is_empty() && inner.iter().all(|part| continues(part, first));
    }
    amount_of(effect).is_some_and(|amount| Some(amount) == first || settled(amount, 0))
}

fn first_amount(effect: &'static Effect) -> Option<&'static Amount> {
    match of_a_group(effect) {
        Some(inner) => inner.first().and_then(first_amount),
        None => amount_of(effect),
    }
}

/// The amount a damage instruction prints.
fn amount_of(effect: &Effect) -> Option<&Amount> {
    match effect {
        Effect::DealDamage { amount, .. }
        | Effect::DealDamageEach { amount, .. }
        | Effect::DealDamageToAttached { amount }
        | Effect::DealDamageToTargetController { amount }
        | Effect::GrantorDealsDamage { amount, .. }
        | Effect::EventObjectDealsDamage { amount, .. }
        | Effect::EventObjectDealsDamageEach { amount, .. } => Some(amount),
        _ => None,
    }
}

/// Whether no damage can change `amount` before the resolution goes on. Life
/// totals, counters and powers it can; permanents do not leave in the middle
/// of a resolution, so a count of them stands. What is not named here makes
/// a sentence of its own.
fn settled(amount: &Amount, depth: u8) -> bool {
    if depth >= 8 {
        return false;
    }
    match amount {
        Amount::Fixed(_)
        | Amount::X
        | Amount::XIfSourceWasForetold { .. }
        | Amount::XPlusCommanderCasts
        | Amount::DoubleX
        | Amount::EventAmount
        | Amount::SacrificedManaValue
        | Amount::SacrificedPower
        | Amount::SacrificedToughness
        | Amount::SacrificedTotalPower
        | Amount::RememberedManaValue
        | Amount::ManaSpentToCast
        | Amount::TimesKicked
        | Amount::LastDieRoll
        | Amount::LibrarySize(_)
        | Amount::HandSize(_)
        | Amount::StartingLifeTotal(_) => true,
        Amount::CountOf { filter, .. } | Amount::ControlledCount { filter, .. } => {
            of_a_kind(filter, 0)
        }
        Amount::Half { base, .. }
        | Amount::Divided { base, .. }
        | Amount::Times { base, .. }
        | Amount::Plus { base, .. }
        | Amount::SaturatingSub { base, .. }
        | Amount::ConstantMinus { subtract: base, .. } => settled(base, depth + 1),
        Amount::Sum { left, right } | Amount::Difference { left, right } => {
            settled(left, depth + 1) && settled(right, depth + 1)
        }
        _ => false,
    }
}

/// Whether `filter` asks only what a card is and whose.
fn of_a_kind(filter: &Filter, depth: u8) -> bool {
    match filter {
        Filter::Any
        | Filter::This
        | Filter::Another
        | Filter::IsToken
        | Filter::HasType(_)
        | Filter::HasSubtype(_)
        | Filter::HasNonbasicLandType
        | Filter::HasSupertype(_)
        | Filter::HasColor(_)
        | Filter::ControlledByYou
        | Filter::ControlledBy(_)
        | Filter::OwnedBy(_) => true,
        Filter::Not(inner) => depth < 8 && of_a_kind(inner, depth + 1),
        Filter::And(all) | Filter::Or(all) => {
            depth < 8 && all.iter().all(|one| of_a_kind(one, depth + 1))
        }
        _ => false,
    }
}

/// Whether `amount` counts what the instructions before it did.
fn reads_an_outcome(amount: &Amount, depth: u8) -> bool {
    if depth >= 8 {
        return true;
    }
    match amount {
        Amount::ThisWay(what) => matches!(
            what,
            ThisWay::DamageDealt
                | ThisWay::DamageDealtToYou
                | ThisWay::Died(_)
                | ThisWay::Destroyed(_)
                | ThisWay::ExcessDamage
                | ThisWay::DamagePrevented
        ),
        Amount::ThisWayBy { .. } | Amount::PlayersThisWay(_) => true,
        Amount::Half { base, .. }
        | Amount::Divided { base, .. }
        | Amount::Times { base, .. }
        | Amount::Plus { base, .. }
        | Amount::Negated(base)
        | Amount::SaturatingSub { base, .. }
        | Amount::ConstantMinus { subtract: base, .. } => reads_an_outcome(base, depth + 1),
        Amount::Sum { left, right } | Amount::Difference { left, right } => {
            reads_an_outcome(left, depth + 1) || reads_an_outcome(right, depth + 1)
        }
        Amount::IfCondition {
            then, otherwise, ..
        } => reads_an_outcome(then, depth + 1) || reads_an_outcome(otherwise, depth + 1),
        _ => false,
    }
}

/// Whether `effects` do nothing but deal damage, whatever branch is taken:
/// an iteration of them is one event.
pub(super) fn only_damage(effects: &'static [Effect]) -> bool {
    !effects.is_empty()
        && effects.iter().all(|effect| match effect {
            Effect::Sequence(inner) => only_damage(inner),
            Effect::IfKicked { then, otherwise } => {
                (then.is_empty() || only_damage(then))
                    && (otherwise.is_empty() || only_damage(otherwise))
                    && !(then.is_empty() && otherwise.is_empty())
            }
            other => joins(other, true),
        })
}

/// Runs one sentence: each part is counted before any of it is dealt
/// (CR 608.2h). `Effect::Sequence(&[])` is the end of a sentence whose parts
/// had to run one by one, each for its own targets.
pub(super) fn sentence(
    state: &mut GameState,
    res: &mut Resolution,
    parts: &'static [Effect],
) -> Option<Pending> {
    if parts.is_empty() {
        return deal(state, res);
    }
    if parts.iter().all(|part| of_a_group(part).is_none()) {
        return life::sentence(state, res, parts);
    }
    // Inside an iteration the iteration deals.
    let end = res
        .subject
        .held_damage
        .is_none()
        .then_some(Effect::Sequence(&[]));
    collect(res);
    let next = res.pc + 1;
    res.effects
        .splice(next..next, parts.iter().copied().chain(end));
    None
}

/// One source's damage to one recipient is one amount: "an additional 1
/// damage to each green creature".
pub(super) fn one_amount_each(assignments: Vec<Assignment>) -> Vec<Assignment> {
    let mut out: Vec<Assignment> = Vec::with_capacity(assignments.len());
    for next in assignments {
        if let Some(same) = out.iter_mut().find(|a| {
            (a.source, a.source_version, a.recipient, a.is_combat)
                == (
                    next.source,
                    next.source_version,
                    next.recipient,
                    next.is_combat,
                )
        }) {
            same.amount = same.amount.saturating_add(next.amount);
        } else {
            out.push(next);
        }
    }
    out
}

/// Opens the collection of an iteration's damage, unless one is open.
pub(super) fn collect(res: &mut Resolution) {
    if res.subject.held_damage.is_none() {
        res.subject.held_damage = Some(Vec::new());
    }
}

/// The next turn of a loop over players or objects. What its turns do is one
/// event where they do nothing but deal damage.
pub(super) fn advance(
    state: &mut GameState,
    res: &mut Resolution,
    effects: &'static [Effect],
    op: Effect,
) -> Option<Pending> {
    // COMPAT(rules_revision 6): below it the damage of each turn was an event.
    if state.rules_revision < 6 || !only_damage(effects) {
        return super::wave3_ops::advance_repeat_frame(state, res, effects, op);
    }
    collect(res);
    let open = res.subject.repeat_frames.len();
    let asked = super::wave3_ops::advance_repeat_frame(state, res, effects, op);
    if res.subject.repeat_frames.len() < open {
        return deal(state, res);
    }
    asked
}

/// Deals what an iteration collected.
pub(super) fn deal(state: &mut GameState, res: &mut Resolution) -> Option<Pending> {
    let held = res.subject.held_damage.take()?;
    life::deal_together(state, res, held)
}
