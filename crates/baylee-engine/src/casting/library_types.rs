//! A restriction on the proposed spell, including the face being cast.
use crate::{object::GameObject, state::GameState, zone::ZoneLocation};

pub(super) fn forbids(state: &GameState, spell: &GameObject) -> bool {
    let types = spell.characteristics().types;
    state.players.iter().any(|p| {
        !state.has_left(p.id)
            && state
                .zones
                .list(ZoneLocation::Library(p.id))
                .last()
                .and_then(|&id| state.object(id))
                .is_some_and(|top| types.intersects(top.characteristics().types))
    })
}
