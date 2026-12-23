//! What a creature is worth that is tapped for a station ability
//! (CR 702.184a), read off the static abilities on the table (CR 702.184c).

use crate::HeuristicAgent;
use baylee_cards_dsl::{AbilityDef, Effect, Modifier, StaticRule, TapPower, TapUse, ZoneRef};
use baylee_core::generated::subtypes::artifact::SPACECRAFT;
use baylee_core::ids::ObjectId;
use baylee_core::types::TypeSet;
use baylee_engine::engine::DecisionContext;
use baylee_view::{ObjectStatus, PlayerView, PublicObject};

/// The static abilities printed on the permanents of the table, each with the
/// permanent it is on.
pub(crate) fn rules_on_table(
    view: &PlayerView,
) -> impl Iterator<Item = (&PublicObject, &'static baylee_cards_dsl::StaticAbility)> {
    view.battlefield.iter().flat_map(|permanent| {
        permanent
            .card
            .and_then(|card| {
                let def = baylee_cards::by_index(card.index)?;
                Some(def.abilities_for_face(usize::from(card.face)))
            })
            .into_iter()
            .flatten()
            .filter_map(move |ability| match ability {
                AbilityDef::Static(rule) => Some((permanent, rule)),
                _ => None,
            })
    })
}

impl HeuristicAgent {
    /// What `creature` counts for when it is tapped to station `station`, which
    /// can be a negative number.
    pub(crate) fn station_power(
        &self,
        view: &PlayerView,
        creature: &PublicObject,
        station: Option<ObjectId>,
    ) -> i64 {
        let power = i64::from(creature.power.unwrap_or(0));
        let toughness = i64::from(creature.toughness.unwrap_or(0));
        let spacecraft = station
            .and_then(|id| view.object(id))
            .is_some_and(|o| o.subtypes.contains(SPACECRAFT));
        let (mut times, mut more) = (1, 0);
        for (source, ability) in rules_on_table(view) {
            let Modifier::Rule(StaticRule::TapsWithPower { uses, value }) = ability.modifier else {
                continue;
            };
            let said = uses.iter().any(|&said| {
                said == TapUse::Station || (said == TapUse::StationSpacecraft && spacecraft)
            });
            let named = || {
                self.filter_matches(
                    &ability.filter,
                    view,
                    creature,
                    ZoneRef::Battlefield,
                    Some(source.id),
                )
            };
            if !said || named() != Some(true) {
                continue;
            }
            match value {
                TapPower::Toughness => return toughness,
                TapPower::ToughnessIfGreater if toughness > power => return toughness,
                TapPower::ToughnessIfGreater => {}
                TapPower::More(by) => more += i64::from(by),
                TapPower::Times(by) => times *= i64::from(by),
            }
        }
        power * times + more
    }

    /// The most counters one of the seat's untapped creatures puts on `station`.
    pub(crate) fn best_station_power(&self, view: &PlayerView, station: &PublicObject) -> i64 {
        view.battlefield
            .iter()
            .filter(|o| {
                o.id != station.id
                    && o.controller == view.seat
                    && o.types.contains(TypeSet::CREATURE)
                    && !o.status.contains(ObjectStatus::TAPPED)
            })
            .map(|o| self.station_power(view, o, Some(station.id)).max(0))
            .max()
            .unwrap_or(0)
    }

    /// The creature to tap whose power the ability counts: the one that counts
    /// for the most, and of equals the one that is of least use otherwise.
    pub(crate) fn tapped_power_choice(
        &self,
        view: &PlayerView,
        options: &[ObjectId],
        context: &DecisionContext<'_>,
    ) -> Option<ObjectId> {
        let station = context
            .effects
            .iter()
            .any(|effect| matches!(effect, Effect::AddCounter { .. }));
        options
            .iter()
            .filter_map(|&id| view.object(id))
            .max_by_key(|o| {
                let power = if station {
                    self.station_power(view, o, context.source)
                } else {
                    i64::from(o.power.unwrap_or(0))
                };
                (power, o.summoning_sick, std::cmp::Reverse(o.mana_value))
            })
            .map(|o| o.id)
    }
}
