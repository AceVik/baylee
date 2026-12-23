//! Narrow recognition of a printed continuous subtype bonus.
use super::{AbilityDef, Filter, Link, SubtypeSet, TypeSet};
use baylee_cards::dsl::{Layer, Modifier, SubtypeId, ZoneRef};

pub(in crate::matches::plan_probe) fn lord_counts(
    links: &[Link],
    candidates: usize,
) -> Vec<Option<[usize; 2]>> {
    super::known_counts(links, candidates, |link| link.subtype_bonus)
}

pub(super) fn bonus(abilities: &[AbilityDef], incoming: SubtypeSet) -> Option<bool> {
    if abilities.is_empty() {
        return Some(false);
    }
    lord_type(abilities).map(|kind| incoming.contains(kind))
}

pub(super) fn lord_type(abilities: &[AbilityDef]) -> Option<SubtypeId> {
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

#[test]
fn count_bonus_copies_independently_of_shared_types_and_triggers() {
    let link = |candidate, partner, copies, subtype_bonus| Link {
        candidate,
        partner,
        copies,
        subtype_bonus,
        shared_type: true,
        entry_counter: Some(true),
        mana_cast_counter: Some(true),
    };
    let mut links = [
        link(1, 4, 2, Some(true)),
        link(1, 5, 3, Some(false)),
        link(1, 6, 4, None),
        link(2, 4, 2, Some(false)),
        link(3, 6, 4, None),
    ];
    let expected = [None, Some([5, 2]), Some([2, 0]), None];
    assert_eq!(lord_counts(&links, 4), expected);
    links.reverse();
    assert_eq!(lord_counts(&links, 4), expected);
}
