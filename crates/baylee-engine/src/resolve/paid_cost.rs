//! What was given up to pay for a spell or ability, remembered for its
//! instructions (`Effect::RememberCost`, CR 608.2h).

use super::remembered::{RememberedLki, RememberedObject};
use super::{Effect, Pending, Resolution};
use crate::state::GameState;
use baylee_core::ids::DamageSourceRef;

pub(super) fn remember(
    state: &mut GameState,
    res: &mut Resolution,
    then: &'static [Effect],
    op: Effect,
) -> Option<Pending> {
    state.refresh_characteristics();
    super::remembered::remember_while(state, res, then, op, |state, res| given_up(state, res))
}

/// Each object sacrificed, exiled or discarded for the cost, in the order it
/// was paid, as it existed just before.
fn given_up(state: &GameState, res: &Resolution) -> Vec<RememberedObject> {
    let Some(paid) = state
        .object(res.on_stack)
        .and_then(|object| object.paid.as_deref())
    else {
        return Vec::new();
    };
    let one = paid
        .sacrificed
        .map(|(object, version)| DamageSourceRef { object, version });
    // A sacrifice of any number wrote down the card in the graveyard, one
    // move after the permanent it was.
    let many = paid
        .sacrificed_many
        .iter()
        .map(|&(object, version, _)| DamageSourceRef {
            object,
            version: version.wrapping_sub(1),
        });
    one.into_iter()
        .chain(many)
        .chain(paid.discarded.iter().copied())
        .filter_map(|reference| {
            let object = state.source_object(reference)?;
            Some(RememberedObject {
                reference,
                lki: RememberedLki::from_object(state, object),
            })
        })
        .collect()
}
