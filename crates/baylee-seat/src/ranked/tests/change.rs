use super::*;
use crate::deckbuild::history::Game;
use crate::ranked::tests::{Scratch, facts};
use baylee_client_core::cardquery::PoolSet;

fn rules() -> DeckChanges {
    DeckChanges {
        cards_per_day: 4,
        colours: None,
        sets: Vec::new(),
        forbidden: Vec::new(),
    }
}

fn index(name: &str) -> u32 {
    baylee_cards::decks::by_name(name)
        .expect("a pool card")
        .get()
}

/// Facts under which these cards are legal in Standard, each printed in
/// the set at its place.
fn printed(cards: &[(&str, u32)], sets: &[&str]) -> Facts {
    let mut facts = facts("l", Vec::new());
    facts.pool.sets = sets
        .iter()
        .map(|code| PoolSet {
            code: (*code).to_owned(),
            ..PoolSet::default()
        })
        .collect();
    let mut rows: Vec<Vec<u32>> = cards
        .iter()
        .map(|(name, set)| vec![index(name), 0, set * 8])
        .collect();
    rows.sort();
    facts.pool.cards = rows;
    facts
}

/// The pool a model may take from is the rules' pool: its colours with the
/// colourless cards, its sets, and nothing forbidden.
#[test]
fn the_pool_keeps_to_the_administrators_rules() {
    let facts = printed(
        &[
            ("Grizzly Bears", 0),
            ("Lightning Bolt", 0),
            ("Ornithopter", 1),
            ("Forest", 1),
        ],
        &["m10", "m11"],
    );
    let checker = Checker::new(&facts);
    let names = |rules: &DeckChanges| -> Vec<String> {
        pool_within(rules, &checker, Format::Standard, "2026-12-01T00:00:00Z")
            .cards()
            .iter()
            .map(|card| card.name.clone())
            .collect()
    };
    assert_eq!(
        names(&rules()),
        ["Forest", "Grizzly Bears", "Lightning Bolt", "Ornithopter"]
    );
    let green = DeckChanges {
        colours: Some("G".into()),
        ..rules()
    };
    assert_eq!(names(&green), ["Forest", "Grizzly Bears", "Ornithopter"]);
    let old = DeckChanges {
        sets: vec!["m10".into()],
        ..rules()
    };
    assert_eq!(names(&old), ["Grizzly Bears", "Lightning Bolt"]);
    let no_bears = DeckChanges {
        forbidden: vec!["grizzly bears".into()],
        ..rules()
    };
    assert_eq!(
        names(&no_bears),
        ["Forest", "Lightning Bolt", "Ornithopter"]
    );
    assert_eq!(
        forbidden(&no_bears)
            .into_iter()
            .map(CardIndex::get)
            .collect::<Vec<_>>(),
        [index("Grizzly Bears")]
    );
}

/// A deck is looked at after enough games with the version in force, and
/// once a day.
#[test]
fn a_deck_is_due_after_its_games_and_once_a_day() {
    let scratch = Scratch::new();
    let at = scratch.0.join("deck");
    let game = |version| Game {
        at: "2026-12-01T10:00:00Z".into(),
        version,
        result: "won".into(),
        turns: None,
        elo: None,
        delta: None,
        opponent: None,
        note: None,
    };
    let today = facts::now_utc();
    for played in 0..GAMES_FIRST {
        assert!(!due(&at, Format::Standard, 2, &today), "{played} games");
        history::record_game(&at, Format::Standard, &game(1)).unwrap();
        history::record_game(&at, Format::Standard, &game(2)).unwrap();
    }
    assert!(due(&at, Format::Standard, 2, &today));
    assert!(
        !due(&at, Format::Standard, 3, &today),
        "a new version starts anew"
    );
    note(&at, 2, "asked");
    assert!(!due(&at, Format::Standard, 2, &today));
    assert!(due(&at, Format::Standard, 2, "2099-01-01T00:00:00Z"));
}

/// Central keeps one line without a link; a note that is none is not a
/// reason to lose the change.
#[test]
fn a_note_becomes_a_line_central_keeps() {
    use baylee_account::ranked::ai::setup::valid_note;
    assert_eq!(
        one_line("More removal.\n\nLess lands. "),
        "More removal. Less lands."
    );
    for note in [
        "",
        "\n\u{202E}",
        "see https://a.test/x",
        &"long ".repeat(400),
    ] {
        let line = one_line(note);
        assert!(valid_note(&line), "{line}");
    }
}

/// The model is told every rule it is held to.
#[test]
fn the_rules_are_told_in_words() {
    let told = told(
        &DeckChanges {
            cards_per_day: 6,
            colours: Some("UR".into()),
            sets: vec!["m11".into()],
            forbidden: vec!["Sol Ring".into()],
        },
        3,
    );
    for said in ["3 cards out and 3 in", "U, R", "M11", "Sol Ring"] {
        assert!(told.contains(said), "{told}");
    }
}
