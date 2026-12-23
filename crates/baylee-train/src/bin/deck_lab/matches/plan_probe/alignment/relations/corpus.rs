//! Does the training corpus contain the ingredients for a mana contrast?
//! This says nothing about whether both spells will be legal in one menu.
use super::{BTreeMap, TypeSet, card, mana_threshold, printed_cost};
use baylee_core::ids::CardIndex;
use std::collections::BTreeSet;

#[derive(Default, Debug, PartialEq, Eq)]
struct Support {
    partner: bool,
    creatures: bool,
    artifacts: bool,
}

fn support(main: &BTreeMap<CardIndex, u32>) -> Support {
    let mut result = Support::default();
    for &partner in main.keys() {
        let Some(def) = card(partner) else { continue };
        let [face] = def.faces else { continue };
        if !def.is_fully_read() || !face.types.contains(TypeSet::CREATURE) {
            continue;
        }
        let Some(min) = mana_threshold(def.abilities_for_face(0)) else {
            continue;
        };
        result.partner = true;
        // Reserve one copy of this partner on the battlefield. Both
        // alternatives must straddle the threshold of that same partner.
        let mut creature = [false; 2];
        let mut artifact = [false; 2];
        for (&spell, &copies) in main {
            if spell == partner && copies == 1 {
                continue;
            }
            if let Some((types, cost)) = printed_cost(spell) {
                let pair = if types == TypeSet::ARTIFACT {
                    &mut artifact
                } else {
                    &mut creature
                };
                pair[usize::from(cost >= min)] = true;
            }
        }
        result.creatures |= creature == [true; 2];
        result.artifacts |= artifact == [true; 2];
    }
    result
}

#[test]
fn reserve_the_partner_and_keep_spell_classes_separate() {
    use baylee_core::generated::index::{
        CENTAUR_COURSER, DARKSTEEL_INGOT, ENDLESS_ONE, GIANT_SPIDER, JAYEMDAE_TOME, LURKING_LIZARDS,
    };
    let mut main = BTreeMap::from([(CENTAUR_COURSER, 1), (JAYEMDAE_TOME, 1), (ENDLESS_ONE, 1)]);
    assert_eq!(support(&main), Support::default());
    main.insert(LURKING_LIZARDS, 1);
    assert_eq!(
        support(&main),
        Support {
            partner: true,
            ..Support::default()
        }
    );
    main.insert(DARKSTEEL_INGOT, 1);
    assert!(support(&main).artifacts);
    assert!(!support(&main).creatures);
    main.insert(GIANT_SPIDER, 1);
    assert!(support(&main).creatures);
    main.remove(&CENTAUR_COURSER);
    assert!(!support(&main).creatures);
}

#[derive(Default)]
struct Count {
    lists: usize,
    families: BTreeSet<u64>,
}

#[test]
#[ignore = "reads the checked train_active lists in manifest.v4.json"]
fn training_mana_support() -> anyhow::Result<()> {
    let mut groups = BTreeMap::<String, [Count; 4]>::new();
    crate::synergy::visit_training_mains(|format, family, main| {
        let s = support(main);
        for group in [format, "all"] {
            let counts = groups.entry(group.to_owned()).or_default();
            for (counter, found) in
                counts
                    .iter_mut()
                    .zip([true, s.partner, s.creatures, s.artifacts])
            {
                if found {
                    counter.lists += 1;
                    counter.families.insert(family);
                }
            }
        }
    })?;
    assert!(groups.contains_key("all"));
    for (group, counts) in groups {
        let totals = counts.map(|c| (c.lists, c.families.len()));
        println!(
            "{group} (lists, families) total/partner/creature contrast/artifact contrast {totals:?}"
        );
    }
    Ok(())
}
