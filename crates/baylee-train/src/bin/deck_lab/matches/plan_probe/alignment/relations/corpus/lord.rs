//! Printed +1/+1 for other creatures of one subtype on our battlefield.
use super::{BTreeMap, CardIndex, Choices, SubtypeSet, card, printed_creature, survey};
use baylee_cards::dsl::{AbilityDef, Filter, Layer, Modifier, SubtypeId, ZoneRef};

fn lord_type(abilities: &[AbilityDef]) -> Option<SubtypeId> {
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
            Filter::HasType(types) if types == super::TypeSet::CREATURE => {}
            _ => return None,
        }
    }
    kind.filter(|_| parts.contains(&Filter::Another))
}

fn support(main: &BTreeMap<CardIndex, u32>) -> [bool; 4] {
    let creatures: Vec<_> = main
        .iter()
        .filter_map(|(&id, &copies)| {
            let (_, types) = printed_creature(id)?;
            Some((id, copies, types))
        })
        .collect();
    let mut source = false;
    let mut choices = Choices::default();
    for &(partner, _, _) in &creatures {
        let Some(kind) = lord_type(card(partner).unwrap().abilities_for_face(0)) else {
            continue;
        };
        source = true;
        let mut outcomes = [false; 2];
        for &(id, copies, incoming) in &creatures {
            if id != partner || copies > 1 {
                outcomes[usize::from(incoming.contains(kind))] = true;
            }
        }
        choices.note(outcomes);
    }
    [true, source, choices.matched, choices.contrast]
}

#[test]
fn reserve_one_lord_and_compare_other_creatures() {
    use baylee_core::generated::index::{CYLIAN_ELF, ELVISH_ARCHDRUID, GRIZZLY_BEARS};
    let mut main = BTreeMap::from([(GRIZZLY_BEARS, 1), (CYLIAN_ELF, 1)]);
    assert_eq!(support(&main), [true, false, false, false]);
    main.insert(ELVISH_ARCHDRUID, 1);
    assert_eq!(support(&main), [true; 4]);
    main.remove(&CYLIAN_ELF);
    assert_eq!(support(&main), [true, true, false, false]);
    main.insert(ELVISH_ARCHDRUID, 2);
    assert_eq!(support(&main), [true; 4]);
    main.remove(&GRIZZLY_BEARS);
    assert_eq!(support(&main), [true, true, true, false]);
}

#[test]
fn reject_conditional_or_restricted_bonuses() {
    use baylee_cards::dsl::Condition;
    use baylee_core::generated::{index::LORD_OF_ATLANTIS, subtypes::creature::MERFOLK};
    let abilities = card(LORD_OF_ATLANTIS).unwrap().abilities_for_face(0);
    assert_eq!(lord_type(abilities), Some(MERFOLK));
    let AbilityDef::Static(mut bonus) = abilities[0] else {
        panic!("expected a static bonus")
    };
    bonus.condition = Some(Condition::Revolt);
    assert_eq!(lord_type(&[AbilityDef::Static(bonus)]), None);
    bonus.condition = None;
    bonus.filter = Filter::And(&[
        Filter::Another,
        Filter::HasSubtype(MERFOLK),
        Filter::IsToken,
    ]);
    assert_eq!(lord_type(&[AbilityDef::Static(bonus)]), None);
}

#[test]
#[ignore = "reads the checked train_active lists in manifest.v4.json"]
fn training_lord_support() -> anyhow::Result<()> {
    survey("total/source/matching/contrast", support)
}
