//! The showcase decks' rule: which printing may appear in a published picture.
use super::showcase::{self, Deck, Zone};
use super::{bulk, repo};
use serde_json::{Value, json};
use std::collections::{BTreeMap, BTreeSet};
use std::fmt::Write as _;
use std::io::Cursor;

// Real printings, as Scryfall's bulk data carried them on 18.12.2026.
const FOREST: &str = "b34bb2dc-c1af-4d77-b0b3-a0fb342a5fc6";
const MOUNTAIN: &str = "a3fb7228-e76b-4e96-a40e-20b5fed75685";
const SOL_RING: &str = "6ad8011d-3471-4369-9d68-b264cc027487";
/// The registry's Forest: Star Trek.
const TRK_FOREST: &str = "dce15387-4114-4b3e-91aa-5b42b45c44ac";
/// The registry's Mountain: Marvel's Darkhold Destiny.
const MDD_MOUNTAIN: &str = "85177bd7-6c50-48da-b692-ae5fe7bd357c";
/// The registry's Sol Ring: Marvel Super Heroes Commander.
const MSC_SOL_RING: &str = "91fdb56b-54d5-4272-8319-505ff987fe9b";
/// John Avon's Forest in Magic 2015.
const M15_FOREST: &str = "283d6124-1678-46b1-a12a-69644c689e29";
/// Sol Ring in Commander 2021.
const C21_SOL_RING: &str = "4cbc6901-6a4a-4d0a-83ea-7eefa3b35021";
/// Dan Frazier's Sol Ring in a Secret Lair drop, which Scryfall does not
/// mark Universes Beyond.
const SLD_SOL_RING: &str = "27ea0aa3-30c0-4eb4-b262-ce70781277ce";

#[allow(clippy::too_many_arguments)]
fn printing(id: &str, oracle: &str, name: &str, set: &str, set_name: &str, number: &str) -> Value {
    json!({"id": id, "oracle_id": oracle, "name": name, "lang": "en", "set": set,
        "set_name": set_name, "set_type": "expansion", "collector_number": number,
        "digital": false, "promo": false, "image_status": "highres_scan",
        "image_uris": {"normal": "https://example.invalid/x.jpg"}, "artist": "An Artist",
        "frame": "2015", "border_color": "black", "released_at": "2014-07-18"})
}
fn ub(mut c: Value) -> Value {
    c["promo_types"] = json!(["universesbeyond"]);
    c
}
fn with(mut c: Value, key: &str, value: Value) -> Value {
    c[key] = value;
    c
}
fn trk_forest() -> Value {
    ub(printing(
        TRK_FOREST,
        FOREST,
        "Forest",
        "trk",
        "Star Trek",
        "325",
    ))
}
fn mdd_mountain() -> Value {
    ub(printing(
        MDD_MOUNTAIN,
        MOUNTAIN,
        "Mountain",
        "mdd",
        "Marvel: Darkhold Destiny",
        "298",
    ))
}
fn msc_sol_ring() -> Value {
    let c = printing(
        MSC_SOL_RING,
        SOL_RING,
        "Sol Ring",
        "msc",
        "Marvel Super Heroes Commander",
        "211",
    );
    with(c, "promo_types", json!(["surgefoil", "universesbeyond"]))
}
fn m15_forest() -> Value {
    printing(M15_FOREST, FOREST, "Forest", "m15", "Magic 2015", "266")
}
fn c21_sol_ring() -> Value {
    with(
        printing(
            C21_SOL_RING,
            SOL_RING,
            "Sol Ring",
            "c21",
            "Commander 2021",
            "263",
        ),
        "set_type",
        json!("commander"),
    )
}
fn sld_sol_ring() -> Value {
    with(
        printing(
            SLD_SOL_RING,
            SOL_RING,
            "Sol Ring",
            "sld",
            "Secret Lair Drop",
            "1074",
        ),
        "set_type",
        json!("box"),
    )
}
fn refused(oracle: &str, c: &Value, word: &str) -> bool {
    showcase::refusals(oracle, c)
        .iter()
        .any(|w| w.contains(word))
}

#[test]
fn a_star_trek_basic_is_refused() {
    assert!(refused(FOREST, &trk_forest(), "Universes Beyond"));
}

#[test]
fn a_darkhold_destiny_basic_is_refused() {
    assert!(refused(MOUNTAIN, &mdd_mountain(), "Universes Beyond"));
}

#[test]
fn a_marvel_commander_staple_is_refused() {
    assert!(refused(SOL_RING, &msc_sol_ring(), "Universes Beyond"));
}

/// The three are refused by the site's rule itself, not by a copy of it:
/// with the promo type gone each is still refused by its set code alone.
#[test]
fn the_rule_is_the_sites_own() {
    for (oracle, c) in [
        (FOREST, trk_forest()),
        (MOUNTAIN, mdd_mountain()),
        (SOL_RING, msc_sol_ring()),
    ] {
        let bare = with(c, "promo_types", Value::Null);
        assert!(bulk::universes_beyond(&bare));
        assert!(refused(oracle, &bare, "Universes Beyond"));
    }
    let stamped = with(m15_forest(), "security_stamp", json!("triangle"));
    assert!(refused(FOREST, &stamped, "Universes Beyond"));
}

#[test]
fn a_classic_basic_and_a_commander_staple_pass() {
    assert_eq!(
        showcase::refusals(FOREST, &m15_forest()),
        Vec::<String>::new()
    );
    assert_eq!(
        showcase::refusals(SOL_RING, &c21_sol_ring()),
        Vec::<String>::new()
    );
}

#[test]
fn a_printing_of_another_card_is_refused() {
    assert!(refused(MOUNTAIN, &m15_forest(), "another card"));
}

#[test]
fn a_secret_lair_printing_is_refused_though_not_marked_universes_beyond() {
    let c = sld_sol_ring();
    assert!(!bulk::universes_beyond(&c));
    assert!(refused(SOL_RING, &c, "Secret Lair"));
    let renamed = with(
        with(c21_sol_ring(), "set", json!("zzz")),
        "set_name",
        json!("Secret Lair x Later"),
    );
    assert!(refused(SOL_RING, &renamed, "Secret Lair"));
}

/// A printing under another name (Ikoria's Godzilla series, a crossover's
/// flavor name) is refused, though Scryfall marks it no Universes Beyond card.
#[test]
fn a_printing_under_another_name_is_refused() {
    let godzilla = with(c21_sol_ring(), "flavor_name", json!("Mechagodzilla's Core"));
    assert!(!bulk::universes_beyond(&godzilla));
    assert!(refused(SOL_RING, &godzilla, "another name"));
    let face = with(
        c21_sol_ring(),
        "card_faces",
        json!([{"name": "Sol Ring", "flavor_name": "A Ring of Somewhere"}]),
    );
    assert!(refused(SOL_RING, &face, "another name"));
}

#[test]
fn a_printing_without_its_picture_or_artist_is_refused() {
    let base = m15_forest();
    let mut no_image = base.clone();
    no_image.as_object_mut().unwrap().remove("image_uris");
    assert!(refused(FOREST, &no_image, "no scanned picture"));
    let placeholder = with(base.clone(), "image_status", json!("placeholder"));
    assert!(refused(FOREST, &placeholder, "no scanned picture"));
    let mut no_artist = base.clone();
    no_artist.as_object_mut().unwrap().remove("artist");
    assert!(refused(FOREST, &no_artist, "artist"));
    assert!(refused(
        FOREST,
        &with(base.clone(), "lang", json!("de")),
        "English"
    ));
    assert!(refused(
        FOREST,
        &with(base.clone(), "digital", json!(true)),
        "online"
    ));
    assert!(refused(
        FOREST,
        &with(base.clone(), "set_type", json!("memorabilia")),
        "playable"
    ));
    assert!(refused(
        FOREST,
        &with(base, "oversized", json!(true)),
        "playable"
    ));
}

#[test]
fn a_card_that_makes_a_token_is_refused() {
    let parts = json!([{"object": "related_card", "component": "token", "name": "Soldier"}]);
    assert!(refused(
        SOL_RING,
        &with(c21_sol_ring(), "all_parts", parts),
        "Soldier"
    ));
    let text = json!("{T}: Create a 1/1 white Soldier creature token.");
    assert!(refused(
        SOL_RING,
        &with(c21_sol_ring(), "oracle_text", text),
        "token"
    ));
    // A combo piece is not a token (the Star Trek Forest has two).
    let combo = json!([{"object": "related_card", "component": "combo_piece", "name": "Forest"}]);
    assert!(!refused(
        SOL_RING,
        &with(c21_sol_ring(), "all_parts", combo),
        "token"
    ));
}

/// A copy is drawn as the copied card in the registry's printing, so a card
/// that makes one is refused.
#[test]
fn a_card_that_copies_is_refused() {
    let text =
        json!("Copy target instant or sorcery spell. You may choose new targets for the copy.");
    assert!(refused(
        SOL_RING,
        &with(c21_sol_ring(), "oracle_text", text),
        "copies"
    ));
}

fn deck(text: &str) -> Deck {
    showcase::parse("test", text).unwrap()
}
fn why(text: &str) -> Vec<String> {
    showcase::offline(&deck(text))
        .into_iter()
        .map(|p| p.why)
        .collect()
}

#[test]
fn the_file_reads_as_a_house_deck() {
    let d = deck(&format!(
        "# a note\n[deck:Test]\n1 Sol Ring (C21) 263 scryfall={C21_SOL_RING}\n\
         59 Forest (M15) 266 scryfall={M15_FOREST}\n[sideboard]\n1 Forest (M15) 266 scryfall={M15_FOREST}\n"
    ));
    assert_eq!(d.name, "Test");
    assert_eq!(d.lines.len(), 3);
    assert_eq!(d.lines[1].at, 4);
    assert_eq!(d.lines[2].zone, Zone::Sideboard);
    assert!(d.commanders.is_empty());
    assert_eq!(showcase::offline(&d), vec![]);
    assert!(
        showcase::parse("t", "1 Forest\n").is_err(),
        "a row before the header"
    );
    assert!(
        showcase::parse("t", "[deck:A]\n[maybe]\n").is_err(),
        "an unknown section"
    );
}

#[test]
fn a_row_without_a_pinned_printing_is_a_problem() {
    let w = why("[deck:T]\n60 Forest\n");
    assert!(w.iter().any(|w| w.contains("pins no printing")), "{w:?}");
    let w = why("[deck:T]\n60 Forest scryfall=dce15387-4114-4b3e-91aa-5b42b45c44ac\n");
    assert!(w.iter().any(|w| w.contains("names no (SET)")), "{w:?}");
}

#[test]
fn a_crossover_or_secret_lair_set_code_is_a_problem_offline() {
    let w = why(&format!(
        "[deck:T]\n60 Forest (TRK) 325 scryfall={TRK_FOREST}\n"
    ));
    assert!(w.iter().any(|w| w.contains("Universes Beyond")), "{w:?}");
    let w = why(&format!(
        "[deck:T]\n59 Forest (M15) 266 scryfall={M15_FOREST}\n1 Sol Ring (SLD) 1074 scryfall={SLD_SOL_RING}\n"
    ));
    assert!(w.iter().any(|w| w.contains("Secret Lair")), "{w:?}");
}

#[test]
fn a_commander_needs_its_own_row_and_the_deck_a_hundred_cards() {
    let w = why(&format!(
        "[deck:T]\n99 Forest (M15) 266 scryfall={M15_FOREST}\n[commander]\nSol Ring\n"
    ));
    assert!(w.iter().any(|w| w.contains("no row of its own")), "{w:?}");
    assert!(w.iter().any(|w| w.contains("holds 99 cards")), "{w:?}");
    let w = why(&format!(
        "[deck:T]\n40 Forest (M15) 266 scryfall={M15_FOREST}\n"
    ));
    assert!(w.iter().any(|w| w.contains("at least 60")), "{w:?}");
}

fn bulk_text(cards: &[Value]) -> String {
    let mut body = String::new();
    for c in cards {
        writeln!(body, "{c}").unwrap();
    }
    body
}

#[test]
fn the_check_holds_every_pin_to_its_payload() {
    let text = format!(
        "[deck:T]\n1 Sol Ring (C21) 263 scryfall={C21_SOL_RING}\n59 Forest (TRK) 325 scryfall={TRK_FOREST}\n"
    );
    let decks = vec![deck(&text)];
    let all = [
        trk_forest(),
        m15_forest(),
        c21_sol_ring(),
        sld_sol_ring(),
        msc_sol_ring(),
    ];
    let ids = BTreeSet::from([C21_SOL_RING.to_owned(), TRK_FOREST.to_owned()]);
    let oracles = BTreeSet::from([FOREST.to_owned(), SOL_RING.to_owned()]);
    let scan = showcase::scan(Cursor::new(bulk_text(&all)), &ids, &oracles).unwrap();
    // The allowed printings are the M15 Forest and the C21 Sol Ring only.
    assert_eq!(
        scan.allowed[FOREST]
            .iter()
            .map(|c| c.id.as_str())
            .collect::<Vec<_>>(),
        [M15_FOREST]
    );
    assert_eq!(
        scan.allowed[SOL_RING]
            .iter()
            .map(|c| c.id.as_str())
            .collect::<Vec<_>>(),
        [C21_SOL_RING]
    );
    let pool = BTreeMap::from([
        (FOREST.to_owned(), "implemented".to_owned()),
        (SOL_RING.to_owned(), "generated".to_owned()),
    ]);
    let problems: Vec<String> = showcase::problems(&decks, &pool, &scan)
        .iter()
        .map(ToString::to_string)
        .collect();
    assert!(
        problems
            .iter()
            .any(|p| p.contains(":3:") && p.contains("Universes Beyond")),
        "{problems:?}"
    );
    assert!(
        problems
            .iter()
            .any(|p| p.contains(":2:") && p.contains("generated in the pool")),
        "{problems:?}"
    );
    // A pin the bulk data does not hold, and a row whose set disagrees.
    let wrong = format!(
        "[deck:T]\n1 Sol Ring (C21) 264 scryfall={C21_SOL_RING}\n59 Forest (M15) 266 scryfall=00000000-0000-4000-8000-000000000000\n"
    );
    let problems: Vec<String> = showcase::problems(&[deck(&wrong)], &pool, &scan)
        .iter()
        .map(ToString::to_string)
        .collect();
    assert!(
        problems
            .iter()
            .any(|p| p.contains("not in Scryfall's bulk data")),
        "{problems:?}"
    );
    assert!(
        problems.iter().any(|p| p.contains("says (C21) 264")),
        "{problems:?}"
    );
}

#[test]
fn pinning_writes_the_best_allowed_printing_and_keeps_the_rest_of_the_file() {
    let plain = with(m15_forest(), "released_at", json!("2014-07-18"));
    let newer = with(
        with(
            printing(
                "11111111-1111-4111-8111-111111111111",
                FOREST,
                "Forest",
                "zzz",
                "Newer",
                "9",
            ),
            "released_at",
            json!("2025-01-01"),
        ),
        "promo",
        json!(true),
    );
    let older = with(
        printing(
            "22222222-2222-4222-8222-222222222222",
            FOREST,
            "Forest",
            "yyy",
            "Older",
            "1",
        ),
        "frame",
        json!("1993"),
    );
    let scan = showcase::scan(
        Cursor::new(bulk_text(&[trk_forest(), newer, older, plain])),
        &BTreeSet::new(),
        &BTreeSet::from([FOREST.to_owned()]),
    )
    .unwrap();
    let text = "# keep me\n[deck:T]\n60 Forest\n";
    let (out, changed) = showcase::pin(text, &deck(text), &scan);
    assert_eq!(changed, 1);
    assert_eq!(
        out,
        format!("# keep me\n[deck:T]\n60 Forest (M15) 266 scryfall={M15_FOREST}\n")
    );
}

/// The repository's own decks: four Commander decks for a ring and two duel
/// decks, every row pinned outside the crossover and Secret Lair sets.
#[test]
fn the_showcase_decks_pass_offline() {
    let decks = showcase::read_all(&repo()).unwrap();
    for d in &decks {
        assert_eq!(showcase::offline(d), vec![], "{}", d.key);
    }
    let commander = decks.iter().filter(|d| !d.commanders.is_empty()).count();
    assert_eq!((commander, decks.len() - commander), (4, 2));
}
