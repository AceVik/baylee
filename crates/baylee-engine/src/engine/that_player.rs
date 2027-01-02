//! "Target creature that player controls", "target artifact card in that
//! player's graveyard": a second instance of "target" that names the player of
//! the first (CR 601.2c). The player is known once
//! the first has its answer, and the requirement is bound to them there, so
//! that the check at resolution (CR 608.2b) asks what the choice asked.

use crate::state::GameState;
use baylee_cards_dsl::{TargetReq, TargetSpec};
use baylee_core::ids::{ObjectId, PlayerId};

/// The player the first answer names: the player themselves, or whoever
/// controls the permanent (last known, if it has left since).
pub(super) fn named(
    state: &GameState,
    players: impl IntoIterator<Item = PlayerId>,
    objects: &[ObjectId],
) -> Option<PlayerId> {
    players.into_iter().next().or_else(|| {
        objects
            .first()
            .and_then(|id| state.object_or_departed(*id))
            .map(|object| object.controller)
    })
}

/// `spec` with "that player" read as `player`. With nobody named there is no
/// "that player" and nothing to offer: left unbound, it enumerates empty.
pub(super) fn bind(spec: TargetSpec, player: Option<PlayerId>) -> TargetSpec {
    match (spec, player) {
        (TargetSpec::ObjectOfFirstTargetsPlayer(filter), Some(player)) => {
            TargetSpec::ObjectControlledBy(filter, player)
        }
        (TargetSpec::CardInFirstTargetsGraveyard(filter), Some(player)) => {
            TargetSpec::CardInPlayersGraveyard(filter, player)
        }
        _ => spec,
    }
}

/// [`bind`] for a whole requirement.
pub(super) fn bind_requirement(
    state: &GameState,
    mut req: TargetReq,
    players: impl IntoIterator<Item = PlayerId>,
    objects: &[ObjectId],
) -> TargetReq {
    if matches!(
        req.spec,
        TargetSpec::ObjectOfFirstTargetsPlayer(_) | TargetSpec::CardInFirstTargetsGraveyard(_)
    ) {
        req.spec = bind(req.spec, named(state, players, objects));
    }
    req
}

/// Whether `first` is only worth naming where its player has what `second`
/// asks for. A graveyard named through a *player* is not looked into before the
/// player is chosen ("target player … up to three target cards from their
/// graveyard").
pub(crate) const fn first_needs_second(first: &TargetReq, second: &TargetReq) -> bool {
    second.min > 0
        && match second.spec {
            TargetSpec::ObjectOfFirstTargetsPlayer(_) => true,
            TargetSpec::CardInFirstTargetsGraveyard(_) => {
                matches!(first.spec, TargetSpec::Object(_))
            }
            _ => false,
        }
}

/// Keeps the first targets whose player has enough of what the `second`
/// instance names. `count` enumerates for one bound spec.
pub(crate) fn retain_with_enough(
    state: &GameState,
    second: Option<TargetReq>,
    options: &mut Vec<ObjectId>,
    players: &mut Vec<PlayerId>,
    count: impl Fn(&TargetSpec) -> usize,
) {
    let Some(req) = second.filter(|req| req.min > 0) else {
        return;
    };
    let of_players = match req.spec {
        TargetSpec::ObjectOfFirstTargetsPlayer(_) => true,
        TargetSpec::CardInFirstTargetsGraveyard(_) => false,
        _ => return,
    };
    let enough = |player| count(&bind(req.spec, Some(player))) >= usize::from(req.min);
    options.retain(|id| state.object(*id).is_some_and(|o| enough(o.controller)));
    if of_players {
        players.retain(|player| enough(*player));
    }
}
