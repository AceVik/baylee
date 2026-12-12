//! What the engine says a card costs now, as the demand the static function
//! reads: one reader for the labeler and the runtime.
use baylee_core::ids::ObjectId;
use baylee_core::mana::ManaCost;
use baylee_engine::choice::{CastModeKind, LegalActions, Spend};
use baylee_view::{HandObject, PlayerView};

use super::payable::DemandSpec;

/// The price of casting `hand` as it is, `{X}` at one, and whether it has an `{X}`.
#[must_use]
pub fn price_of(
    view: &PlayerView,
    legal: &LegalActions,
    hand: &HandObject,
) -> Option<(ManaCost, bool)> {
    price_at(view, legal, hand, None)
}

/// The price of casting `hand` as it is, `{X}` at `x` (one by default).
#[must_use]
pub fn price_at(
    view: &PlayerView,
    legal: &LegalActions,
    hand: &HandObject,
    x: Option<u32>,
) -> Option<(ManaCost, bool)> {
    let def = baylee_cards::by_index(hand.card.index)?;
    let face = def.faces.get(usize::from(hand.card.face))?;
    let printed = face.mana_cost;
    let variable = printed.has_variable();
    let printed = printed.with_x(x.unwrap_or_else(|| u32::from(variable)));
    Some((
        crate::spell_price(
            view,
            hand.id,
            Some(hand.card),
            legal,
            CastModeKind::Normal,
            printed,
        ),
        variable,
    ))
}

/// What the engine says about the card `id` of the hand, as a demand.
#[must_use]
pub fn card_spec(view: &PlayerView, legal: &LegalActions, id: ObjectId) -> DemandSpec {
    let hand = view.hand.iter().find(|hand| hand.id == id);
    let price = |x: Option<u32>| {
        hand.and_then(|hand| price_at(view, legal, hand, x))
            .map_or(ManaCost::ZERO, |(cost, _)| cost)
    };
    let ways: Vec<_> = legal
        .cast_ways
        .iter()
        .filter(|(of, way)| *of == id && way.kind != CastModeKind::Normal)
        .collect();
    let alternatives = hand.map_or_else(Vec::new, |hand| {
        ways.iter()
            .map(|(_, way)| {
                crate::spell_price(
                    view,
                    hand.id,
                    Some(hand.card),
                    legal,
                    way.kind,
                    way.cost.with_x(0),
                )
            })
            .collect()
    });
    DemandSpec {
        cost: price(None),
        cost_x0: price(Some(0)),
        own: None,
        spend: Some(Spend::cast(id, CastModeKind::Normal)),
        alternatives,
        // A spree card needs a mode: its printed price alone is no cast.
        only_alternatives: ways
            .iter()
            .any(|(_, way)| matches!(way.kind, CastModeKind::Modes(_))),
    }
}
