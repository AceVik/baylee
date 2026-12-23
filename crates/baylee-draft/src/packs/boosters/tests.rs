use super::*;
use crate::packs::{playable, seeds};
use crate::{draft_sets, rounds};
use baylee_cards::draft::{DraftSource, FACES};
use baylee_core::generated::index::{
    COUNTERSPELL, DARK_RITUAL, DELIF_S_CONE, GRIZZLY_BEARS, HIGH_TIDE, ISLAND, LIGHTNING_BOLT,
    MAZE_OF_ITH, PLAINS, SERRA_ANGEL, SWAMP,
};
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
    // Of one card: its places on the sheet, and in how many pictures.
    let holds = |set: &str, card| {
        let groups = sheet(set, 0).groups.iter();
        let each = groups.map(|g| (g.weight, g.cards.iter().filter(|&&id| id == card).count()));
        each.fold((0, 0), |(places, pictures), (weight, copies)| {
            (places + weight * copies as u64, pictures + copies)
        })
    };
    assert_eq!(holds("DRK", MAZE_OF_ITH), (1, 1));
    assert_eq!(holds("FEM", DELIF_S_CONE), (1, 1));
    assert_eq!(holds("FEM", HIGH_TIDE), (3, 3));
}

#[test]
fn chaos_deals_three_six_plus_two_packs_of_each_edition_to_each_seat() {
    let packs = edition("CHAOS", 8, &playable, &mut seeds(0)).unwrap();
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
            let packs = boosters(&code, seats, &playable, &mut seeds(seed)).unwrap();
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

fn sheet(groups: &[(u64, &[CardIndex])], balanced: bool) -> Sheet {
    Sheet {
        slot: 'c',
        fixed: false,
        balanced,
        groups: groups
            .iter()
            .map(|&(weight, cards)| sheets::Group {
                rarity: 'c',
                weight,
                cards: cards.to_vec(),
            })
            .collect(),
    }
}

/// The weights are as large as those of a wildcard slot: cut to 32 bits each
/// of them would be 0.
#[test]
fn layouts_and_cards_come_by_their_weight_however_large_it_is() {
    const UNIT: u64 = 1 << 40;
    let layout = |weight, sheet| sheets::Layout {
        weight,
        slots: vec![(sheet, 1)],
    };
    let product = Product {
        sheets: vec![
            sheet(&[(1, &[PLAINS])], false),
            sheet(&[(UNIT, &[ISLAND]), (4 * UNIT, &[SWAMP])], false),
        ],
        layouts: vec![layout(3 * UNIT, 0), layout(UNIT, 1)],
        ..Product::default()
    };
    let mut rng = Rng::new(3);
    let mut seen: BTreeMap<CardIndex, u32> = BTreeMap::new();
    for _ in 0..8_000 {
        for id in pack(&product, &mut rng).unwrap() {
            *seen.entry(id).or_default() += 1;
        }
    }
    // Three of four packs, and of the rest a fifth and four fifths.
    assert!((5_800..=6_200).contains(&seen[&PLAINS]), "{seen:?}");
    assert!((300..=500).contains(&seen[&ISLAND]), "{seen:?}");
    assert!((1_420..=1_780).contains(&seen[&SWAMP]), "{seen:?}");
}

/// Five of eight cards show all colours in one draw of fourteen.
#[test]
fn a_balanced_sheet_shows_every_color_and_the_same_one_without_the_mark_does_not() {
    let green = ["Llanowar Elves", "Giant Growth", "Craw Wurm"]
        .map(|name| baylee_cards::decks::by_name(name).unwrap());
    let mut cards = vec![
        SERRA_ANGEL,
        COUNTERSPELL,
        DARK_RITUAL,
        LIGHTNING_BOLT,
        GRIZZLY_BEARS,
    ];
    cards.extend(green);
    let colorful = |balanced, cards_in_pack| {
        let sheet = sheet(&[(1, &cards)], balanced);
        let mut rng = Rng::new(8);
        (0..300)
            .filter(|_| shows_every_color(&slot(&sheet, cards_in_pack, &mut rng).unwrap()))
            .count()
    };
    assert_eq!(colorful(true, 5), 300);
    assert!(colorful(false, 5) < 60);
    // Four cards cannot show five colours, and are dealt all the same.
    assert_eq!(colorful(true, 4), 0);
    let marked = |set: &str| {
        let product = sheets::product(set).unwrap();
        product.sheets.iter().any(|sheet| sheet.balanced)
    };
    assert!(marked("M10") && !marked("LEA"));
}

/// Counted in MTGJSON's own sheets, 20,000 packs of each set.
#[test]
fn two_pictures_of_a_card_meet_as_often_as_in_a_real_pack() {
    for (code, percent) in [
        ("FEM", 27.9),
        ("ALL", 27.2),
        ("HML", 19.4),
        ("ARN", 12.0),
        ("CHR", 9.0),
        ("DRK", 0.0),
    ] {
        let product = sheets::product(code).unwrap();
        let mut rng = Rng::new(2);
        let twice = (0..4_000)
            .filter(|_| {
                let pack = pack(product, &mut rng).unwrap();
                pack.iter().collect::<BTreeSet<_>>().len() < pack.len()
            })
            .count();
        let share = f64::from(u32::try_from(twice).unwrap()) / 40.;
        assert!((share - percent).abs() < 3., "{code}: {share} %");
    }
}

/// Commander and epilogue boosters are no draft product, complete or not.
#[test]
fn what_nobody_drafts_is_neither_offered_nor_dealt() {
    let offered = draft_sets(|_| true).sets;
    for code in [
        "MAT", "ACR", "CLU", "CMR", "CLB", "CMM", "MBC", "SLZ", "SS1",
    ] {
        assert!(offered.iter().all(|set| set.code != code), "{code}");
        assert!(
            boosters(code, 2, &|_| true, &mut seeds(0)).is_err(),
            "{code}"
        );
    }
    for set in &offered {
        assert!((8..=16).contains(&set.size), "{}: {}", set.code, set.size);
    }
}

#[test]
fn an_unfinished_or_blocked_set_is_refused_instead_of_dealt_short() {
    assert!(boosters("???", 2, &playable, &mut seeds(0)).is_err());
    assert!(boosters("DRK", 2, &|id| id != MAZE_OF_ITH, &mut seeds(0)).is_err());
    let sets = draft_sets(|id| id != MAZE_OF_ITH).sets;
    let dark = sets.iter().find(|set| set.code == "DRK").unwrap();
    assert_eq!(dark.missing_names, ["Maze of Ith"]);
    for set in sets.iter().filter(|set| set.missing > 0) {
        assert!(
            boosters(
                &set.code,
                2,
                &|id| playable(id) && id != MAZE_OF_ITH,
                &mut seeds(0)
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

/// What a set is shown by: its own best cards, a colour each, never a land.
#[test]
fn a_set_is_shown_by_its_best_cards_in_every_colour() {
    use baylee_core::color::{Color, ColorSet};
    let sets = draft_sets(|_| true).sets;
    let set = |code: &str| sets.iter().find(|set| set.code == code).unwrap();
    for set in sets.iter().filter(|set| set.complete()) {
        assert_eq!(set.faces.len(), FACES, "{}", set.code);
        let cards = sheets::product(&set.code).unwrap().cards();
        assert!(
            set.faces.iter().all(|id| cards.contains(id)),
            "{}",
            set.code
        );
    }
    for code in ["LEA", "LEG", "DRK"] {
        let colours: Vec<_> = set(code)
            .faces
            .iter()
            .map(|&id| baylee_cards::formats::identity(id).unwrap())
            .collect();
        assert_eq!(colours, Color::ALL.map(ColorSet::of), "{code}");
    }
    // What a gateway does not deal it does not show either.
    let shown = set("DRK").faces[0];
    let without = draft_sets(|id| id != shown).sets;
    let dark = without.iter().find(|set| set.code == "DRK").unwrap();
    assert!(!dark.faces.contains(&shown));
}
