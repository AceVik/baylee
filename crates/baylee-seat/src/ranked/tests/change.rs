use super::*;
use crate::deckbuild::history::Game;
use crate::ranked::tests::{Scratch, facts};
use baylee_client_core::cardquery::PoolSet;

fn rules() -> DeckChanges {
    DeckChanges {
        after_loss: 1,
        after_drop: 3,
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
    let about = |what: Option<&str>| About {
        deck: [1; 16],
        base: 2,
        chronicle: at.clone(),
        what: what.map(str::to_owned),
    };
    note(&about(Some("game 5")), "asked", Vec::new());
    assert!(
        due(&at, Format::Standard, 2, &today),
        "an exchange out of the reserve is no look"
    );
    note(&about(None), "asked", Vec::new());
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
            after_loss: 1,
            after_drop: 3,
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

fn list(cards: &[(u16, &str)], reserve: &[&str]) -> DeckList {
    let card = |count: u16, name: &str| DeckCard {
        count,
        name: name.to_owned(),
        section: Section::Main,
    };
    DeckList {
        deck: SetupDeck {
            id: [1; 16],
            version: 2,
            format: Format::Standard,
            name: "Green".into(),
            exchanges: 1,
        },
        cards: cards.iter().map(|(n, name)| card(*n, name)).collect(),
        reserve: reserve.iter().map(|name| card(4, name)).collect(),
    }
}

/// A card that the fresh facts do not let in is named, and the same deck
/// with a legal card in its place passes the host's check.
#[test]
fn a_deck_a_ban_list_refuses_is_made_allowed_again() {
    let facts = printed(&[("Grizzly Bears", 0), ("Forest", 0)], &["m10"]);
    let checker = Checker::new(&facts);
    let now = facts::now_utc();
    let list = list(
        &[(56, "Forest"), (4, "Lightning Bolt")],
        &["Grizzly Bears", "Shock"],
    );
    let banned = unplayable(&list, &checker, &now);
    assert_eq!(banned, ["Lightning Bolt"]);
    assert!(allowed_now(&list, &list.cards, None, Some(&facts)).is_err());
    let allowed: Vec<DeckCard> = list
        .reserve
        .iter()
        .filter(|card| plays(&card.name, Format::Standard, &checker, &now))
        .cloned()
        .collect();
    assert_eq!(allowed.len(), 1, "Shock is not legal under these facts");
    let bears = r#"{"in":["Grizzly Bears","Grizzly Bears","Grizzly Bears","Grizzly Bears"]}"#;
    let changed = words::repaired(&list, &banned, &allowed, bears).unwrap();
    assert_eq!(
        allowed_now(&list, &changed.cards, None, Some(&facts)),
        Ok(())
    );
    let forbidding = DeckChanges {
        forbidden: vec!["Grizzly Bears".into()],
        ..rules()
    };
    assert!(allowed_now(&list, &changed.cards, Some(&forbidding), Some(&facts)).is_err());
    assert!(ban_list(Format::Standard, &checker, &now).starts_with("Standard allows only"));
}

/// The same ban list asks a model twice at most, the same match once.
#[test]
fn a_model_is_asked_once_about_one_thing() {
    let scratch = Scratch::new();
    let about = |what: &str| About {
        deck: [1; 16],
        base: 2,
        chronicle: scratch.0.join("deck"),
        what: Some(what.to_owned()),
    };
    let one = about("list a");
    assert_eq!(tried(&one.chronicle, 2, "list a"), 0);
    note(&one, "asked", Vec::new());
    note(&one, "refused", Vec::new());
    assert_eq!(tried(&one.chronicle, 2, "list a"), 1);
    assert_eq!(tried(&one.chronicle, 2, "list b"), 0);
    assert_eq!(tried(&one.chronicle, 3, "list a"), 0);
    note(&about("game 7"), "changed", vec!["Shock".into()]);
    assert_eq!(attempts(&one.chronicle).last().unwrap().out, ["Shock"]);
}
