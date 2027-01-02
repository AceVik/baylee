//! Commander precons somebody asked for, imported from the file as a player
//! pastes it and played against themselves by the house.

use baylee_ai::{AIProfile, HeuristicAgent};
use baylee_cards::decks;
use baylee_cards_dsl::Coverage;
use baylee_gamehost::{RegistryLookup, harness};

/// Cards of these decks that are being written on another branch. A card that
/// is not here and not in the pool fails the test.
const ON_THEIR_WAY: &[&str] = &["Summary Dismissal"];

fn import(file: &str) -> decks::LoadedDeck {
    let path = format!(
        "{}/../../data/decks/precon/{file}.txt",
        env!("CARGO_MANIFEST_DIR")
    );
    let text = std::fs::read_to_string(&path).expect("the precon file");
    let Ok(baylee_deckio::Import::Read { read, .. }) = baylee_deckio::import(&text) else {
        panic!("{file} reads");
    };
    let stored = read.document.stored();
    let (known, missing): (Vec<_>, Vec<_>) = stored.cards.iter().partition(|row| {
        decks::by_name(&row.name)
            .and_then(baylee_cards::by_index)
            .is_some_and(|card| {
                matches!(card.coverage, Coverage::Implemented | Coverage::Generated)
            })
    });
    let missing: Vec<&str> = missing
        .iter()
        .map(|row| row.name.as_str())
        .filter(|name| !ON_THEIR_WAY.contains(name))
        .collect();
    assert_eq!(missing, Vec::<&str>::new(), "{file}");
    assert!(
        stored
            .commanders
            .iter()
            .all(|name| decks::by_name(name).is_some())
    );
    let rows: Vec<String> = known
        .iter()
        .map(|row| format!("{} {}", row.count, row.name))
        .collect();
    let deck = decks::from_lines(file, &rows, &[], &stored.commanders).expect("the deck loads");
    let cards: u32 = stored.cards.iter().map(|row| row.count).sum();
    assert_eq!(cards, 100, "{file}: a Commander deck");
    assert_eq!(deck.commanders.len(), 1);
    deck
}

#[test]
fn tricky_terrain_is_complete_and_plays() {
    import("M3C/tricky-terrain-collector-s-edition");
    let deck = import("M3C/tricky-terrain");
    for (seed, seats) in [(3, 2), (4, 2), (5, 4)] {
        let preset = decks::preset_for_all(seed, &vec![&deck; seats]);
        let agents = vec![HeuristicAgent::new(AIProfile::default()); seats];
        let report = harness::play_report(RegistryLookup, &preset, &agents, 30_000);
        assert!(
            report.finished(),
            "seed {seed}: {:?} on turn {}; {:?}",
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
            "seed {seed}: an answer the house had to be helped with"
        );
    }
}
