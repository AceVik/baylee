//! Lane "targets", December 2026: what a spell or an ability on the stack
//! targets, asked of the spell ("target spell that targets a creature").

use super::{Filter, GameObject, GameState, PlayerId, RuleContext};
use crate::zone::Zone;
use baylee_cards_dsl::PlayerRel;

/// Whether a target of `spell` is a player who is `who` to `you` (CR 115.1).
pub(super) fn targets_player(
    state: &GameState,
    spell: &GameObject,
    you: PlayerId,
    context: RuleContext,
    who: PlayerRel,
) -> bool {
    super::players_for_source(who, state, you, Some(context.source)).is_some_and(|wanted| {
        super::first_target_players(spell)
            .iter()
            .chain(spell.second_target_players().iter())
            .chain((spell.extra_target_instances().iter()).flat_map(|group| group.players.iter()))
            .any(|player| wanted.contains(&player))
    })
}

/// Whether a target of `spell` is a permanent, still the one it was chosen
/// as, that the filter names. A card in another zone is none (CR 110.1), and
/// one that has left and returned is another object (CR 400.7).
pub(super) fn targets_permanent(
    state: &GameState,
    spell: &GameObject,
    you: PlayerId,
    context: RuleContext,
    filter: &'static Filter,
) -> bool {
    // A spell still being announced is measured before its references are kept.
    let announced = state
        .object(spell.id)
        .is_some_and(|live| live.zone != Zone::Stack);
    (spell.targets.iter())
        .chain(spell.second_targets())
        .chain((spell.extra_target_instances().iter()).flat_map(|group| group.targets.iter()))
        .any(|&id| {
            state.object(id).is_some_and(|target| {
                target.zone == Zone::Battlefield
                    && super::matches_with_context(filter, state, target, you, context)
            }) && (announced || state.targets_current_object(spell.id, id))
        })
}
