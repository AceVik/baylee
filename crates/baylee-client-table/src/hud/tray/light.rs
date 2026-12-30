//! Which rows the seat could play, and the light round their pictures.

#[allow(clippy::wildcard_imports)] // the dialog's own vocabulary
use super::*;

/// Every card in a graveyard, an exile pile or a command zone, or shown from
/// outside the game, that this seat is offered, and by whom —
/// [`crate::Duel::reach_of`], the predicate the table lights the same cards
/// by, so a card cannot be lit on the felt and dark in the sheet.
pub(super) fn pile_reach(duel: &crate::Duel) -> Vec<(ObjectId, crate::Reach)> {
    let Some(view) = duel.view.as_ref() else {
        return Vec::new();
    };
    view.graveyards
        .iter()
        .chain(&view.exile)
        .chain(&view.command)
        .chain(core::iter::once(&view.looking_at))
        .flatten()
        .filter_map(|o| duel.reach_of(o.id).map(|reach| (o.id, reach)))
        .collect()
}

/// Lights a row's picture the way the hand lights a card
/// (`hud::hand`'s halo): gold for the engine's yes, indigo for this
/// client's offer to tap lands first (#242), candlelight for a card the
/// spell being cast could target at the X on the dial.
///
/// On the picture and not the row, because the row's own ground already
/// carries the answer being built, and a card's edge is where the hand
/// taught a player to read these two lights.
pub(super) fn light_thumb(commands: &mut Commands, thumb: Entity, reach: Option<crate::Reach>) {
    let halo = match reach {
        Some(crate::Reach::Offered) => super::hand::halo(palette::ACTIVE, 1.0),
        Some(crate::Reach::Taps) => super::hand::halo(palette::REACHABLE, 0.88),
        // The weight a stack row's choosable picture wears (`stack::Picks`).
        Some(crate::Reach::AtThisX) => super::hand::halo(palette::CANDLE, 0.70),
        None => return,
    };
    commands.entity(thumb).insert(halo);
}

/// What [`pile_reach`] says about one row.
pub(super) fn reach_in(lit: &[(ObjectId, crate::Reach)], object: ObjectId) -> Option<crate::Reach> {
    lit.iter()
        .find_map(|(id, reach)| (*id == object).then_some(*reach))
}
