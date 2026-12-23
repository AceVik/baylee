//! Counters distributed as an effect is applied: "distribute three +1/+1
//! counters among any number of creatures you control". Nothing is targeted.
//! The controller says who gets some, then how many each, and all of them are
//! put there at once (CR 608.2d).

use super::{AwaitingOp, Flow, Pending, Resolution, amount2, run, subjects};
use crate::choice::{ChoicePrompt, NumberPrompt, TargetRef};
use crate::eval;
use crate::replacement::counter_order;
use crate::state::GameState;
use baylee_cards_dsl::{Amount, CounterKind, Recipients};
use baylee_core::ids::{DamageSourceRef, ObjectId};

/// A distribution whose choices are not all made.
#[derive(Clone, PartialEq, Eq, Hash, Debug)]
pub struct Distribution {
    kind: CounterKind,
    /// The counters not given to anybody yet.
    left: u16,
    /// Who gets some, once chosen.
    among: Vec<DamageSourceRef>,
    /// How many each of the first of them gets.
    given: Vec<u16>,
}

/// Begins one: the question who gets some, or everything on the only
/// permanent there is where somebody must. With none, or no counter, nothing
/// happens.
pub(super) fn start(
    state: &mut GameState,
    res: &mut Resolution,
    among: Recipients,
    kind: CounterKind,
    amount: &Amount,
) -> Option<Pending> {
    let you = res.controller;
    let left = u16::try_from(amount2(amount, state, you, res)).unwrap_or(u16::MAX);
    let this = match among {
        Recipients::ThisAndAnyNumberOf(_) => subjects::source(state, res)
            .filter(|&source| subjects::on_battlefield(state, source))
            .map(|source| source.object),
        Recipients::Of(_) | Recipients::AnyNumberOf(_) => None,
    };
    let filter = among.filter();
    let targeted = crate::target_side::asks_the_targeted_player(filter);
    let options: Vec<ObjectId> = state
        .battlefield_seen()
        .filter(|&id| {
            this == Some(id)
                || state.object(id).is_some_and(|object| {
                    if targeted {
                        super::matches_in_resolution(filter, state, object, you, res, None)
                    } else {
                        eval::matches_with_context(filter, state, object, you, res.rule_context())
                    }
                })
        })
        .collect();
    if left == 0 || options.is_empty() {
        return None;
    }
    // Any number may be none (CR 107.1c).
    let somebody = this.is_some() || matches!(among, Recipients::Of(_));
    let plan = Distribution {
        kind,
        left,
        among: Vec::new(),
        given: Vec::new(),
    };
    if somebody && options.len() == 1 {
        return chosen(state, res, plan, &options);
    }
    res.awaiting = Some(AwaitingOp::DistributeCounters(Box::new(plan)));
    let max = u16::try_from(options.len()).unwrap_or(u16::MAX).min(left);
    Some(Pending::ChooseCards {
        player: you,
        options,
        min: u8::from(somebody),
        max: u8::try_from(max).unwrap_or(u8::MAX),
        prompt: ChoicePrompt::Generic,
        total: None,
    })
}

/// Goes on with those who get some.
pub(super) fn chosen(
    state: &mut GameState,
    res: &mut Resolution,
    mut plan: Distribution,
    among: &[ObjectId],
) -> Option<Pending> {
    plan.among = among
        .iter()
        .filter_map(|&object| state.source_identity(object))
        .collect();
    next_share(state, res, plan)
}

/// Asks for the next share there is a choice about, or puts the counters.
fn next_share(
    state: &mut GameState,
    res: &mut Resolution,
    mut plan: Distribution,
) -> Option<Pending> {
    while let Some(&recipient) = plan.among.get(plan.given.len()) {
        let after = u16::try_from(plan.among.len() - plan.given.len() - 1).unwrap_or(u16::MAX);
        let most = plan.left.saturating_sub(after);
        if after > 0 && most > 1 {
            let reason = NumberPrompt::DivideCounters {
                kind: plan.kind,
                target: TargetRef::Object(recipient),
                index: u8::try_from(plan.given.len()).unwrap_or(u8::MAX),
                of: u8::try_from(plan.among.len()).unwrap_or(u8::MAX),
                left: u32::from(plan.left),
            };
            res.awaiting = Some(AwaitingOp::DistributeCounters(Box::new(plan)));
            return Some(Pending::ChooseNumber {
                player: res.controller,
                min: 1,
                max: u32::from(most),
                reason,
            });
        }
        // The last of them takes what is left, and with one for each there is
        // nothing to choose.
        plan.left -= most;
        plan.given.push(most);
    }
    let plans = plan
        .among
        .iter()
        .zip(&plan.given)
        .filter(|(recipient, _)| subjects::on_battlefield(state, **recipient))
        .filter_map(|(recipient, &n)| {
            let counters = vec![(plan.kind, n)];
            counter_order::plan(
                state,
                res.controller,
                recipient.object,
                counters,
                true,
                None,
            )
        })
        .collect();
    counter_order::enqueue_batch(state, plans, Vec::new());
    None
}

/// Takes one share.
pub(super) fn share(
    state: &mut GameState,
    res: &mut Resolution,
    mut plan: Distribution,
    number: u32,
) -> Flow {
    let n = u16::try_from(number).unwrap_or(u16::MAX).min(plan.left);
    plan.left -= n;
    plan.given.push(n);
    if let Some(pending) = next_share(state, res, plan) {
        return Flow::Wait(pending);
    }
    res.pc += 1;
    run(state, res)
}
