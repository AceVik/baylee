//! Damage that several objects deal by one instruction: "they each deal
//! damage equal to their power to target creature", "each creature deals 1
//! damage to its controller".
//!
//! What one instruction has several objects do is done at once (CR 608.2f),
//! so all of it is one damage event (CR 120.4): every power is read before
//! any damage is dealt, replacement and prevention effects see all of it,
//! and a creature two of them hit is dealt damage one time (CR 603.2c).

use super::{
    AfterDamage, Assignment, DamageResolution, DamageWork, Effect, GameState, Pending, Resolution,
    assignments, batch57, finish_or_suspend,
};
use crate::resolve::immediate::{enter_target_group, leave_target_group};
use crate::resolve::subjects::ActiveTargetGroup;
use baylee_core::ids::DamageSourceRef;

/// The instruction each object of a loop carries out, where that is dealing
/// damage and nothing else.
#[derive(Clone, Copy)]
pub(in crate::resolve) struct EachDeals {
    deal: Effect,
    /// It is aimed at the second target group.
    second: bool,
}

/// Reads the instructions of a loop. `None` where they do something beside
/// the damage, and below revision 6.
pub(in crate::resolve) fn read(state: &GameState, effects: &'static [Effect]) -> Option<EachDeals> {
    // COMPAT(rules_revision 6): below it the objects dealt their damage one
    // after the other, each as an event of its own.
    if state.rules_revision < 6 {
        return None;
    }
    let (inner, second) = match effects {
        [Effect::WithSecondTarget(inner)] => (*inner, true),
        _ => (effects, false),
    };
    match inner {
        [
            deal @ (Effect::EventObjectDealsDamageEqualToPower { .. }
            | Effect::EventObjectDealsDamage { .. }
            | Effect::EventObjectDealsDamageEach { .. }),
        ] => Some(EachDeals {
            deal: *deal,
            second,
        }),
        _ => None,
    }
}

/// Every dealer still on the battlefield deals its damage, all at once. The
/// last of them stays the event's object, as a loop leaves it.
pub(in crate::resolve) fn deal(
    state: &mut GameState,
    res: &mut Resolution,
    each: EachDeals,
    dealers: &[DamageSourceRef],
) -> Option<Pending> {
    let tail = res.effects.len().saturating_sub(res.pc + 1);
    if each.second {
        enter_target_group(res, tail, ActiveTargetGroup::Second);
    }
    let mut list: Vec<Assignment> = Vec::new();
    for &dealer in dealers {
        let Some((controller, power)) = state
            .object(dealer.object)
            .filter(|o| o.zone == crate::zone::Zone::Battlefield && o.version == dealer.version)
            .map(|o| (o.controller, o.characteristics().power.unwrap_or(0)))
        else {
            continue;
        };
        res.event_object = Some(dealer.object);
        res.subject.set_event_identity(Some((dealer, power)));
        res.subject.set_event_player(Some(controller));
        list.extend(assignments(state, res, each.deal));
    }
    if each.second {
        leave_target_group(res, tail, ActiveTargetGroup::Second);
    }
    all_at_once(state, res, list)
}

/// One damage event of this resolution.
pub(super) fn all_at_once(
    state: &mut GameState,
    res: &mut Resolution,
    list: Vec<Assignment>,
) -> Option<Pending> {
    if list.is_empty() {
        return None;
    }
    let cause = batch57::cause(state, res);
    let mut work = DamageWork::new(state, list);
    if let Some(cause) = cause {
        work = work.with_cause(&cause);
    }
    finish_or_suspend(
        state,
        res,
        DamageResolution {
            work,
            after: AfterDamage::Done,
        },
    )
}
