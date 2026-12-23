//! A triggered ability that chooses several of its modes (CR 603.3c, 700.2).
//!
//! What such an ability has chosen is a set of modes, bit `i` for mode `i`,
//! kept where one mode's index is kept otherwise: on the queued trigger
//! (`PendingTrigger::chosen_mode`) and, once it is on the stack, in
//! `GameObject::modes`, as a spell that chooses several keeps it. Its first,
//! second and third target clauses are those of the chosen modes in the
//! order they are printed (CR 700.2c). There are never more than those
//! three: the card reader and a lint of the pool refuse such an ability.

use baylee_cards_dsl::{AbilityDef, SpellMode, TargetConstraint, TargetReq, TriggerModes};
use smallvec::SmallVec;

/// The target clauses of the modes in `set`, in printed order: the mode each
/// belongs to, whether it is that mode's second one, and the requirement.
pub(crate) fn clauses(
    (modes, choose): (&'static [SpellMode], &TriggerModes),
    set: u8,
) -> SmallVec<[(usize, bool, TargetReq); 4]> {
    let mut clauses: SmallVec<[(usize, bool, TargetReq); 4]> =
        crate::casting::chosen_modes(modes, set)
            .flat_map(|(index, mode)| {
                let first = mode.targets.map(|req| (index, false, req));
                let second = mode.second_targets.map(|req| (index, true, req));
                first.into_iter().chain(second)
            })
            .collect();
    debug_assert!(clauses.len() <= 3, "three instances of \"target\" at most");
    if choose.different_players {
        for (_, _, req) in clauses.iter_mut().skip(1) {
            *req = req.with_constraint(TargetConstraint::DistinctFromPriorTargetGroups);
        }
    }
    clauses
}

/// The `nth` instance of the word "target" of an ability that chose `set`.
pub(crate) fn clause(
    several: (&'static [SpellMode], &TriggerModes),
    set: Option<u8>,
    nth: usize,
) -> Option<TargetReq> {
    clauses(several, set?).get(nth).map(|(_, _, req)| *req)
}

/// The mode the `nth` target clause belongs to and whether it is that mode's
/// second one, for an ability that chose several; `None` for every other.
pub(crate) fn mode_asking(
    ability: &AbilityDef,
    set: Option<u8>,
    nth: usize,
) -> Option<(usize, bool)> {
    clauses(ability.several_trigger_modes()?, set?)
        .get(nth)
        .map(|(mode, second, _)| (*mode, *second))
}
