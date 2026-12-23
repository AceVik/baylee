//! A choice of cards held to a total, and one made over another player's
//! cards ([`Effect::ChooseWith`]).
use super::{DecisionContext, Effect, HeuristicAgent, ObjectId, PlayerView, face, identity};
use baylee_cards_dsl::{PeekPickDest, PeekRestDest};
use baylee_engine::choice::CardTotal;

/// What a card is good for once it is in play, by order alone: the bigger
/// spell first, and two cards before one.
fn worth(view: &PlayerView, id: ObjectId) -> u32 {
    identity(view, id)
        .and_then(face)
        .map_or(1, |face| face.mana_cost.cmc() * 10 + 5)
}

/// Cards and what they are worth together.
type Hand = Option<(u32, Vec<ObjectId>)>;

/// The cards that make the most of "with total mana value N or less": the
/// best sum of worth that keeps the total. `None` where the question has no
/// upper bound alone.
pub(crate) fn within_total(
    view: &PlayerView,
    options: &[ObjectId],
    min: u8,
    max: u8,
    total: &CardTotal,
) -> Option<Vec<ObjectId>> {
    let (None, Some(most)) = (total.at_least, total.at_most) else {
        return None;
    };
    // Above what all of them weigh, every card fits.
    let all: usize = total
        .weights
        .iter()
        .filter_map(|weight| usize::try_from(*weight).ok())
        .sum();
    let most = usize::try_from(most).ok()?.min(all);
    let count = usize::from(max).min(options.len());
    // `best[n][w]`: the most worth of `n` cards that weigh `w` together.
    let mut best: Vec<Vec<Hand>> = vec![vec![None; most + 1]; count + 1];
    best[0][0] = Some((0, Vec::new()));
    for (&id, &weight) in options.iter().zip(&total.weights) {
        let weight = usize::try_from(weight.max(0)).ok()?;
        let gain = worth(view, id);
        for n in (0..count).rev() {
            for sum in (0..=most.saturating_sub(weight)).rev() {
                if sum + weight > most {
                    continue;
                }
                let Some((have, cards)) = best[n][sum].clone() else {
                    continue;
                };
                let place = &mut best[n + 1][sum + weight];
                if place.as_ref().is_none_or(|(old, _)| have + gain > *old) {
                    let mut cards = cards;
                    cards.push(id);
                    *place = Some((have + gain, cards));
                }
            }
        }
    }
    let mut chosen: Hand = None;
    for row in best.into_iter().skip(usize::from(min)) {
        for (value, cards) in row.into_iter().flatten() {
            if chosen.as_ref().is_none_or(|(old, _)| value > *old) {
                chosen = Some((value, cards));
            }
        }
    }
    chosen
        .map(|(_, cards)| cards)
        .filter(|cards| total.fault(options, cards).is_none())
}

/// "An opponent chooses one of them": the least of the cards where the one
/// chosen is good for whoever revealed them, and the best where it is lost to
/// them.
pub(super) fn of_another(
    view: &PlayerView,
    options: &[ObjectId],
    min: u8,
    max: u8,
    context: &DecisionContext<'_>,
) -> Option<Vec<ObjectId>> {
    let owner = context.actor.filter(|actor| *actor != view.seat)?;
    let Effect::ChooseWith {
        by,
        most: None,
        effect:
            Effect::PeekAndReveal {
                library,
                picked,
                rest,
                ..
            },
        ..
    } = context.effects.first()?
    else {
        return None;
    };
    // My own cards, looked at for somebody else's effect: the best stays.
    let mine = library == by;
    let good_for_them = !mine
        && match picked {
            PeekPickDest::Battlefield { .. } | PeekPickDest::StayOnTop => true,
            PeekPickDest::Hand => !matches!(rest, PeekRestDest::Hand),
            _ => false,
        };
    let value = HeuristicAgent::card_value_to(view, if mine { view.seat } else { owner });
    let mut ranked = options.to_vec();
    let number = if good_for_them {
        ranked.sort_by_cached_key(|id| (worth(view, *id), value(id), *id));
        min
    } else {
        ranked.sort_by_cached_key(|id| (std::cmp::Reverse(value(id)), *id));
        max
    };
    ranked.truncate(usize::from(number));
    Some(ranked)
}
