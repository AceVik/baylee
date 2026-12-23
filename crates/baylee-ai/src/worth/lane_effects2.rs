//! What lane "effects2" adds to the measure of an effect.

use baylee_cards_dsl::{AbilityDef, Filter, ZoneRef};
use baylee_view::{PermanentMark, PlayerView, PublicObject};

use super::Origin;
use crate::{AIProfile, HeuristicAgent};

impl HeuristicAgent {
    /// Whether `object` carries `mark`; `None` to a generation before
    /// [`AIProfile::PERMANENT_MARKS`], which does not read them.
    pub(crate) fn mark(&self, object: &PublicObject, mark: PermanentMark) -> Option<bool> {
        self.profile
            .plays(AIProfile::PERMANENT_MARKS)
            .then(|| object.marks.has(mark))
    }

    /// Whether the permanent an ability comes from carries `mark` already, so
    /// that giving it again does nothing.
    pub(super) fn carries(&self, origin: Origin<'_>, mark: PermanentMark) -> bool {
        origin.object.and_then(|source| self.mark(source, mark)) == Some(true)
    }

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
