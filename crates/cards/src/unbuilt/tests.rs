use super::*;
use crate::pool::{every_row, rows};

fn named(name: &str) -> &'static Unbuilt {
    by_name(name).unwrap_or_else(|| panic!("{name} is a card without a definition"))
}

/// A card as the table writes one; `\t` is where a column ends.
const LINES: &str = "\
900001\t\tr\ts1\to1\tUR\t\t\tPia the Lost\t{1}{U}{R}\tLegendary Creature \u{2014} Time Lord Doctor\t2/*\tPartner with Chandra the Found (When this creature enters, …)\\nFlying\n\
900002\tbd\tm\ts2\to2\tR\t10\tChandra the Found // Chandra Returns\tChandra the Found\t{R}\tLegendary Creature \u{2014} Human\t1/1\tPartner with Pia the Lost\tChandra Returns\t\tLegendary Planeswalker \u{2014} Chandra\t4\t+1: Add {R}{R}.\n\
900003\tu\tc\ts3\to3\tBG\t\t\tSwarm\t{B}{½}\tCreature \u{2014} Gizmo Rat\t1/1\tA deck can have up to seven cards named Swarm.\n\
900004\tD\tu\ts4\to4\t\t\t\tOdd Mine\t\tLand\t\t{T}: Add {C}.\\n{1}, {T}: Add {W} or {G}.\n";

/// What is printed comes out as the same facts a playable card states: cost,
/// colours, types, stats, who leads with whom, how many copies.
#[test]
fn a_line_becomes_a_printed_definition() {
    let table = read(LINES, |_| false).unwrap();
    let [pia, chandra, swarm, mine] = table.cards.as_slice() else {
        panic!("four cards");
    };
    assert_eq!(pia.def.faces[0].mana_cost.cmc(), 3);
    assert_eq!(crate::pool::letters(pia.def.color_identity), "UR");
    assert_eq!(
        crate::pool::type_line(&pia.def.faces[0]),
        "Legendary Creature \u{2014} Time Lord Doctor"
    );
    assert_eq!(pia.faces[0].stats, "2/*");
    assert_eq!(pia.def.commander, CommanderRule::Legendary);
    assert_eq!(pia.def.partner, PartnerKind::PartnerWith(chandra.def.index));
    assert_eq!(chandra.def.partner, PartnerKind::PartnerWith(pia.def.index));

    assert_eq!(chandra.name, "Chandra the Found // Chandra Returns");
    assert_eq!(chandra.def.name(), "Chandra the Found");
    assert!(chandra.back_image && chandra.double_faced);
    assert_eq!(chandra.turns, [1, 0]);
    assert_eq!(chandra.def.faces[1].loyalty, Some(4));
    assert_eq!(
        chandra.text(),
        "Partner with Pia the Lost\n//\n+1: Add {R}{R}."
    );
    for name in [chandra.name, "Chandra the Found"] {
        assert_eq!(table.names[name], 1, "{name}");
    }

    // A word and a cost of an un-set are no reason to lose the card.
    assert_eq!(swarm.never, Some(Never::UnSet));
    assert_eq!(swarm.faces[0].type_line, "Creature \u{2014} Gizmo Rat");
    assert_eq!(swarm.def.copies, CopyLimit::UpTo(7));
    assert_eq!(swarm.def.commander, CommanderRule::NotEligible);

    assert_eq!(mine.never, Some(Never::Digital));
    assert_eq!(mine.produces(), "WGC");
}

/// The build decides what is missing, not the table: a card that got its
/// definition after the last run is gone without anybody writing the table.
#[test]
fn a_card_that_is_compiled_by_now_is_passed_over() {
    let table = read(LINES, |index| index.get() == 900_001).unwrap();
    assert_eq!(table.cards.len(), 3);
    assert!(!table.names.contains_key("Pia the Lost"));
}

#[test]
fn a_line_that_is_no_card_is_refused_and_not_skipped() {
    for line in ["", "one\ttwo", "x\t\tc\ts\to\t\t\t\tName\t\tLand\t\t"] {
        let text: &'static str = Box::leak(format!("{line}\n").into_boxed_str());
        assert!(read(text, |_| false).is_err(), "{line:?}");
    }
}

/// The two doors stay apart: what a game reads never answers with a card it
/// cannot play, and what a deck reads does.
#[test]
fn a_game_cannot_reach_a_card_without_a_definition() {
    assert!(all().len() > 1_000, "{} cards", all().len());
    for card in all() {
        let index = card.def.index;
        assert!(crate::by_index(index).is_none(), "{}", card.name);
        assert!(!crate::plays(index), "{}", card.name);
        assert!(crate::known(index).is_some(), "{}", card.name);
        assert!(crate::by_oracle_id(card.def.oracle_id).is_none());
        assert_eq!(
            crate::decks::known_by_name(card.name),
            Some(index),
            "{}: another card answers to its name",
            card.name
        );
        assert_eq!(crate::decks::by_name(card.name), None, "{}", card.name);
    }
}

/// Every card of the ledger is playable, in this table, or one of the few a
/// deck never holds. A card nobody can find is a card nobody can ask for.
///
/// When this fails, the ledger has grown: run `cargo xtask unbuilt`.
#[test]
fn every_card_of_the_ledger_is_found_or_left_out_for_a_reason() {
    let ante: Vec<&str> = include_str!("../../../../data/unplayable.tsv")
        .lines()
        .filter(|line| line.ends_with("\tante"))
        .filter_map(|line| line.split('\t').nth(1))
        .collect();
    assert_eq!(ante.len(), 9);
    for name in &ante {
        assert_eq!(crate::decks::known_by_name(name), None, "{name}");
    }
    let mut out = 0;
    for row in &baylee_cards_index::ROWS {
        if crate::known(row.index).is_none() {
            out += 1;
        }
    }
    // Nine ante cards, 216 rebalanced doubles of Alchemy, and the schemes,
    // vanguards, conspiracies, attractions and planes that are in no deck.
    assert!(
        (500..=620).contains(&out),
        "{out} ledger cards are neither playable nor in the table"
    );
}

/// The rows a builder gets: every card once, the playable ones first, and a
/// reason where a card will not come.
#[test]
fn a_builder_gets_every_card_once() {
    let every = every_row();
    assert_eq!(every.len(), rows().len() + all().len());
    let mut seen = std::collections::BTreeSet::new();
    assert!(every.iter().all(|card| seen.insert(card.index)));
    let row = |name: &str| {
        every
            .iter()
            .find(|card| card.english_name == name)
            .unwrap_or_else(|| panic!("{name}"))
    };
    let orb = row("Chaos Orb");
    assert_eq!(
        (orb.coverage, orb.never),
        ("unimplemented", Some("dexterity"))
    );
    assert!(!orb.plays() && orb.oracle_text.contains("flip"));
    assert_eq!(row("Shahrazad").never, Some("subgame"));
    assert_eq!(orb.scryfall_id, named("Chaos Orb").def.scryfall_id);
    assert!(row("Lightning Bolt").plays());
}

/// The price of the whole table in a build. Raise it knowingly.
const _: () = assert!(PACKED_BYTES < 520_000);

/// Cards of the published house decks that are still to be written. Take one
/// out with its card, and put none in.
const OWED: [&str; 3] = ["Goblin Welder", "Braided Net", "Carpet of Flowers"];

/// A game refuses a deck with a missing card, so the decks this game hands out
/// hold none but the [`OWED`] ones, not even a card that is only partly written.
#[test]
fn every_deck_that_ships_plays() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../data");
    let mut read = 0;
    let mut waiting = Vec::new();
    for folder in ["decks", "decks/showcase", "decks/eval"] {
        for entry in std::fs::read_dir(root.join(folder)).expect("the decks") {
            let path = entry.expect("a file").path();
            if path.extension().is_none_or(|end| end != "txt") {
                continue;
            }
            let text = std::fs::read_to_string(&path).expect("a deck");
            let deck = crate::decks::house_deck(&text)
                .unwrap_or_else(|why| panic!("{}: {why}", path.display()));
            let mut missing = deck.unplayable();
            missing.retain(|card| !OWED.contains(&crate::known(*card).unwrap().name()));
            if !missing.is_empty() {
                let why = crate::decks::unplayable_in_english(&missing);
                waiting.push(format!("{}: {why}", path.display()));
            }
            read += 1;
        }
    }
    assert!(read > 10, "{read} decks");
    let text = std::fs::read_to_string(root.join("acceptance-decks.txt")).expect("the decks");
    for name in crate::decks::acceptance_names(&text) {
        let deck = crate::decks::load_acceptance(&text, &name).expect("a deck");
        if !deck.unplayable().is_empty() {
            waiting.push(name);
        }
    }
    assert!(waiting.is_empty(), "{waiting:#?}");
}

/// The trainer's lists hold a card without a script and none the engine lacks;
/// a player's table takes neither.
#[test]
fn a_measured_list_may_hold_a_blank_card() {
    let lists = |card: &str| {
        let rows = [format!("4 {card}"), "36 Mountain".to_owned()];
        (
            crate::decks::measured_lines("A", &rows, &[], &[]).is_ok(),
            crate::decks::from_lines("A", &rows, &[], &[]).is_ok(),
        )
    };
    let blank = crate::all()
        .find(|card| card.coverage == baylee_cards_dsl::Coverage::Unimplemented)
        .expect("a card without a script");
    assert_eq!(lists(blank.name()), (true, false));
    assert_eq!(lists("Chaos Orb"), (false, false));
    assert_eq!(lists("Lightning Bolt"), (true, true));
}
