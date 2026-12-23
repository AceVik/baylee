//! Narrow recognition of a printed continuous subtype bonus.
use super::{AbilityDef, Filter, SubtypeSet, TypeSet};
use baylee_cards::dsl::{Layer, Modifier, SubtypeId, ZoneRef};

pub(in crate::matches::plan_probe) fn lord_type(abilities: &[AbilityDef]) -> Option<SubtypeId> {
    // Keep a single PT bonus distinct from unrelated abilities such as
    // Archdruid's mana production or Lord of Atlantis's islandwalk.
    let mut bonuses = abilities.iter().filter_map(|ability| match ability {
        AbilityDef::Static(sa) if matches!(sa.modifier, Modifier::ModifyPT(..)) => Some(sa),
        _ => None,
    });
    let bonus = bonuses.next()?;
    if bonuses.next().is_some()
        || bonus.source_zone != ZoneRef::Battlefield
        || bonus.layer != Layer::PtModify
        || bonus.condition.is_some()
        || !matches!(bonus.modifier, Modifier::ModifyPT(1, 1))
    {
        return None;
    }
    let Filter::And(parts) = bonus.filter else {
        return None;
    };
    // Both alternatives are other creatures under the source player's control.
    let mut kind = None;
    for part in parts {
        match *part {
            Filter::HasSubtype(id) if kind.is_none() && SubtypeSet::ALL_CREATURE.contains(id) => {
                kind = Some(id);
            }
            Filter::Another | Filter::ControlledByYou => {}
            Filter::HasType(types) if types == TypeSet::CREATURE => {}
            _ => return None,
        }
    }
    kind.filter(|_| parts.contains(&Filter::Another))
}
