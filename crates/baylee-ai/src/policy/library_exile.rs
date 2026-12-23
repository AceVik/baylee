//! A private exile choice keeps a card the permission will actually allow.
use super::{DecisionContext, Effect, HeuristicAgent, ObjectId, PlayerView, TypeSet};
use baylee_cards_dsl::{ExilePermission, PeekPickDest};

pub(super) fn choose(
    agent: &HeuristicAgent,
    view: &PlayerView,
    options: &[ObjectId],
    context: &DecisionContext<'_>,
) -> Option<Vec<ObjectId>> {
    if !agent
        .profile
        .plays(crate::AIProfile::TOKEN_AND_EXILE_CHOICES)
    {
        return None;
    }
    let [Effect::LookAtTopExileFaceDown { cast_types, .. }] = context.effects else {
        return None;
    };
    // Do not reinterpret another question merely because it shares the source.
    if !options
        .iter()
        .all(|id| view.looking_at.iter().any(|o| o.id == *id))
    {
        return None;
    }
    let castable = |id: &ObjectId| {
        view.object(*id)
            .and_then(|object| object.card)
            .and_then(|card| baylee_cards::by_index(card.index))
            .is_some_and(|card| {
                card.faces.iter().any(|face| {
                    face.castable_from_hand
                        && !face.types.contains(TypeSet::LAND)
                        && face.types.intersects(*cast_types)
                })
            })
    };
    let value = HeuristicAgent::card_value(view);
    let card = options.iter().copied().max_by_key(|id| {
        (
            castable(id),
            if agent.profile.card_skill() >= 2 {
                value(id)
            } else {
                0
            },
            std::cmp::Reverse(*id),
        )
    })?;
    Some(vec![card])
}

/// What a permission granted after the pick lets a player do with the card.
fn granted(effects: &[Effect]) -> Option<ExilePermission> {
    effects.iter().find_map(|effect| match effect {
        Effect::GrantRememberedExilePermission { permission, .. } => Some(*permission),
        Effect::CaptureAffected { then, .. } => granted(then),
        _ => None,
    })
}

/// Cards exiled from the top of a library to be played later: the best
/// ones the permission lets this seat play, whoever owns them.
/// "You may exile" takes nothing that could never be played.
pub(super) fn take_to_play(
    view: &PlayerView,
    options: &[ObjectId],
    min: u8,
    max: u8,
    context: &DecisionContext<'_>,
) -> Option<Vec<ObjectId>> {
    let (
        Effect::PeekAndReveal {
            picked: PeekPickDest::Exile | PeekPickDest::ExileFaceDown { .. },
            ..
        },
        after,
    ) = context.effects.split_first()?
    else {
        return None;
    };
    let permission = granted(after)?;
    let playable = |id: &ObjectId| {
        view.object(*id)
            .and_then(|object| object.card)
            .and_then(|card| baylee_cards::by_index(card.index))
            .is_some_and(|card| {
                card.faces.iter().any(|face| {
                    if face.types.contains(TypeSet::LAND) {
                        return !permission.cast_only;
                    }
                    face.castable_from_hand
                        && permission
                            .spell_types
                            .is_none_or(|allowed| face.types.intersects(allowed))
                })
            })
    };
    let value = HeuristicAgent::card_value(view);
    let mut ranked = options.to_vec();
    // What it can pay for soonest, and of those the dearest.
    let dear = |id: &ObjectId| view.object(*id).map_or(0, |object| object.mana_value);
    ranked.sort_by_cached_key(|id| (!playable(id), std::cmp::Reverse((value(id), dear(id))), *id));
    let wanted = ranked.iter().filter(|id| playable(id)).count();
    ranked.truncate(wanted.clamp(usize::from(min), usize::from(max)));
    Some(ranked)
}
