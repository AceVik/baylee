//! The shares of an announced division (CR 601.2d) that still have a legal
//! target as it resolves, and the shields a divided prevention makes of them.
use super::origin;
use crate::choice::TargetRef;
use crate::event::DamageTarget;
use crate::prevention::{Shield, ShieldKind, Shielded};
use crate::resolve::Resolution;
use crate::state::GameState;

/// Each share whose target is still legal, in the order announced. What an
/// illegal target was given is not given to another (CR 608.2b).
pub(super) fn shares(state: &GameState, res: &Resolution) -> Vec<(DamageTarget, u32)> {
    let announced = state
        .divided
        .iter()
        .find(|(id, _)| *id == res.on_stack)
        .map_or(&[][..], |(_, shares)| shares.as_slice());
    announced
        .iter()
        .filter_map(|(target, n)| {
            let target = match *target {
                TargetRef::Object(reference)
                    if res.targets.contains(&reference.object)
                        && state.source_identity(reference.object) == Some(reference) =>
                {
                    DamageTarget::Object(reference.object)
                }
                TargetRef::Player(player) if res.target_players.contains(player) => {
                    DamageTarget::Player(player)
                }
                _ => return None,
            };
            Some((target, *n))
        })
        .collect()
}

/// "Prevent the next 5 damage that would be dealt this turn to any number of
/// targets, divided as you choose": one shield for each share (CR 615.7).
pub(super) fn shield(state: &mut GameState, res: &Resolution) {
    for (target, share) in shares(state, res) {
        let protects = match target {
            DamageTarget::Player(player) => Shielded::Player(player),
            DamageTarget::Object(id) => match state.object(id) {
                Some(object) => Shielded::Object(id, object.version),
                None => continue,
            },
        };
        let origin = origin(state, res);
        state.shields.push_from(
            Shield {
                protects,
                kind: ShieldKind::Next(share),
                controller: res.controller,
            },
            Some(origin),
        );
    }
}
