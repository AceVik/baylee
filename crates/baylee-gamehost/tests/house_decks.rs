//! The decks the house brings along: every card of them has its rules, since a
//! table refuses a deck with one that hasn't, and the house plays them to the
//! end.

use baylee_ai::{AIProfile, HeuristicAgent};
use baylee_cards::decks;
use baylee_cards_dsl::Coverage;
use baylee_gamehost::{RegistryLookup, harness};

/// Every deck of `data/decks`, by the name of its file.
fn house_decks() -> Vec<(String, decks::LoadedDeck)> {
    let folder = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../data/decks");
    let mut found: Vec<_> = std::fs::read_dir(folder)
        .expect("the folder of decks")
        .map(|entry| entry.expect("an entry").path())
        .filter(|path| path.extension().is_some_and(|e| e == "txt"))
        .map(|path| {
            let name = path.file_stem().expect("a name").to_string_lossy();
            let text = std::fs::read_to_string(&path).expect("the deck file");
            let deck = decks::house_deck(&text).expect("the deck loads");
            (name.into_owned(), deck)
        })
        .collect();
    found.sort_by(|a, b| a.0.cmp(&b.0));
    found
}

fn play(what: &str, seed: u64, seats: &[&decks::LoadedDeck]) {
    let mut preset = decks::preset_for_all(seed, seats);
    preset.house_rules.rules_revision = baylee_core::preset::RULES_REVISION;
    let agents = vec![HeuristicAgent::new(AIProfile::default()); seats.len()];
    let report = harness::play_report(RegistryLookup, &preset, &agents, 30_000);
    assert!(
        report.finished(),
        "{what}, seed {seed}: {:?} on turn {}; {:?}",
        report.halt,
        report.turn,
        report.trail
    );
    assert!(
        report
            .tally
            .iter()
            // An attack past Propaganda may be refused for its cost.
            .all(|t| t.fallbacks + t.refused_other == 0),
        "{what}, seed {seed}: an answer the house had to be helped with"
    );
}

#[test]
fn every_house_deck_is_complete_and_plays_against_itself() {
    let found = house_decks();
    let without_rules: Vec<String> = found
        .iter()
        .flat_map(|(name, deck)| {
            deck.main
                .iter()
                .chain(&deck.commanders)
                .chain(&deck.sideboard)
                .map(move |entry| (name, entry.index))
        })
        .filter_map(|(name, card)| {
            let card = baylee_cards::by_index(card).expect("a card of the pool");
            (!matches!(card.coverage, Coverage::Implemented | Coverage::Generated))
                .then(|| format!("{name}: {}", card.faces[0].name))
        })
        .collect();
    assert_eq!(without_rules, Vec::<String>::new());
    for (name, deck) in &found {
        play(name, 21, &[deck, deck]);
    }
}

/// Goblin Welder, Braided Net and Carpet of Flowers sit in these two. Each of
/// them opens some of the games.
#[test]
fn breya_and_kenrith_play_each_other_to_the_end() {
    let found = house_decks();
    let named = |name: &str| &found.iter().find(|(n, _)| n == name).expect(name).1;
    let (breya, kenrith) = (named("breya"), named("kenrith"));
    for (seed, seats) in [
        (11, [breya, kenrith]),
        (12, [kenrith, breya]),
        (13, [breya, kenrith]),
        (14, [kenrith, breya]),
    ] {
        play("Breya and Kenrith", seed, &seats);
    }
    play("all four", 15, &[breya, kenrith, breya, kenrith]);
}
