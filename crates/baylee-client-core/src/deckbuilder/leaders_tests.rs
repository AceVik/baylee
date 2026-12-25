//! The commander stands once: what the deck list, its groups, its numbers and
//! its total say of a deck with no, one and two leaders, and of a deck that
//! holds more copies of a leader than the one that leads it (25.12.2026: "a
//! Commander deck normally has 99 cards and then the commander; with the
//! commander it is now 101").

#[allow(clippy::wildcard_imports)]
use super::*;
use baylee_core::deckrow::PrintChoice;

fn card(index: u32, name: &str, kind: &str, cmc: u32) -> PoolCard {
    PoolCard {
        index,
        name: name.to_string(),
        english_name: name.to_string(),
        mana_cost: if cmc == 0 { "" } else { "{G}" }.to_string(),
        colors: if cmc == 0 { "" } else { "G" }.to_string(),
        cmc,
        kinds: vec![kind.to_string()],
        coverage: Coverage::Implemented,
        commander: name.starts_with("Leader"),
        basic_land: kind == "Land",
        ..PoolCard::default()
    }
}

const FOREST: usize = 0;
const ELF: usize = 1;
const FIRST: usize = 2;
const SECOND: usize = 3;

/// A hundred stored cards led by `leaders`: them, 31 elves and the rest land.
fn deck(leaders: &[&str]) -> DeckBuilder {
    let mut first = card(3, "Leader One", "Creature", 4);
    first.partners = vec![4];
    let mut second = card(4, "Leader Two", "Creature", 2);
    second.partners = vec![3];
    let mut b = DeckBuilder::new();
    b.set_pool(
        vec![
            card(1, "Forest", "Land", 0),
            card(2, "Elf", "Creature", 1),
            first,
            second,
        ],
        true,
    );
    let mut rows: Vec<String> = leaders.iter().map(|name| format!("1 {name}")).collect();
    rows.push("31 Elf".into());
    rows.push(format!("{} Forest", 69 - leaders.len()));
    let named: Vec<String> = leaders.iter().map(|name| (*name).to_string()).collect();
    b.load("d", "Test", &rows, &["2 Elf".into()], &named);
    assert_eq!(b.commanders().len(), leaders.len());
    assert_eq!(b.counts().main, 100, "the stored deck is a hundred cards");
    b
}

/// Every card the list draws: its slot and the copies its row says.
fn drawn(b: &DeckBuilder, zone: Zone) -> Vec<(usize, u32)> {
    b.sections(zone, Grouping::Type)
        .iter()
        .flat_map(|section| &section.rows)
        .map(|&at| (b.entries(zone)[at].slot, u32::from(b.listed(at, zone))))
        .collect()
}

fn creatures(b: &DeckBuilder) -> Option<u32> {
    b.sections(Zone::Main, Grouping::Type)
        .iter()
        .find(|section| section.key == SectionKey::Type(Group::Creature))
        .map(|section| section.cards)
}

fn grouped(b: &DeckBuilder) -> u32 {
    let sums = Grouping::ALL.map(|grouping| {
        b.sections(Zone::Main, grouping)
            .iter()
            .map(|section| section.cards)
            .sum::<u32>()
    });
    assert!(sums.iter().all(|sum| *sum == sums[0]), "{sums:?}");
    sums[0]
}

#[test]
fn a_deck_without_a_leader_lists_and_counts_everything() {
    let b = deck(&[]);
    assert_eq!(drawn(&b, Zone::Main), [(ELF, 31), (FOREST, 69)]);
    assert_eq!(creatures(&b), Some(31));
    assert_eq!(grouped(&b), 100);
    assert_eq!(b.led().brief(), "100");
    assert_eq!(b.led().words(Lang::En), None);
    assert_eq!(b.library_counts(), b.counts());
}

#[test]
fn one_leader_stands_beside_ninety_nine() {
    let b = deck(&["Leader One"]);
    assert_eq!(drawn(&b, Zone::Main), [(ELF, 31), (FOREST, 68)]);
    assert_eq!(creatures(&b), Some(31), "the leader is not one of them");
    assert_eq!(grouped(&b), 99);
    assert_eq!(b.led().brief(), "99 + 1");
    assert_eq!(b.led().words(Lang::En).as_deref(), Some("99 + 1 commander"));
    let counts = b.library_counts();
    assert_eq!((counts.main, counts.creatures, counts.lands), (99, 31, 68));
    assert_eq!(counts.side, 2, "the sideboard has no leader in it");
}

#[test]
fn two_leaders_stand_beside_ninety_eight() {
    let b = deck(&["Leader One", "Leader Two"]);
    assert_eq!(drawn(&b, Zone::Main), [(ELF, 31), (FOREST, 67)]);
    assert_eq!(creatures(&b), Some(31));
    assert_eq!(grouped(&b), 98);
    assert_eq!(b.led().brief(), "98 + 2");
    assert_eq!(
        b.led().words(Lang::En).as_deref(),
        Some("98 + 2 commanders")
    );
}

/// A second copy of the leader is a mistake, and the list is where a player
/// sees it: in the same row, or in a row of its own for another printing.
#[test]
fn a_surplus_copy_of_the_leader_stays_in_the_list() {
    let mut b = deck(&["Leader One"]);
    assert!(b.add(FIRST, Zone::Main));
    assert_eq!(
        drawn(&b, Zone::Main),
        [(ELF, 31), (FIRST, 1), (FOREST, 68)],
        "one leads, the other one is listed"
    );
    assert_eq!(creatures(&b), Some(32));
    assert_eq!(b.led().brief(), "100 + 1");

    // In another printing it has a row of its own, and the row that is left
    // out is the one the commander's place draws.
    let mut b = deck(&["Leader One"]);
    let foil = PrintChoice {
        scryfall_id: Some("11111111-2222-3333-4444-555555555555".into()),
        ..PrintChoice::default()
    };
    assert!(b.add_print(FIRST, Zone::Main, foil));
    assert_eq!(drawn(&b, Zone::Main), [(ELF, 31), (FIRST, 1), (FOREST, 68)]);
    let leads = b.commander_row(FIRST).expect("the leader's row");
    assert_eq!(b.listed(leads, Zone::Main), 0);
    let listed: Vec<usize> = b
        .sections(Zone::Main, Grouping::Type)
        .into_iter()
        .flat_map(|section| section.rows)
        .collect();
    assert!(!listed.contains(&leads));
}

/// The same card in the sideboard is a card like any other there.
#[test]
fn a_leader_in_the_sideboard_is_listed_there() {
    let mut b = deck(&["Leader One"]);
    assert!(b.add(FIRST, Zone::Side));
    assert_eq!(drawn(&b, Zone::Side), [(ELF, 2), (FIRST, 1)]);
    assert_eq!(b.led().brief(), "99 + 1");
}

/// Naming a commander takes its card out of the list, and taking the role off
/// puts it back: the deck itself never changes.
#[test]
fn the_card_returns_to_the_list_with_its_role_gone() {
    let mut b = deck(&["Leader One"]);
    let stored = b.rows(Zone::Main);
    b.remove_commander(FIRST);
    assert_eq!(drawn(&b, Zone::Main), [(ELF, 31), (FIRST, 1), (FOREST, 68)]);
    assert_eq!(b.led().brief(), "100");
    assert!(b.set_commander(SECOND) && b.set_commander(FIRST));
    assert_eq!(
        drawn(&b, Zone::Main),
        [(ELF, 31), (SECOND, 1), (FOREST, 68)]
    );
    b.remove(SECOND, Zone::Main);
    assert_eq!(b.rows(Zone::Main), stored, "saved exactly as before");
}

/// A leader moved out of the deck still leads it, as the server seats it.
#[test]
fn a_leader_without_a_row_is_still_counted_once() {
    let mut b = deck(&["Leader One"]);
    let at = b.commander_row(FIRST).unwrap();
    assert!(b.remove_at(at, Zone::Main));
    assert_eq!(b.led().brief(), "99 + 1");
    assert_eq!(grouped(&b), 99);
}

/// The numbers under the list and those on the Stats page count the same
/// cards: a deck of 31 creatures and a creature that leads it says 31 twice.
#[test]
fn the_statistics_count_the_cards_the_list_shows() {
    let b = deck(&["Leader One"]);
    let creatures = b
        .group_counts()
        .into_iter()
        .find(|(group, _)| *group == Group::Creature)
        .map(|(_, n)| n);
    assert_eq!(creatures, Some(31));
    assert_eq!(b.curve()[4], 0, "the leader costs four");
    assert_eq!(b.curve_lit(Some(Group::Creature))[1], (31, 31));
    assert_eq!(b.curve_lit(None)[4], (0, 0));
    assert_eq!(b.pips(), [0, 0, 0, 0, 31]);
    assert_eq!(b.leader_pips(), [0, 0, 0, 0, 1], "and is still to be paid");
    let stats = b.statistics();
    assert_eq!(stats.unique, 2);
    assert_eq!(stats.average_mana, Some(1.0));
    assert_eq!(stats.rarities.iter().sum::<u32>(), 99);
    assert!((stats.land_share.unwrap() - 68.0 / 99.0).abs() < 1e-9);
    assert_eq!(b.library_statistics().cards, 99);
}

/// What the foot and the sheet say of the size, and what the check still
/// reads: a hundred cards.
#[test]
fn the_total_says_ninety_nine_and_one() {
    let mut b = deck(&["Leader One"]);
    b.set_format("commander");
    assert_eq!(b.overview(Lang::En).count, "99 + 1 of 100 cards");
    let mut b = deck(&["Leader One", "Leader Two"]);
    b.set_format("commander");
    assert_eq!(b.overview(Lang::En).count, "98 + 2 of 100 cards");
    let mut b = deck(&["Leader One"]);
    b.set_format(baylee_cards::formats::FREEFORM);
    assert_eq!(b.overview(Lang::En).count, "99 + 1 commander");
    let mut b = deck(&[]);
    b.set_format(baylee_cards::formats::FREEFORM);
    assert_eq!(b.overview(Lang::En).count, "100 cards");
}

/// The card's window counts as the list does, and its `−` takes a listed
/// copy, never the one that leads the deck.
#[test]
fn the_window_never_takes_the_leaders_own_copy() {
    let mut b = deck(&["Leader One"]);
    let at = b.commander_row(FIRST).unwrap();
    let _ = b.inspect_row(at, Zone::Main);
    assert_eq!(b.listed_of(FIRST, Zone::Main), 0);
    assert!(!b.window_step(Zone::Main, false));
    assert_eq!(b.count_of(FIRST, Zone::Main), 1);
    assert!(b.window_step(Zone::Main, true));
    assert_eq!(b.listed_of(FIRST, Zone::Main), 1);
    assert!(b.window_step(Zone::Main, false));
    assert_eq!(b.led().brief(), "99 + 1");
}
