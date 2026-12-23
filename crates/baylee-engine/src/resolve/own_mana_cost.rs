//! "… unless you pay its mana cost" ([`Effect::PlayerMayPayItsManaCostOr`]).

use super::{Effect, GameState, Pending, PlayerRel, Resolution, run_nested};

/// Asks for the mana cost the source has now, or does `effect` where there is
/// none to pay: a land, a token that is no copy, a source that has left.
pub(super) fn offer(
    state: &mut GameState,
    res: &mut Resolution,
    player: PlayerRel,
    effect: &'static Effect,
) -> Option<Pending> {
    let cost = state
        .object(res.source)
        .filter(|object| object.zone == crate::zone::Zone::Battlefield)
        // An {X} on the battlefield is 0 (CR 107.3g).
        .map(|object| object.characteristics().mana_cost)
        .filter(|cost| *cost != baylee_core::mana::ManaCost::ZERO)
        .map(|cost| cost.with_x(0));
    match cost {
        // An unpayable cost can't be paid (CR 118.6).
        None => run_nested(state, res, std::slice::from_ref(effect)),
        Some(cost) => super::choices::exec_choice(
            state,
            res,
            Effect::PlayerMayPayManaOr {
                player,
                cost,
                effect,
            },
        ),
    }
}
