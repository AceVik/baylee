//! What lane "effects2" adds to the measure of an effect.

use baylee_cards_dsl::{AbilityDef, Filter, ZoneRef};
use baylee_view::PlayerView;

use super::Origin;
use crate::HeuristicAgent;

impl HeuristicAgent {
    /// "Each creature you control becomes prepared": one spell more for each
    /// of them that has one and is not prepared yet, and one for an opponent
    /// where it is theirs.
    pub(super) fn prepare_worth(
        &self,
        view: &PlayerView,
        filter: &Filter,
        origin: Origin<'_>,
    ) -> i64 {
        view.battlefield
            .iter()
            .filter(|o| o.prepared_spell.is_none())
            .filter(|o| {
                o.card
                    .and_then(|card| baylee_cards::by_index(card.index))
                    .is_some_and(|def| {
                        def.abilities
                            .iter()
                            .any(|ability| matches!(ability, AbilityDef::Prepared { .. }))
                    })
            })
            .filter(|o| {
                self.filter_matches(filter, view, o, ZoneRef::Battlefield, Some(origin.id))
                    == Some(true)
            })
            .map(|o| {
                if self.hostile(o.controller, view.seat) {
                    -200
                } else {
                    200
                }
            })
            .sum()
    }
}
