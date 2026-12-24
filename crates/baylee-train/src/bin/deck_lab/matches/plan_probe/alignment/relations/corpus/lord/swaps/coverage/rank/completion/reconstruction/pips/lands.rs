//! Descriptive learning inventory only. These groups depend on the
//! original deck and cannot select trials for a hidden-land prediction.
use super::super::super::partition;
use super::super::BTreeMap;
use super::{BTreeSet, CardIndex, Result, card, ensure, fixed, sources};
use baylee_cards::{decks::whole_name, print_rules::validate_choices};
use baylee_core::{
    card_metadata::DeckChoices,
    generated::index::{FOREST, ISLAND, MOUNTAIN, PLAINS, SWAMP},
    types::TypeSet,
};

mod channels;
mod slot;

pub(super) const BASICS: [CardIndex; 5] = [PLAINS, ISLAND, SWAMP, MOUNTAIN, FOREST];

/// Use the printed cost of an unambiguous single face. Colour identity
/// and activated abilities cannot supply missing coloured requirements.
pub(super) fn printed_cost(id: CardIndex) -> Option<([u8; 6], u32)> {
    let def = card(id)?;
    let [face] = def.faces else {
        return None;
    };
    let name = whole_name(id).unwrap_or_else(|| def.name());
    if !def.is_fully_read()
        || name.is_empty()
        || name.contains(" // ")
        || face.types.contains(TypeSet::LAND)
        || ![
            TypeSet::ARTIFACT,
            TypeSet::CREATURE,
            TypeSet::ENCHANTMENT,
            TypeSet::INSTANT,
            TypeSet::SORCERY,
            TypeSet::PLANESWALKER,
            TypeSet::BATTLE,
        ]
        .iter()
        .any(|&ty| face.types.contains(ty))
        || face.prototype.is_some()
        || face.morph.is_some()
        || face.megamorph.is_some()
        || face.disguise.is_some()
        || !face.morph_parts.is_empty()
    {
        return None;
    }
    validate_choices(id, DeckChoices::default()).ok()?;
    Some((fixed(face.mana_cost)?, face.mana_cost.cmc()))
}

fn spell(id: CardIndex) -> Option<[u8; 6]> {
    printed_cost(id).map(|(symbols, _)| symbols)
}

#[derive(Default, Debug, PartialEq, Eq)]
struct Main {
    basics: [u32; 5],
    demand: [u64; 6],
    spells: u64,
    other: u64,
}

impl Main {
    fn read(main: &BTreeMap<CardIndex, u32>) -> Result<Self> {
        let mut out = Self::default();
        for (&id, &n) in main {
            ensure!(n > 0);
            if let Some(i) = BASICS.iter().position(|&b| b == id) {
                out.basics[i] = n;
            } else if let Some(pips) = spell(id) {
                out.spells += u64::from(n);
                for (total, pip) in out.demand.iter_mut().zip(pips) {
                    *total += u64::from(n) * u64::from(pip);
                }
            } else {
                out.other += u64::from(n);
            }
        }
        Ok(out)
    }

    fn class(&self) -> usize {
        let mixed_basics = self.basics.iter().filter(|&&n| n > 0).count() >= 2;
        let mixed_demand = self.demand[..5].iter().filter(|&&n| n > 0).count() >= 2;
        2 * usize::from(mixed_basics) + usize::from(mixed_demand)
    }
}

#[test]
fn separate_printed_symbols_from_identity_and_unknown_cards() -> Result<()> {
    use baylee_core::generated::index::{
        COUNTERSPELL, DELVER_OF_SECRETS, DRYAD_ARBOR, FIREBALL, KITCHEN_FINKS, LIGHTNING_BOLT,
        NOBLE_HIERARCH, SNOW_COVERED_FOREST, TUNDRA, WASTES,
    };
    assert_eq!(spell(NOBLE_HIERARCH), Some([0, 0, 0, 0, 1, 0]));
    assert_eq!(spell(COUNTERSPELL), Some([0, 2, 0, 0, 0, 0]));
    let mut list = BTreeMap::from([(ISLAND, 4), (COUNTERSPELL, 2), (LIGHTNING_BOLT, 3)]);
    for id in [
        DELVER_OF_SECRETS,
        FIREBALL,
        KITCHEN_FINKS,
        DRYAD_ARBOR,
        TUNDRA,
        SNOW_COVERED_FOREST,
        WASTES,
    ] {
        assert!(card(id).is_some());
        assert_eq!(spell(id), None);
        list.insert(id, 1);
    }
    let one = Main::read(&list)?;
    assert_eq!(one.basics, [0, 4, 0, 0, 0]);
    assert_eq!(one.demand, [0, 4, 0, 3, 0, 0]);
    assert_eq!((one.spells, one.other, one.class()), (5, 7, 1));
    list.insert(MOUNTAIN, 1);
    assert_eq!(Main::read(&list)?.class(), 3);
    list.remove(&LIGHTNING_BOLT);
    assert_eq!(Main::read(&list)?.class(), 2);
    list.insert(PLAINS, 0);
    assert!(Main::read(&list).is_err());
    Ok(())
}

#[test]
fn colorless_and_copies_do_not_add_another_color() {
    let one = Main {
        basics: [0, 0, 0, 0, 14],
        demand: [0, 0, 0, 0, 23, 15],
        ..Main::default()
    };
    assert_eq!(one.class(), 0);
}

#[derive(Default)]
struct Group {
    lists: usize,
    families: BTreeSet<u64>,
}

impl Group {
    fn record(&mut self, family: u64) {
        self.lists += 1;
        self.families.insert(family);
    }
    fn totals(&self) -> (usize, usize) {
        (self.lists, self.families.len())
    }
}

#[derive(Default)]
struct Report {
    all: Group,
    excluded: Group,
    groups: [Group; 4],
    copies: [u64; 3],
}

#[test]
#[ignore = "count learning main decks without sampling a hidden slot"]
fn training_basic_inventory() -> Result<()> {
    let mut reports = BTreeMap::<String, Report>::new();
    for (deck, _) in partition::pinned()?.learn {
        let main = Main::read(&deck.main)?;
        let basics = main.basics.into_iter().map(u64::from).sum::<u64>();
        ensure!(
            basics + main.spells + main.other
                == deck.main.values().copied().map(u64::from).sum::<u64>()
        );
        let class = main.class();
        for format in ["all", deck.format.as_str()] {
            let r = reports.entry(format.to_owned()).or_default();
            r.all.record(deck.family);
            r.groups[class].record(deck.family);
            if class != 3 {
                r.excluded.record(deck.family);
            }
            for (dst, n) in r.copies.iter_mut().zip([basics, main.spells, main.other]) {
                *dst += n;
            }
        }
    }
    ensure!(reports["all"].all.totals() == (762, 760));
    for (name, r) in reports {
        let all = r.all.totals();
        let excluded = r.excluded.totals();
        let [neither, demand_only, basics_only, both] = r.groups.each_ref().map(Group::totals);
        ensure!(
            all.0 == excluded.0 + both.0 && excluded.0 == neither.0 + demand_only.0 + basics_only.0
        );
        println!(
            "basics {name} total={all:?} neither={neither:?} demand_only={demand_only:?} basics_only={basics_only:?} both={both:?} excluded={excluded:?} copies={:?}",
            r.copies
        );
    }
    Ok(())
}
