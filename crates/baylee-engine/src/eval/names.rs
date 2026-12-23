//! Matching a name chosen by the rules source.

use crate::state::GameState;
use crate::text_changes::RuleContext;
use baylee_core::ids::NameRef;

pub(super) fn named_by_source(state: &GameState, context: RuleContext, candidate: NameRef) -> bool {
    if let Some(name) = context.resolved_name {
        return name == candidate;
    }
    state
        .object(context.source)
        .and_then(chosen_name)
        .is_some_and(|name| name == candidate)
}

/// The name chosen for `source` since it acquired these rules, if any.
pub(crate) fn chosen_name(source: &crate::object::GameObject) -> Option<NameRef> {
    let current = source.rules_acquisition();
    source.riders.iter().find_map(|rider| match rider {
        crate::object::Rider::ChosenName {
            acquisition, name, ..
        } if *acquisition == current => Some(*name),
        _ => None,
    })
}
