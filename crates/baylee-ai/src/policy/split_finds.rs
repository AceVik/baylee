//! "Target opponent chooses one of those cards": what this seat leaves to
//! the player who searched for them.
use super::{DecisionContext, Effect, HeuristicAgent, ObjectId, PlayerView};
use baylee_cards_dsl::{ChooseMove, ChooseZone};

/// What a card is worth to its owner where it goes, by order alone.
const fn kept(place: ChooseMove) -> u8 {
    match place {
        ChooseMove::Battlefield { .. } => 3,
        ChooseMove::Hand => 2,
        ChooseMove::Graveyard => 1,
        _ => 0,
    }
}

/// The least of the cards where a chosen one is better off than the others,
/// and the best of them where it is worse off.
pub(super) fn choose(
    view: &PlayerView,
    options: &[ObjectId],
    min: u8,
    max: u8,
    context: &DecisionContext<'_>,
) -> Option<Vec<ObjectId>> {
    // The resolving spell or ability is still on the stack, and who controls
    // it searched.
    let searcher = context
        .source
        .and_then(|source| view.object(source))
        .map(|object| object.controller)
        .filter(|&searcher| searcher != view.seat)?;
    let Effect::ChooseCardEx {
        zone: ChooseZone::Remembered,
        movement,
        not_chosen_movement,
        ..
    } = context.effects.first()?
    else {
        return None;
    };
    // Cards still in their library are looked at and are no objects of the
    // view.
    let theirs = |id: &ObjectId| {
        view.object(*id)
            .is_none_or(|object| object.owner == searcher)
    };
    if !options.iter().all(theirs) {
        return None;
    }
    let value = HeuristicAgent::card_value_to(view, searcher);
    let mut ranked = options.to_vec();
    let number = match kept(*movement).cmp(&kept(*not_chosen_movement)) {
        std::cmp::Ordering::Equal => return None,
        std::cmp::Ordering::Greater => {
            ranked.sort_by_cached_key(|id| (value(id), *id));
            min
        }
        std::cmp::Ordering::Less => {
            ranked.sort_by_cached_key(|id| (std::cmp::Reverse(value(id)), *id));
            max
        }
    };
    ranked.truncate(usize::from(number));
    Some(ranked)
}
