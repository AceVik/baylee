//! What the answer says of lists written here. The route itself, with its
//! tag and its limit, is `tests/e2e_bans.rs`.

use super::*;
use baylee_banlists::names;
use time::macros::date;
use uuid::Uuid;

fn oracle(name: &str) -> String {
    names::card(name).expect("a card").oracle_id.to_owned()
}

fn paper() -> PaperLists {
    let banned = |name: &str| (oracle(name), ListStatus::Banned);
    let restricted = |name: &str| (oracle(name), ListStatus::Restricted);
    PaperLists {
        lists: [
            (
                "vintage".to_owned(),
                vec![
                    banned("Contract from Below"),
                    banned("Chaos Orb"),
                    restricted("Sol Ring"),
                ],
            ),
            ("duel".to_owned(), vec![restricted("Edgar Markov")]),
            ("modern".to_owned(), vec![banned("Skullclamp")]),
        ]
        .into(),
        names: [(
            "aaaaaaaa-0000-4000-8000-000000000001".to_owned(),
            "Too New for the Ledger".to_owned(),
        )]
        .into(),
        changes: vec![
            VerdictChange {
                format: "duel".into(),
                oracle_id: oracle("Edgar Markov"),
                was: "legal".into(),
                now: "restricted".into(),
                seen: "2027-01-20".into(),
            },
            VerdictChange {
                format: "modern".into(),
                oracle_id: "aaaaaaaa-0000-4000-8000-000000000001".into(),
                was: "banned".into(),
                now: "legal".into(),
                seen: "2027-01-10".into(),
            },
        ],
        read: Some("2027-01-21".into()),
        history_from: Some("2026-12-25".into()),
        standard: None,
    }
}

fn trial() -> store::Change {
    store::Change {
        oracle_id: Uuid::parse_str(&oracle("Skullclamp")).unwrap(),
        was: "banned".into(),
        now: "trial".into(),
        since: Some(date!(2026 - 11 - 15)),
        until: Some(date!(2027 - 02 - 15)),
        seen: date!(2026 - 11 - 15),
        read_by: None,
    }
}

fn body(paper: &PaperLists) -> BansBody {
    assemble(paper, &List::compiled(), &[trial()], Some("2027-01-21"))
}

fn names(entries: &[BanEntry]) -> Vec<&str> {
    entries.iter().map(|entry| entry.name.as_str()).collect()
}

#[test]
fn each_format_says_its_list_and_its_changes() {
    let body = body(&paper());
    let keys: Vec<&str> = body.formats.iter().map(|f| f.key.as_str()).collect();
    assert_eq!(keys, ["modern", "vintage", "duel", "highlander"]);
    let format = |key: &str| body.formats.iter().find(|f| f.key == key).unwrap();

    let vintage = format("vintage");
    assert_eq!(names(&vintage.banned), ["Chaos Orb", "Contract from Below"]);
    assert_eq!(names(&vintage.restricted), ["Sol Ring"]);
    assert_eq!((vintage.changed.as_deref(), vintage.trial.len()), (None, 0));

    // Duel Commander bans it as a commander, whatever word the feed has.
    let duel = format("duel");
    assert_eq!(names(&duel.banned_as_commander), ["Edgar Markov"]);
    assert_eq!(
        duel.banned_as_commander[0].seen.as_deref(),
        Some("2027-01-20")
    );
    assert!(duel.restricted.is_empty());
    assert_eq!(duel.changed.as_deref(), Some("2027-01-20"));

    let highlander = format("highlander");
    assert_eq!(
        names(&highlander.trial),
        ["Sensei's Divining Top", "Skullclamp"]
    );
    assert_eq!(highlander.trial[1].until.as_deref(), Some("2027-02-15"));
    let group = |name: &str| {
        let entry = highlander.banned.iter().find(|entry| entry.name == name);
        entry.expect("banned").group.as_deref()
    };
    assert_eq!(group("Sol Ring"), None);
    assert_eq!(group("Chaos Orb"), Some("dexterity"));
    assert_eq!(group("Crusade"), Some("policy"));
    assert_eq!(group("Contract from Below"), Some("category"));
    assert_eq!(highlander.changed.as_deref(), Some("2026-11-15"));
    assert_eq!(
        highlander.deck,
        Some(DeckSize {
            cards: 100,
            exact: false,
            copies: 1,
            sideboard: 0
        })
    );

    let said: Vec<_> = body
        .changes
        .iter()
        .map(|c| {
            (
                c.format.as_str(),
                c.name.as_str(),
                c.was.as_str(),
                c.now.as_str(),
            )
        })
        .collect();
    assert_eq!(
        said,
        [
            ("duel", "Edgar Markov", "legal", "banned_as_commander"),
            ("modern", "Too New for the Ledger", "banned", "legal"),
            ("highlander", "Skullclamp", "banned", "trial"),
        ]
    );
}

#[test]
fn a_gateway_without_a_catalog_says_the_councils_list() {
    let body = body(&PaperLists::default());
    assert_eq!(body.formats.len(), 1);
    assert_eq!(body.formats[0].key, "highlander");
    assert_eq!(body.formats[0].banned.len(), 33);
    assert_eq!(body.changes.len(), 1);
}

/// A reader that keeps a format by its version reads it again when a card
/// moved, and not because a day went by.
#[test]
fn a_formats_version_moves_with_its_list_alone() {
    let first = body(&paper());
    let mut later = paper();
    later.read = Some("2027-01-22".into());
    let read_again = body(&later);
    assert_ne!(first.version, read_again.version, "it says another day");
    let versions = |body: &BansBody| -> Vec<String> {
        body.formats.iter().map(|f| f.version.clone()).collect()
    };
    assert_eq!(versions(&first), versions(&read_again));
    later
        .lists
        .get_mut("modern")
        .unwrap()
        .push((oracle("Mind Stone"), ListStatus::Banned));
    let banned = body(&later);
    let moved: Vec<bool> = versions(&first)
        .iter()
        .zip(versions(&banned))
        .map(|(a, b)| *a != b)
        .collect();
    assert_eq!(moved, [true, false, false, false]);
}

#[test]
fn every_format_has_a_name_a_rule_and_a_page() {
    for key in PAPER_FORMATS {
        assert_ne!(english_name(key), key);
        assert!(rule(key, None).ends_with('.'), "{key}");
        assert!(official(key).unwrap().url.starts_with("https://"), "{key}");
    }
    let sets = ("Old Set".to_owned(), "New Set".to_owned());
    assert_eq!(
        rule("standard", Some(&sets)),
        "Cards from the sets Old Set to New Set, except the banned ones."
    );
}
