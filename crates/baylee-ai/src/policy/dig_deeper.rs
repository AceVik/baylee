//! "You may pay 1 life, put those cards on the bottom of your library …, then
//! look at the top five cards": how long this seat goes on looking.
use super::{DecisionContext, Effect, HeuristicAgent, PlayerView};
use baylee_core::ids::PlayerId;

/// The life this seat keeps, whatever it is looking for.
const KEPT: i64 = 10;

/// What a card is worth that ends the search: a land this seat still needs, or
/// a spell it can cast about now (`HeuristicAgent::card_value_to`).
const ENOUGH: i64 = 650;

/// Life is paid while nothing in view is worth keeping on top and enough of it
/// is left. The offer comes once more after each payment, so the ordinary "can
/// afford it" would pay down to the last point it spends.
pub(crate) fn pays(
    view: &PlayerView,
    player: PlayerId,
    price: u32,
    context: &DecisionContext<'_>,
) -> Option<bool> {
    let Effect::PlayerMayPayLifeThen {
        effects: [Effect::TopToBottomInAnyOrder { .. }, ..],
        ..
    } = context.effects.first()?
    else {
        return None;
    };
    let life = view.seat(player).map_or(0, |seat| i64::from(seat.life));
    let value = HeuristicAgent::card_value_to(view, player);
    let best = view.looking_at.iter().map(|card| value(&card.id)).max();
    Some(life - i64::from(price) >= KEPT && best.is_some_and(|best| best < ENOUGH))
}
