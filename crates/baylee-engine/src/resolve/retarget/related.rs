//! New targets for a group whose targets stand in a relation
//! ([`TargetConstraint::Related`]): the group they will be is judged as a
//! whole, and never a new target against one that is being replaced.
//!
//! [`TargetConstraint::Related`]: baylee_cards_dsl::TargetConstraint::Related
use super::{Aim, Retarget};
use crate::eval::{self, related};
use crate::{object::GameObject, state::GameState};
use baylee_cards_dsl::TargetRelation;

/// Whether the group `candidate` joins can still be completed.
pub(super) fn can_finish(
    state: &GameState,
    obj: &GameObject,
    retarget: &Retarget,
    candidate: Aim,
) -> bool {
    let slot = retarget.now.len();
    let group = retarget.was[slot].0;
    let Some((req, relation)) = super::requirement(obj, group)
        .and_then(|req| related::relation(req).map(|relation| (req, relation)))
    else {
        return true;
    };
    let of_group = |range: std::ops::Range<usize>| {
        range
            .filter(|at| retarget.was[*at].0 == group)
            .collect::<Vec<_>>()
    };
    let mut changed = candidate != retarget.was[slot].1;
    let mut chosen: Vec<Aim> = Vec::new();
    for at in of_group(0..slot) {
        let new = retarget.now[at];
        changed |= new.is_some();
        chosen.push(new.unwrap_or(retarget.was[at].1));
    }
    chosen.push(candidate);
    let rest: Vec<Aim> = of_group(slot + 1..retarget.was.len())
        .into_iter()
        .map(|at| retarget.was[at].1)
        .collect();
    let options: Vec<Aim> = eval::stack_retarget_options(state, obj, &req.spec)
        .0
        .into_iter()
        .filter_map(|id| state.source_identity(id).map(Aim::Object))
        .collect();
    completes(state, relation, &options, &rest, &mut chosen, changed)
}

fn holds(state: &GameState, relation: TargetRelation, group: &[Aim]) -> bool {
    group
        .iter()
        .map(|aim| match aim {
            Aim::Object(reference) => {
                state.damage_source(reference.object, Some(reference.version))
            }
            Aim::Player(_) => None,
        })
        .collect::<Option<Vec<_>>>()
        .is_some_and(|objects| related::holds(relation, &objects))
}

/// Whether the slots after `chosen` (`rest` has their original targets) can
/// be filled. A group nothing has changed in stands as it is, although its
/// relation may no longer hold (CR 115.7d); a changed one must hold.
fn completes(
    state: &GameState,
    relation: TargetRelation,
    options: &[Aim],
    rest: &[Aim],
    chosen: &mut Vec<Aim>,
    changed: bool,
) -> bool {
    if changed && !holds(state, relation, chosen) {
        return false;
    }
    let Some((&original, rest)) = rest.split_first() else {
        return true;
    };
    std::iter::once(original)
        .chain(options.iter().copied().filter(|aim| *aim != original))
        .any(|next| {
            if chosen.contains(&next) {
                return false;
            }
            chosen.push(next);
            let ok = completes(
                state,
                relation,
                options,
                rest,
                chosen,
                changed || next != original,
            );
            chosen.pop();
            ok
        })
}
