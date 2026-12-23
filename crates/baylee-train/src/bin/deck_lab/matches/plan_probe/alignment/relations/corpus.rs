//! Does the training corpus contain the ingredients for a cast contrast?
//! This says nothing about whether both spells will be legal in one menu.
use super::{
    BTreeMap, SubtypeSet, TypeSet, card, entry_counter, mana_threshold, printed_cost,
    printed_creature,
};
use baylee_core::ids::CardIndex;
use std::collections::BTreeSet;

mod lord;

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
    survey(
        "total/partner/creature contrast/artifact contrast",
        |main| {
            let s = support(main);
            [true, s.partner, s.creatures, s.artifacts]
        },
    )
}

fn survey<const N: usize>(
    columns: &str,
    measure: impl Fn(&BTreeMap<CardIndex, u32>) -> [bool; N],
) -> anyhow::Result<()> {
    let mut groups = BTreeMap::<String, [Count; N]>::new();
    for list in crate::synergy::training_mains()?.0 {
        let flags = measure(&list.main);
        for group in [list.format.as_str(), "all"] {
            let counts = groups
                .entry(group.to_owned())
                .or_insert_with(|| std::array::from_fn(|_| Count::default()));
            for (counter, found) in counts.iter_mut().zip(flags) {
                if found {
                    counter.lists += 1;
                    counter.families.insert(list.family);
                }
            }
        }
    }
    assert!(groups.contains_key("all"));
    for (group, counts) in groups {
        let totals = counts.map(|c| (c.lists, c.families.len()));
        println!("{group} (lists, families) {columns} {totals:?}");
    }
    Ok(())
}

#[derive(Default)]
struct Choices {
    matched: bool,
    contrast: bool,
}

impl Choices {
    fn note(&mut self, [miss, hit]: [bool; 2]) {
        self.matched |= hit;
        self.contrast |= hit && miss;
    }
}

#[derive(Default)]
struct EntrySupport {
    shared: Choices,
    shared_distinct: bool,
    source: bool,
    entry: Choices,
}

fn entry_support(main: &BTreeMap<CardIndex, u32>) -> EntrySupport {
    let creatures: Vec<_> = main
        .iter()
        .filter_map(|(&id, &copies)| {
            let (_, types) = printed_creature(id)?;
            Some((id, copies, types))
        })
        .collect();
    let mut result = EntrySupport::default();
    for &(partner, _, types) in &creatures {
        let abilities = card(partner).unwrap().abilities_for_face(0);
        let source = entry_counter(abilities, SubtypeSet::ALL_CREATURE) == Some(true);
        result.source |= source;
        // A contrast needs two candidate copies against the same source.
        // Sharing a type does not imply a matching triggered ability.
        let mut overlap = [false; 2];
        let mut trigger = [false; 2];
        for &(id, copies, incoming) in &creatures {
            if id == partner && copies == 1 {
                continue;
            }
            let shared = types.intersects(incoming);
            overlap[usize::from(shared)] = true;
            result.shared_distinct |= shared && id != partner;
            if source && let Some(hit) = entry_counter(abilities, incoming) {
                trigger[usize::from(hit)] = true;
            }
        }
        result.shared.note(overlap);
        result.entry.note(trigger);
    }
    result
}

#[test]
fn shared_types_are_separate_from_printed_triggers() {
    use baylee_core::generated::index::{CYLIAN_ELF, ELVISH_VANGUARD, GRIZZLY_BEARS, WILLOW_ELF};
    let mut main = BTreeMap::from([(CYLIAN_ELF, 1), (WILLOW_ELF, 1), (GRIZZLY_BEARS, 1)]);
    let shared = entry_support(&main);
    assert!(shared.shared.matched && shared.shared_distinct && shared.shared.contrast);
    assert!(!shared.source && !shared.entry.matched && !shared.entry.contrast);
    main.remove(&WILLOW_ELF);
    main.insert(ELVISH_VANGUARD, 1);
    let hit = entry_support(&main);
    assert!(hit.source && hit.entry.matched && hit.entry.contrast);
    main.remove(&CYLIAN_ELF);
    let alone = entry_support(&main);
    assert!(alone.source && !alone.entry.matched && !alone.entry.contrast);
    main.insert(ELVISH_VANGUARD, 2);
    let copies = entry_support(&main);
    assert!(copies.shared.matched && !copies.shared_distinct && copies.entry.contrast);
    main.remove(&GRIZZLY_BEARS);
    let only = entry_support(&main);
    assert!(only.entry.matched && !only.entry.contrast);
}

#[test]
#[ignore = "reads the checked train_active lists in manifest.v4.json"]
fn training_entry_support() -> anyhow::Result<()> {
    survey(
        "total/shared/distinct shared/shared contrast/source/match/entry contrast",
        |main| {
            let s = entry_support(main);
            [
                true,
                s.shared.matched,
                s.shared_distinct,
                s.shared.contrast,
                s.source,
                s.entry.matched,
                s.entry.contrast,
            ]
        },
    )
}
