//! Emblems (CR 114).

use super::Resolution;
use crate::object::ObjectKind;
use crate::state::GameState;
use crate::zone::ZoneLocation;
use baylee_cards_dsl::AbilityDef;
use baylee_core::ids::PlayerId;

/// Puts an emblem with `abilities` into the command zone for `owner`, who
/// owns and controls it (CR 114.2).
pub(super) fn create_emblem(
    state: &mut GameState,
    res: &Resolution,
    owner: PlayerId,
    abilities: &'static [AbilityDef],
) {
    let name = match state.object(res.source) {
        Some(o) => o.base.name,
        None => state.names.intern("emblem"),
    };
    let id = state.create_bare(
        owner,
        ObjectKind::Emblem,
        name,
        ZoneLocation::Command(owner),
    );
    // COMPAT(rules_revision 9): older emblems lost the type chosen
    // by the ability creating them. The emblem owns the choice.
    let chosen = (state.rules_revision >= 9)
        .then_some(res.subject.chosen_subtype)
        .flatten();
    if let Some(obj) = state.object_mut(id) {
        obj.chosen_subtype = chosen;
        // No card prints an emblem's list.
        obj.take_abilities(crate::object::AbilityList {
            acquisition: 0,
            token: None,
            abilities: abilities.into(),
            printed: None,
        });
    }
}
