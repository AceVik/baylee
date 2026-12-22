//! Exact mana-value targets are not monotone in X: more mana can remove
//! every legal target. Plan and announce the same visible payable value.
use super::{AbilityDef, CardIdentity, Filter, HeuristicAgent, ManaCost, ObjectId, PlayerView};
use baylee_cards_dsl::{TargetSpec, ZoneRef};
use baylee_core::ids::CardIndex;

/// Whether every object `filter` matches has mana value X. A conjunction
/// needs one such part; an alternative needs it in every branch ("artifact or
/// enchantment with mana value X", Molder), since a branch without it is
/// answered at any X.
fn exact(filter: &Filter) -> bool {
    match filter {
        Filter::CmcExactlyX => true,
        Filter::And(parts) => parts.iter().any(exact),
        Filter::Or(parts) => !parts.is_empty() && parts.iter().all(exact),
        _ => false,
    }
}

impl HeuristicAgent {
    pub(crate) fn exact_x_values(
        &self,
        view: &PlayerView,
        source: ObjectId,
        card: CardIndex,
        face: u8,
    ) -> Option<Vec<u32>> {
        let def = baylee_cards::by_index(card)?;
        let spells = self.profile.plays(crate::AIProfile::EXACT_SPELL_X);
        let (filter, zone) =
            def.abilities_for_face(usize::from(face))
                .iter()
                .find_map(|ability| {
                    let AbilityDef::Spell {
                        targets: Some(req), ..
                    } = ability
                    else {
                        return None;
                    };
                    let (filter, zone) = match req.spec {
                        TargetSpec::Object(filter) => (filter, ZoneRef::Battlefield),
                        // "Counter target spell with mana value X" (Spell Blast).
                        TargetSpec::Spell(filter) if spells => (filter, ZoneRef::Stack),
                        _ => return None,
                    };
                    (req.min == 1
                        && !req.count_is_x
                        && !req.count_is_times_kicked
                        && !req.distinct_mana_values
                        && exact(filter))
                    .then_some((filter, zone))
                })?;
        let candidates: Vec<&baylee_view::PublicObject> = if zone == ZoneRef::Stack {
            view.stack
                .iter()
                .filter(|object| {
                    object.id != source
                        && matches!(object.stack_item, Some(baylee_view::StackItem::Spell))
                })
                .collect()
        } else {
            view.battlefield
                .iter()
                .filter(|object| {
                    use baylee_cards_dsl::KeywordSet;
                    !object
                        .status
                        .contains(baylee_view::ObjectStatus::PHASED_OUT)
                        && object.keywords & KeywordSet::SHROUD.bits() == 0
                        && !(self.hostile(object.controller, view.seat)
                            && object.keywords & KeywordSet::HEXPROOF.bits() != 0)
                })
                .collect()
        };
        let mut values = candidates
            .into_iter()
            .filter(|object| self.exact_x_matches(filter, view, object, source, zone))
            .map(|object| object.mana_value)
            .collect::<Vec<_>>();
        values.sort_unstable();
        values.dedup();
        Some(values)
    }

    fn exact_x_matches(
        &self,
        filter: &Filter,
        view: &PlayerView,
        object: &baylee_view::PublicObject,
        source: ObjectId,
        zone: ZoneRef,
    ) -> bool {
        match filter {
            Filter::CmcExactlyX => true, // X is this object's public mana value.
            Filter::And(parts) => parts
                .iter()
                .all(|part| self.exact_x_matches(part, view, object, source, zone)),
            Filter::Or(parts) => parts
                .iter()
                .any(|part| self.exact_x_matches(part, view, object, source, zone)),
            _ => self.filter_matches(filter, view, object, zone, Some(source)) != Some(false),
        }
    }

    pub(super) fn exact_x_cost(
        &self,
        view: &PlayerView,
        source: ObjectId,
        card: CardIdentity,
        printed: &ManaCost,
        planned: ManaCost,
    ) -> Option<ManaCost> {
        if !printed.has_variable() {
            return Some(planned);
        }
        let Some(values) = self.exact_x_values(view, source, card.index, card.face) else {
            return Some(planned);
        };
        let base = printed.with_x(0).cmc();
        let per_x = printed.with_x(1).cmc().saturating_sub(base);
        if per_x == 0 {
            return Some(planned);
        }
        let max_x = planned.cmc().saturating_sub(base) / per_x;
        let x = values.into_iter().filter(|&x| x <= max_x).max()?;
        Some(planned.with_less_generic((max_x - x) * per_x))
    }
}
