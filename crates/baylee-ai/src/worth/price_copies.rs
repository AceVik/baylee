//! [`PlaySource::ExiledForCost`]: copies, cast for nothing, of the cards that
//! paid for the ability.
//!
//! A card in hand is worth less the further its cost is from the lands; a copy
//! cast for nothing is worth more the more its card costs. So the price is
//! paid with the dearest cards, and the dearest copies are cast.

use baylee_cards_dsl::{Effect, PlayCount, PlaySource};
use baylee_core::ids::ObjectId;
use baylee_core::types::TypeSet;
use baylee_view::PlayerView;

/// Whether `effects` cast what their price exiled.
pub(crate) fn cast_free(effects: &[Effect]) -> bool {
    effects.iter().any(|effect| {
        matches!(
            effect,
            Effect::Play {
                source: PlaySource::ExiledForCost,
                ..
            }
        )
    })
}

pub(crate) fn dearest_first(view: &PlayerView, cards: &mut [ObjectId]) {
    cards.sort_by_key(|id| {
        let cost = crate::policy::identity(view, *id)
            .and_then(crate::policy::face)
            .map_or(0, |face| face.mana_cost.cmc());
        (std::cmp::Reverse(cost), *id)
    });
}

/// The dearest cards in this seat's graveyard, as many as may be cast. The
/// effect does not say which of them the price takes, so another card there
/// may be counted for one of them.
pub(super) fn worth(view: &PlayerView, count: PlayCount) -> i64 {
    let most = match count {
        // Of each owner one, and the graveyard read here is one of them.
        PlayCount::One | PlayCount::OneOfEachOwner => 1,
        PlayCount::UpTo(n) => usize::from(n),
        PlayCount::All => usize::MAX,
    };
    let mut costs: Vec<u32> = view
        .graveyards
        .get(usize::from(view.seat.get()))
        .into_iter()
        .flatten()
        .filter(|card| !card.types.contains(TypeSet::LAND))
        .map(|card| card.mana_value)
        .collect();
    costs.sort_unstable_by_key(|cost| std::cmp::Reverse(*cost));
    costs
        .into_iter()
        .take(most)
        .map(|cost| 140 + i64::from(cost) * 60)
        .sum()
}
