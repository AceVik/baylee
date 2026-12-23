use super::*;
use crate::packs::playable;
use crate::{draft_sets, rounds};
use baylee_cards::draft::DraftSource;
use baylee_core::generated::index::{DELIF_S_CONE, HIGH_TIDE, MAZE_OF_ITH, PLAINS};
use std::collections::{BTreeMap, BTreeSet};

fn complete_codes() -> Vec<String> {
    let sets = draft_sets(|_| true).sets;
    sets.into_iter()
        .filter(|set| set.missing == 0)
        .map(|set| set.code)
        .collect()
}

#[test]
fn every_set_whose_last_card_landed_is_offered() {
    let mut sets = draft_sets(|_| true).sets;
    // The table a card batch is planned from: `-- --nocapture`.
    sets.sort_by_key(|set| set.missing);
    for set in &sets {
        let names = match set.missing {
            0 => format!("complete, replaced {:?}", set.replaced),
            1..=6 => format!("{:?}", set.missing_names),
            _ => String::new(),
        };
        println!("{:3} {:4} {} {names}", set.missing, set.code, set.name);
    }
    // A set that was complete stays complete.
    for code in [
        "LEA", "LEB", "2ED", "ARN", "ATQ", "3ED", "LEG", "SUM", "DRK", "FEM", "4ED", "CHR", "30A",
    ] {
        let set = sets.iter().find(|set| set.code == code).unwrap();
        assert!(set.complete(), "{code} misses {:?}", set.missing_names);
    }
}

#[test]
fn historical_sheets_keep_multiplicities_and_one_off_commons() {
    let sheet = |set: &str, at: usize| &sheets::product(set).unwrap().sheets[at];
    let places = |sheet: &Sheet| -> u64 {
        let groups = sheet.groups.iter();
        groups.map(|g| g.weight * g.cards.len() as u64).sum()
    };
    for set in ["DRK", "FEM"] {
        for at in 0..2 {
            assert_eq!(places(sheet(set, at)), 121);
        }
    }
    let weight = |set: &str, card| {
        let groups = sheet(set, 0).groups.iter();
        groups
            .filter(|g| g.cards.contains(&card))
            .map(|g| g.weight)
            .sum::<u64>()
    };
    assert_eq!(weight("DRK", MAZE_OF_ITH), 1);
    assert_eq!(weight("FEM", DELIF_S_CONE), 1);
    assert_eq!(weight("FEM", HIGH_TIDE), 3);
}

#[test]
fn chaos_deals_three_six_plus_two_packs_of_each_edition_to_each_seat() {
    let packs = edition("CHAOS", 8, &playable, &mut Rng::new(0)).unwrap();
    let dark = sheets::product("DRK").unwrap().cards();
    for seat in 0..8 {
        let mine = packs.iter().skip(seat).step_by(8);
        let from_dark = mine
            .map(|pack| {
                assert_eq!(pack.len(), 8);
                let here = pack.iter().filter(|id| dark.contains(id)).count();
                assert!(matches!(here, 0 | 8), "{here}");
                here / 8
            })
            .sum::<usize>();
        assert_eq!(from_dark, 3);
    }
}

/// Every pack comes apart into the slots of one of its set's layouts, so its
/// rarities hold, no card is a stranger and none stands there twice where one
/// sheet gave both.
fn assert_real(code: &str, packs: &[Pack]) {
    let product = sheets::product(code).unwrap();
    let holds = product.cards();
    for pack in packs {
        let names = || pack.iter().map(|&id| sheets::name(id)).collect::<Vec<_>>();
        assert_eq!(pack.len(), product.size(), "{code}: {:?}", names());
        assert!(pack.iter().all(|id| holds.contains(id)), "{code}");
        let fits = |layout| fits(product, layout, pack);
        assert!(product.layouts.iter().any(fits), "{code}: {:?}", names());
    }
}

#[test]
fn a_complete_set_deals_its_own_layouts_from_its_own_sheets() {
    for code in complete_codes() {
        let source = DraftSource::Booster { set: code.clone() };
        for seed in 0..20 {
            let seats = [2, 4, 6, 8][seed as usize % 4];
            let packs = boosters(&code, seats, &playable, &mut Rng::new(seed)).unwrap();
            assert_eq!(packs.len(), rounds(&source) * seats, "{code}");
            assert!(packs.iter().flatten().all(|&id| playable(id)), "{code}");
            assert_real(&code, &packs);
        }
    }
}

/// So the play boosters, wildcards, foils and double-faced sheets are proven
/// before the first set that has them is complete.
#[test]
fn an_unfinished_set_would_deal_its_own_layouts_too() {
    for code in crate::packs::known_codes() {
        let product = sheets::product(code).unwrap();
        for layout in &product.layouts {
            let cards: usize = layout.slots.iter().map(|&(_, cards)| cards).sum();
            assert_eq!(cards, product.size(), "{code}: every pack is one size");
        }
        for seed in 0..5 {
            assert_real(code, &crate::packs::rehearse(code, 4, seed));
        }
    }
}

/// Assigns the cards to the layout's places, each place once: augmenting
/// paths over at most twenty cards.
fn fits(product: &Product, layout: &sheets::Layout, pack: &[CardIndex]) -> bool {
    fn place(
        card: usize,
        taken: &mut Vec<Option<usize>>,
        seen: &mut BTreeSet<usize>,
        allowed: &impl Fn(&[Option<usize>], usize, usize) -> bool,
    ) -> bool {
        for at in 0..taken.len() {
            if seen.contains(&at) || !allowed(taken, card, at) {
                continue;
            }
            seen.insert(at);
            let free = match taken[at] {
                None => true,
                Some(other) => place(other, taken, seen, allowed),
            };
            if free {
                taken[at] = Some(card);
                return true;
            }
        }
        false
    }

    let mut places: Vec<(usize, usize)> = Vec::new();
    for (slot, &(sheet, cards)) in layout.slots.iter().enumerate() {
        places.extend(std::iter::repeat_n((slot, sheet), cards));
    }
    let mut taken: Vec<Option<usize>> = vec![None; places.len()];
    let allowed = |taken: &[Option<usize>], card: usize, place: usize| {
        let (slot, sheet) = places[place];
        let sheet = &product.sheets[sheet];
        let copies = sheet
            .groups
            .iter()
            .map(|group| {
                let places = group.cards.iter().filter(|&&id| id == pack[card]);
                // A fixed sheet is dealt whole, its weights being its copies.
                let each = if sheet.fixed { group.weight } else { 1 };
                places.count() * each as usize
            })
            .sum::<usize>();
        let twins = taken
            .iter()
            .enumerate()
            .filter(|&(at, other)| {
                at != place
                    && places[at].0 == slot
                    && other.is_some_and(|other| other != card && pack[other] == pack[card])
            })
            .count();
        copies > twins
    };
    (0..pack.len()).all(|card| place(card, &mut taken, &mut BTreeSet::new(), &allowed))
}

#[test]
fn weights_decide_how_often_a_card_is_dealt() {
    let product = sheets::product("DRK").unwrap();
    let mut rng = Rng::new(5);
    let mut seen: BTreeMap<CardIndex, u32> = BTreeMap::new();
    for _ in 0..4_000 {
        for id in slot(&product.sheets[0], 6, &mut rng).unwrap() {
            *seen.entry(id).or_default() += 1;
        }
    }
    // 121 places, six of them a pack: a card on one place is in 198 of 4,000
    // packs, one on three places in close to three times as many.
    let single = seen[&MAZE_OF_ITH];
    assert!((150..=250).contains(&single), "{single}");
    let threefold: Vec<_> = product.sheets[0]
        .groups
        .iter()
        .filter(|group| group.weight == 3)
        .flat_map(|group| &group.cards)
        .map(|id| seen[id])
        .collect();
    assert!(!threefold.is_empty());
    for count in threefold {
        assert!((480..=700).contains(&count), "{count}");
    }
}

#[test]
fn an_unfinished_or_blocked_set_is_refused_instead_of_dealt_short() {
    assert!(boosters("???", 2, &playable, &mut Rng::new(0)).is_err());
    assert!(boosters("DRK", 2, &|id| id != MAZE_OF_ITH, &mut Rng::new(0)).is_err());
    let sets = draft_sets(|id| id != MAZE_OF_ITH).sets;
    let dark = sets.iter().find(|set| set.code == "DRK").unwrap();
    assert_eq!(dark.missing_names, ["Maze of Ith"]);
    for set in sets.iter().filter(|set| set.missing > 0) {
        assert!(
            boosters(
                &set.code,
                2,
                &|id| playable(id) && id != MAZE_OF_ITH,
                &mut Rng::new(0)
            )
            .is_err()
        );
    }
}

#[test]
fn cards_no_table_can_play_leave_their_sheet_and_are_named() {
    let sets = draft_sets(|_| true).sets;
    let replaced = |code: &str| {
        let set = sets.iter().find(|set| set.code == code).unwrap();
        set.replaced.clone()
    };
    assert_eq!(replaced("ARN"), ["Jeweled Bird", "Shahrazad"]);
    assert_eq!(replaced("ATQ"), ["Bronze Tablet"]);
    assert_eq!(
        replaced("LEA"),
        [
            "Chaos Orb",
            "Contract from Below",
            "Darkpact",
            "Demonic Attorney"
        ]
    );
    assert_eq!(
        replaced("LEG"),
        ["Falling Star", "Rebirth", "Tempest Efreet"]
    );
    assert!(replaced("DRK").is_empty());
    for set in ["LEA", "LEG", "ARN"] {
        let product = sheets::product(set).unwrap();
        for sheet in &product.sheets {
            let mut rng = Rng::new(9);
            for _ in 0..300 {
                for id in draw(sheet, 3, &mut rng).unwrap() {
                    assert!(!Sheet::is_replaced(id), "{}", sheets::name(id));
                }
            }
        }
    }
}

#[test]
fn an_alpha_common_sheet_can_give_two_pictures_of_a_basic_land() {
    let product = sheets::product("LEA").unwrap();
    let mut rng = Rng::new(1);
    let most = (0..400)
        .map(|_| {
            let drawn = draw(&product.sheets[0], 11, &mut rng).unwrap();
            drawn.iter().filter(|&&id| id == PLAINS).count()
        })
        .max();
    assert_eq!(most, Some(2));
}

/// New card files need nothing here: the registry alone says what is missing.
/// Two things are read at import. When one turned stale, refresh them.
#[test]
fn what_the_import_took_for_unplayable_still_is() {
    const REFRESH: &str = "refresh with `cargo run --release -p xtask --example draft_catalog \
                           -- <folder of MTGJSON's unpacked AllSetFiles>`";
    for (code, product) in &sheets::catalog().sets {
        for name in &product.unknown {
            let known = baylee_cards::decks::by_name(name).is_some();
            assert!(!known, "{code}: {name} has a card now; {REFRESH}");
        }
        for sheet in &product.sheets {
            for &id in sheet.groups.iter().flat_map(|group| &group.cards) {
                let stale = Sheet::is_replaced(id) && playable(id);
                assert!(!stale, "{code}: {} plays now; {REFRESH}", sheets::name(id));
            }
        }
    }
}
