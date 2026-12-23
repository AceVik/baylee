#[test]
fn flashback_validation_reads_both_spellings_and_mixed_costs() {
    for (name, printed) in [
        ("Moment's Peace", "Flashback {2}{G} (Then exile it.)"),
        (
            "Acorn Harvest",
            "Flashback—{1}{G}, Pay 3 life. (Then exile it.)",
        ),
        (
            "Crippling Fatigue",
            "Flashback—{1}{B}, Pay 3 life. (Then exile it.)",
        ),
        (
            "Deep Analysis",
            "Flashback—{1}{U}, Pay 3 life. (Then exile it.)",
        ),
        ("Lava Dart", "Flashback—Sacrifice a Mountain."),
    ] {
        let def = baylee_cards::decks::by_name(name)
            .and_then(baylee_cards::by_index)
            .expect("registered flashback fixture");
        let payload = serde_json::json!({ "oracle_text": printed });
        let mut problems = 0;
        super::check_card::check_flashback_matches_the_printing(
            "fixture",
            def,
            &payload,
            &mut problems,
        );
        assert_eq!(problems, 0, "{name}: {printed}");
    }
}

#[test]
fn flashback_validation_rejects_missing_and_additional_mana() {
    for (name, printed) in [
        ("Acorn Harvest", "Flashback—{1}{U}, Pay 3 life."),
        ("Acorn Harvest", "Flashback—Pay 3 life."),
        ("Lava Dart", "Flashback—{R}, Sacrifice a Mountain."),
    ] {
        let def = baylee_cards::decks::by_name(name)
            .and_then(baylee_cards::by_index)
            .expect("registered flashback fixture");
        let payload = serde_json::json!({ "oracle_text": printed });
        let mut problems = 0;
        super::check_card::check_flashback_matches_the_printing(
            "fixture",
            def,
            &payload,
            &mut problems,
        );
        assert_eq!(problems, 1, "{name}: {printed}");
    }
}

/// Every deck a dev table names is found in one of the two files; the
/// owner's play decks sit down with what the pool has, their printings
/// stripped in the file a bridge reads, and the acceptance decks lose
/// nothing.
#[test]
fn a_dev_table_finds_decks_in_both_files() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .parent()
        .expect("xtask lives in <workspace>/xtask");
    let names = super::table_deck_names(root);
    for name in [
        "Allytifact",
        "Victory",
        "Euro-Highlander",
        "Schwarzrand",
        "Weltenbaum",
    ] {
        assert!(names.iter().any(|n| n == name), "{name} in {names:?}");
        let deck = super::table_deck(root, name).unwrap();
        let acceptance = name == "Allytifact" || name == "Victory";
        assert_eq!(deck.acceptance, acceptance, "{name}");
        if acceptance {
            assert!(deck.missing.is_empty(), "{name}: {:?}", deck.missing);
        }
        let text = deck.text();
        assert!(
            !text.contains(" [de]") && !text.contains(" (IKO) "),
            "{name}"
        );
        // The file a bridge gets is read whole, as `baylee-seat --deck`
        // reads it.
        let Ok(baylee_deckio::Import::Read { read, .. }) = baylee_deckio::import(&text) else {
            panic!("{name}: the bridge's file does not read as a deck");
        };
        assert!(read.skipped.is_empty(), "{name}: {:?}", read.skipped);
        let stored = read.document.stored();
        assert_eq!(stored.name.as_deref(), Some(name));
        assert_eq!(
            !stored.commanders.is_empty(),
            deck.body["commander"].is_string()
        );
    }
    assert!(super::table_deck(root, "Nope").is_err());
}

#[test]
fn a_temporary_special_action_is_an_optional_offer() {
    let payload = serde_json::json!({
        "oracle_text": "Until end of turn, you may pay 1 life any time you could activate a mana ability."
    });
    let mut tally = super::PrintingTally::default();
    let mut problems = 0;
    for (name, expected) in [("Channel", 0), ("Guardian Angel", 0), ("Fog", 1)] {
        let def = baylee_cards::decks::by_name(name)
            .and_then(baylee_cards::by_index)
            .expect("fixture is registered");
        super::check_optional_clauses_are_offered(
            "fixture",
            def,
            &payload,
            &mut tally,
            &mut problems,
        );
        assert_eq!(problems, expected, "{name}");
    }
    assert_eq!(tally.optional_clauses, 3);
}

#[test]
fn a_mana_spending_permission_needs_no_separate_may_question() {
    let payload = serde_json::json!({
        "oracle_text": "You may spend white mana as though it were red mana."
    });
    let mut tally = super::PrintingTally::default();
    let mut problems = 0;
    for (name, expected) in [
        ("Sunglasses of Urza", 0),
        ("Agatha's Soul Cauldron", 0),
        ("Fog", 1),
    ] {
        let def = baylee_cards::decks::by_name(name)
            .and_then(baylee_cards::by_index)
            .expect("fixture is registered");
        super::check_optional_clauses_are_offered(
            "fixture",
            def,
            &payload,
            &mut tally,
            &mut problems,
        );
        assert_eq!(problems, expected, "{name}");
    }
    assert_eq!(tally.optional_clauses, 3);
}

#[test]
fn behold_and_mana_difference_search_offer_their_optional_actions() {
    let payload = serde_json::json!({"oracle_text": "You may perform the action."});
    let mut tally = super::PrintingTally::default();
    let mut problems = 0;
    for (name, expected) in [("Elven Passage", 0), ("Transmute Artifact", 0), ("Fog", 1)] {
        let def = baylee_cards::decks::by_name(name)
            .and_then(baylee_cards::by_index)
            .expect("registered fixture");
        super::check_optional_clauses_are_offered(
            "fixture",
            def,
            &payload,
            &mut tally,
            &mut problems,
        );
        assert_eq!(problems, expected, "{name}");
    }
    assert_eq!(tally.optional_clauses, 3);
}

#[test]
fn a_reveal_top_find_choice_satisfies_the_printed_may() {
    let payload = serde_json::json!({
        "oracle_text": "You may put a permanent card from among them into your hand."
    });
    let mut tally = super::PrintingTally::default();
    let mut problems = 0;
    for (name, expected) in [("Malevolent Rumble", 0), ("Fog", 1)] {
        let def = baylee_cards::decks::by_name(name)
            .and_then(baylee_cards::by_index)
            .expect("registered fixture");
        super::check_optional_clauses_are_offered(
            "fixture",
            def,
            &payload,
            &mut tally,
            &mut problems,
        );
        assert_eq!(problems, expected, "{name}");
    }
    assert_eq!(tally.optional_clauses, 2);
}

#[test]
fn life_payments_and_zone_permissions_offer_their_optional_actions() {
    let payload = serde_json::json!({
        "oracle_text": "You may pay life equal to its power. You may play cards from the top of your library."
    });
    let mut tally = super::PrintingTally::default();
    let mut problems = 0;
    for (name, expected) in [
        ("Madame Null, Power Broker", 0),
        ("Gwenom, Remorseless", 0),
        ("Mnemonic Betrayal", 0),
        ("Fog", 1),
    ] {
        let def = baylee_cards::decks::by_name(name)
            .and_then(baylee_cards::by_index)
            .expect("registered fixture");
        super::check_optional_clauses_are_offered(
            "fixture",
            def,
            &payload,
            &mut tally,
            &mut problems,
        );
        assert_eq!(problems, expected, "{name}");
    }
    assert_eq!(tally.optional_clauses, 4);
}

#[test]
fn removing_up_to_counters_targets_one_permanent_not_one_counter() {
    let payload = serde_json::json!({
        "oracle_text": "Remove up to three counters from target permanent."
    });
    let mut tally = super::PrintingTally::default();
    let mut problems = 0;
    super::check_target_counts_match_the_printing(
        "glissa_sunslayer",
        "Effect::RemoveUpToCountersTarget { maximum: 3 }",
        &payload,
        &mut tally,
        &mut problems,
    );
    assert_eq!(problems, 0);
    super::check_target_counts_match_the_printing(
        "exactly_one",
        "TargetSpec::Object(&Filter::Any)",
        &payload,
        &mut tally,
        &mut problems,
    );
    assert_eq!(problems, 1, "a bare target still requires exactly one");
    assert_eq!(tally.targets, 2);
}

#[test]
fn a_linked_exile_play_can_be_declined() {
    let payload = serde_json::json!({
        "oracle_text": "You may play the exiled card without paying its mana cost."
    });
    for (name, expected) in [("Mosswort Bridge", 0), ("Clive's Hideaway", 0), ("Fog", 1)] {
        let def = baylee_cards::decks::by_name(name)
            .and_then(baylee_cards::by_index)
            .expect("registered fixture");
        let mut problems = 0;
        let mut tally = super::PrintingTally::default();
        super::check_optional_clauses_are_offered(
            "fixture",
            def,
            &payload,
            &mut tally,
            &mut problems,
        );
        assert_eq!(problems, expected, "{name}");
        assert_eq!(tally.optional_clauses, 1);
    }
}

#[test]
fn a_controlled_power_condition_has_its_own_controller_scope() {
    let payload = serde_json::json!({
        "oracle_text": "If creatures you control have total power 10 or greater."
    });
    for (name, expected) in [("Mosswort Bridge", 0), ("Fog", 1)] {
        let def = baylee_cards::decks::by_name(name)
            .and_then(baylee_cards::by_index)
            .expect("registered fixture");
        let mut problems = 0;
        super::check_scope_matches_the_text(
            "fixture",
            "Not An Exception",
            def,
            &payload,
            &mut problems,
        );
        assert_eq!(problems, expected, "{name}");
    }
}

#[test]
fn a_flash_permission_is_an_optional_casting_offer() {
    let payload = serde_json::json!({
        "oracle_text": "You may cast spells this turn as though they had flash."
    });
    let mut tally = super::PrintingTally::default();
    let mut problems = 0;
    for (name, expected) in [
        ("Borne Upon a Wind", 0),
        ("Alchemist's Refuge", 0),
        ("Emergence Zone", 0),
        ("Winding Canyons", 0),
        ("Fog", 1),
    ] {
        let def = baylee_cards::decks::by_name(name)
            .and_then(baylee_cards::by_index)
            .expect("registered fixture");
        super::check_optional_clauses_are_offered(
            "fixture",
            def,
            &payload,
            &mut tally,
            &mut problems,
        );
        assert_eq!(problems, expected, "{name}");
    }
    assert_eq!(tally.optional_clauses, 5);
}

/// "You control enchanted creature" is the change of control, not a
/// filter the card forgot: Control Magic passes the scope check with no
/// exception written for it, and a card that says "you control" with
/// nothing behind it still does not.
#[test]
fn a_change_of_control_is_the_you_control_the_text_says() {
    let payload = serde_json::json!({
        "oracle_text": "Enchant creature\nYou control enchanted creature."
    });
    let def = baylee_cards::decks::by_name("Control Magic")
        .and_then(baylee_cards::by_index)
        .expect("Control Magic is in the pool");
    let mut problems = 0;
    super::check_scope_matches_the_text(
        "control_magic",
        "Not An Exception",
        def,
        &payload,
        &mut problems,
    );
    assert_eq!(problems, 0);

    let fog = baylee_cards::decks::by_name("Fog")
        .and_then(baylee_cards::by_index)
        .expect("Fog is in the pool");
    super::check_scope_matches_the_text("fog", "Not An Exception", fog, &payload, &mut problems);
    assert_eq!(problems, 1, "no filter and no change of control");
}

#[test]
fn an_opponents_discard_effect_is_a_controller_restriction() {
    let payload = serde_json::json!({
        "oracle_text": "If a spell or ability an opponent controls causes you to discard a card."
    });
    for (name, expected) in [("Nephalia Academy", 0), ("Psychic Purge", 0), ("Fog", 1)] {
        let def = baylee_cards::decks::by_name(name)
            .and_then(baylee_cards::by_index)
            .expect("registered fixture");
        let mut problems = 0;
        super::check_scope_matches_the_text(
            "fixture",
            "Not An Exception",
            def,
            &payload,
            &mut problems,
        );
        assert_eq!(problems, expected, "{name}");
    }
}

#[test]
fn a_revealed_discard_replacement_offers_its_optional_choice() {
    let payload = serde_json::json!({
        "oracle_text": "You may reveal that card and put it on top of your library instead."
    });
    for (name, expected) in [("Nephalia Academy", 0), ("Psychic Purge", 1)] {
        let def = baylee_cards::decks::by_name(name)
            .and_then(baylee_cards::by_index)
            .expect("registered fixture");
        let mut problems = 0;
        let mut tally = super::PrintingTally::default();
        super::check_optional_clauses_are_offered(
            "fixture",
            def,
            &payload,
            &mut tally,
            &mut problems,
        );
        assert_eq!(problems, expected, "{name}");
        assert_eq!(tally.optional_clauses, 1);
    }
}

#[test]
fn graveyard_and_scoped_mana_permissions_offer_real_choices() {
    let payload = serde_json::json!({ "oracle_text": "You may cast that spell." });
    for (name, expected) in [
        ("Kess, Dissident Mage", 0),
        ("Tarrian's Journal", 0),
        ("North Star", 0),
        ("Mizzix's Mastery", 0),
        ("Fog", 1),
    ] {
        let def = baylee_cards::decks::by_name(name)
            .and_then(baylee_cards::by_index)
            .expect("registered fixture");
        let mut problems = 0;
        let mut tally = super::PrintingTally::default();
        super::check_optional_clauses_are_offered(
            "fixture",
            def,
            &payload,
            &mut tally,
            &mut problems,
        );
        assert_eq!(problems, expected, "{name}");
        assert_eq!(tally.optional_clauses, 1);
    }
}

/// A batch is allowed to write the cards it asked for and nothing else.
///
#[test]
fn a_batch_reports_only_the_cards_it_did_not_ask_for() {
    let asked = std::collections::BTreeSet::from([
        "crates/cards/sets/1995/src/ice/yavimaya_coast.rs".to_owned(),
        "crates/cards/sets/2010/src/som/mox_opal.rs".to_owned(),
    ]);
    let porcelain = concat!(
        "?? crates/cards/sets/1995/src/ice/yavimaya_coast.rs\n",
        " M crates/cards/sets/2010/src/som/mox_opal.rs\n",
        " M crates/cards/sets/1993/src/lea/swords_to_plowshares.rs\n",
        "?? crates/cards/sets/1994/src/leg/mox_opal.rs\n",
        "R  crates/cards/sets/a.rs -> crates/cards/sets/1994/src/leg/karakas.rs\n",
    );
    let drift = super::drift_from_status(porcelain, &asked);
    assert_eq!(
        drift,
        vec![
            "crates/cards/sets/1993/src/lea/swords_to_plowshares.rs".to_string(),
            "crates/cards/sets/1994/src/leg/mox_opal.rs".to_string(),
            "crates/cards/sets/1994/src/leg/karakas.rs".to_string(),
        ],
        "only the canonical selected paths are admitted by the drift check"
    );
}

use super::{
    Narrow, PrintedBound, PrintedMana, header_scryfall_id, knob, one_row_per_token,
    printed_enters_tapped_bound, printed_mana_offered, printed_subtypes, quoted_value,
    refuse_twin_names, script_for,
};
use baylee_cards_codegen::{tokengen, tokenledger};
use baylee_core::generated::subtypes;
use std::collections::BTreeMap;

/// A batch appends a name once, whatever case the pool spells it in, and
/// never twice from one proposal.
///
/// This is the guard in front of #47: two pool lines naming one card emit
/// the module twice, and the tree that results cannot be repaired by
/// `xtask` — it cannot run. The pool is hand-edited, so a spelling that
/// differs only in case is a real shape and not a hypothetical.
#[test]
fn a_name_the_pool_already_holds_is_not_appended_again() {
    let pool = "# a comment\nLightning Bolt\n  brainstorm  \n\n";
    let taken = super::pool_additions(
        pool,
        &[
            "Lightning Bolt",
            "Brainstorm",
            "Counterspell",
            "Counterspell",
            "# a comment",
        ],
    );
    assert_eq!(taken, vec!["Counterspell".to_string()]);
    // And an empty pool takes everything, in the order it was proposed.
    assert_eq!(
        super::pool_additions("", &["Swords to Plowshares", "Ancestral Recall"]),
        vec![
            "Swords to Plowshares".to_string(),
            "Ancestral Recall".to_string()
        ]
    );
}

/// The committed subtype table is what `codegen` writes for the catalogs
/// it stands for — byte for byte, *after* the rustfmt every generated
/// `.rs` goes through on its way to disk.
///
/// Two claims in one assertion. The file really is generated output, so
/// nobody has hand-edited it; and a run that changes nothing renumbers
/// nothing, which is the whole of #43. It lives here rather than beside
/// the emitter because `write_or_check` is what formats, and an emitter
/// output compared *unformatted* passes while `cargo fmt --all` and
/// `codegen --check` undo each other forever — which is exactly what
/// happened the first time: rustfmt folded the one-entry battle mask onto
/// one line and the two tools disagreed.
///
/// The catalogs are read back out of the compiled table, so this needs no
/// network and keeps holding after Scryfall prints a new subtype and
/// `codegen` appends it.
#[test]
fn the_committed_subtype_table_is_what_codegen_writes_for_it() -> anyhow::Result<()> {
    use baylee_cards_codegen::catalog::{PriorSubtypes, SubtypeCatalogs, render_subtypes_rs};

    let mut cats = SubtypeCatalogs::default();
    for raw in 0..subtypes::COUNT {
        let id = baylee_core::ids::SubtypeId::new(raw);
        let name = subtypes::name(id).expect("every id is named").to_string();
        let kind = subtypes::kind(id).expect("every id has a kind");
        for (k, list) in cats.ordered_mut() {
            if k == kind {
                list.push(name);
                break;
            }
        }
    }
    cats.normalize();

    let rendered = super::format_rust(&render_subtypes_rs(
        &cats,
        &PriorSubtypes::from_compiled_table(),
    ))?;
    let committed = include_str!("../../crates/baylee-core/src/generated/subtypes.rs").to_string();
    assert_eq!(
        rendered, committed,
        "the generated subtype table is not what codegen would write"
    );
    Ok(())
}

/// The mana check holds the code against the symbols a printing spells,
/// and a printing that names its mana in words spells none — so the
/// question "which colours does this offer" has to be *declined* rather
/// than answered with an empty list. Black Lotus is the card that found
/// the hole: "any one color" is not "any color", it reached the symbol
/// scan, and five colours were reported as unprinted.
#[test]
fn mana_promised_in_words_is_declined_and_not_read_as_no_mana() {
    for printed in [
        "{t}, sacrifice this artifact: add three mana of any one color.",
        "{t}: add one mana of any color.",
        "{t}: add one mana of any type that a land you control could produce.",
        "{t}: add two mana in any combination of colors.",
        "{t}: add one mana of any of the exiled card's colors.",
        "{t}: add two mana of different colors.",
    ] {
        assert!(
            matches!(printed_mana_offered(printed), PrintedMana::InWords),
            "{printed:?} names its mana in words"
        );
    }
    // The one printed form that says "any" *and* spells symbols is read,
    // because those symbols are exactly what the check compares against.
    assert!(matches!(
        printed_mana_offered("{t}: add x mana in any combination of {r} and/or {w}."),
        PrintedMana::Symbols(ref s) if s == &['r', 'w']
    ));
    // An ordinary land, and a card with no "add" at all.
    assert!(matches!(
        printed_mana_offered("{t}: add {u} or {r}."),
        PrintedMana::Symbols(ref s) if s == &['u', 'r']
    ));
    assert!(matches!(
        printed_mana_offered("{t}: draw a card."),
        PrintedMana::Nothing
    ));
}

/// A card is allowed a quotation mark in its own name, and the reader
/// that stops at the first one reports the header it agrees with as a
/// mismatch.
///
/// Both directions, because the repair is only a repair if the ordinary
/// name still comes back the same: seven ledger names carry an escape
/// and 33 687 do not.
#[test]
fn a_name_that_prints_a_quotation_mark_is_read_whole() {
    let line = r#"        name = "Kongming, \"Sleeping Dragon\"","#;
    assert_eq!(
        knob(line, "name").and_then(|v| quoted_value(v, "\"")),
        Some("Kongming, \"Sleeping Dragon\"".to_string())
    );
    let line = r#"        name = "Lightning Bolt","#;
    assert_eq!(
        knob(line, "name").and_then(|v| quoted_value(v, "\"")),
        Some("Lightning Bolt".to_string())
    );
    // A literal that never closes is not a name; the old reader would
    // have answered with whatever came after it.
    assert_eq!(quoted_value("name = \"unterminated", "\""), None);
}

/// `reach-list` looks a script up under two spellings of one card, and a
/// tier that matched nothing would leave every two-faced card out of the
/// worklist without saying so.
#[test]
fn a_script_is_found_by_the_whole_name_and_by_the_front_face() {
    let index: BTreeMap<String, String> = [
        ("Fire // Ice".to_string(), "f/fire_ice.txt".to_string()),
        ("Delver of Secrets".to_string(), "d/delver.txt".to_string()),
    ]
    .into_iter()
    .collect();
    // The whole name wins wherever the corpus spells it that way.
    assert_eq!(
        script_for(&index, "Fire // Ice").map(String::as_str),
        Some("f/fire_ice.txt")
    );
    // And the front face answers where it does not: the ledger follows
    // Scryfall and writes both halves, the corpus one of them.
    assert_eq!(
        script_for(&index, "Delver of Secrets // Insectile Aberration").map(String::as_str),
        Some("d/delver.txt")
    );
    // A card nobody scripted is a miss and never the nearest thing.
    assert_eq!(script_for(&index, "Black Lotus"), None);
    let typed = BTreeMap::from([("Ends in . . .".to_string(), "e.txt".to_string())]);
    assert!(
        script_for(&typed, "Ends in...").is_some(),
        "the reference types this name with other signs"
    );
}

/// `transcode-report --names` reads a worklist of Scryfall names, and
/// Scryfall writes both halves of a two-faced card where the reference heads
/// its script with the front one. Compared letter by letter, every such card
/// was left out of the count.
#[test]
fn a_worklist_finds_a_two_faced_card_by_the_name_scryfall_gives_it() {
    let index: BTreeMap<String, String> = [
        ("Fire // Ice", "f/fire_ice.txt"),
        // A card of its own that shares the other one's front half: the whole
        // name is asked first, so this script is not the one meant.
        ("Fire", "f/fire.txt"),
        ("Delver of Secrets", "d/delver.txt"),
        ("Insectile Aberration", "d/delver.txt"),
        ("Island", "i/island.txt"),
        ("Forest", "f/forest.txt"),
    ]
    .into_iter()
    .map(|(name, at)| (name.to_string(), at.to_string()))
    .collect();
    let dir = tempfile::tempdir().unwrap();
    let list = dir.path().join("names.txt");
    std::fs::write(
        &list,
        "# a set\nDelver of Secrets // Insectile Aberration\n\nFire // Ice\nIsland\nNobody // Nothing\n",
    )
    .unwrap();
    let narrow = Narrow {
        stubs: false,
        names: Some(&list),
    };
    let (scripts, asked) = narrow.scripts(dir.path(), &index).unwrap().unwrap();
    let scripts: Vec<&str> = scripts.iter().map(String::as_str).collect();
    assert_eq!(scripts, ["d/delver.txt", "f/fire_ice.txt", "i/island.txt"]);
    assert_eq!(asked, 4, "a name without a script is still asked for");
}

/// The id in a `//! Set:` line is what decides which printing a card is,
/// so reading it is worth a test rather than a spelling: the line carries
/// two ids separated by `|`, and a reader that stopped at the space would
/// take the `|` with it and match no cached file.
#[test]
fn the_set_header_yields_the_printing_id_and_not_the_oracle_one() {
    let line = baylee_cards_codegen::stubgen::set_line(
        "msc",
        "211",
        "Marvel Super Heroes Commander",
        "91fdb56b-54d5-4272-8319-505ff987fe9b",
        "6ad8011d-3471-4369-9d68-b264cc027487",
    );
    assert_eq!(
        header_scryfall_id(&line),
        Some("91fdb56b-54d5-4272-8319-505ff987fe9b")
    );
    assert_eq!(header_scryfall_id("//! Set: MSC #211\n"), None);
    assert_eq!(
        header_scryfall_id("pub static CARD: CardDef = card!(\n"),
        None
    );
}

/// The pool names a card by its front face or the way the ledger names
/// it, and both slug to one file. Without this the run says `codegen
/// complete` and leaves a group's `lib.rs` declaring the module twice — which
/// `codegen` then cannot repair, because `xtask` links `baylee-cards`.
#[test]
fn one_card_written_two_ways_is_refused_before_anything_is_written() {
    let ok = ["Hengegate Pathway".to_string(), "Island".to_string()];
    refuse_twin_names(&ok).expect("two different cards are two cards");

    let twins = [
        "Hengegate Pathway".to_string(),
        "Hengegate Pathway // Mistgate Pathway".to_string(),
        "Island".to_string(),
    ];
    let err = refuse_twin_names(&twins).expect_err("one card named twice");
    let message = err.to_string();
    assert!(message.contains("hengegate_pathway"), "{message}");
    assert!(message.contains("Mistgate"), "names both lines: {message}");
    assert!(!message.contains("Island"), "and nothing else: {message}");
}

/// A lobby that answers `expected` requests with `200 {}` and hands back
/// what it was asked: the request line and the JSON body of each.
fn fake_lobby(
    expected: usize,
) -> (
    std::net::SocketAddr,
    std::thread::JoinHandle<Vec<(String, serde_json::Value)>>,
) {
    use std::io::{BufRead, Read, Write};
    let listener = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
    let address = listener.local_addr().unwrap();
    listener.set_nonblocking(true).unwrap();
    let server = std::thread::spawn(move || {
        let mut requests = Vec::new();
        // Sixty seconds, and it is a hang-breaker rather than a timing
        // assumption. It was three, which is the length of time this
        // thread needs to be *scheduled* — not the length of the
        // conversation, which is three local requests and takes
        // milliseconds. Under `cargo test` xtask's binary has the machine
        // largely to itself and three was invisible; under `cargo nextest
        // run`, where every test is its own process and ten run at once,
        // the loop reached its deadline before the first request was
        // served, dropped the listener, and the client reported the only
        // thing it could see: `Peer disconnected`. A deadline that a
        // loaded machine can miss is a test that fails for a reason that
        // is not about the code.
        let deadline = std::time::Instant::now() + std::time::Duration::from_secs(60);
        while requests.len() < expected && std::time::Instant::now() < deadline {
            let Ok((mut stream, _)) = listener.accept() else {
                std::thread::sleep(std::time::Duration::from_millis(5));
                continue;
            };
            // macOS hands the accepted socket its listener's `O_NONBLOCK`;
            // Linux does not. Measured here rather than recalled: a probe
            // on this machine reported the accepted socket non-blocking
            // after the listener was set so. `set_read_timeout` writes
            // `SO_RCVTIMEO` and clears no flag, so on a socket that
            // inherited the flag every read below answers `WouldBlock` the
            // instant no byte has arrived yet — which is what failed, once
            // in twenty-five runs, twenty-one milliseconds into a read
            // whose timeout says ten seconds. The earlier reading of that
            // failure as scheduling latency was wrong: a ten-second
            // timeout that expires in twenty-one milliseconds is not a
            // deadline being missed, it is a deadline that was never
            // armed.
            stream.set_nonblocking(false).unwrap();
            // Ten rather than two: this bounds how long one request's
            // bytes may take to arrive over loopback, and under load that
            // is scheduling latency, not I/O.
            stream
                .set_read_timeout(Some(std::time::Duration::from_secs(10)))
                .unwrap();
            let mut reader = std::io::BufReader::new(stream.try_clone().unwrap());
            let mut request = String::new();
            reader.read_line(&mut request).unwrap();
            let mut length = 0;
            loop {
                let mut line = String::new();
                reader.read_line(&mut line).unwrap();
                if line == "\r\n" {
                    break;
                }
                if let Some(value) = line.to_ascii_lowercase().strip_prefix("content-length:") {
                    length = value.trim().parse().unwrap();
                }
            }
            let mut body = vec![0; length];
            reader.read_exact(&mut body).unwrap();
            requests.push((
                request,
                serde_json::from_slice::<serde_json::Value>(&body).unwrap(),
            ));
            stream
                .write_all(b"HTTP/1.1 200 OK\r\nContent-Length: 2\r\nConnection: close\r\n\r\n{}")
                .unwrap();
        }
        requests
    });
    (address, server)
}

#[test]
fn a_two_seat_dev_table_configures_the_requested_ai_before_starting() {
    let (address, server) = fake_lobby(3);
    super::arrange_room(
        &ureq::Agent::new_with_defaults(),
        &format!("http://{address}"),
        "test",
        "game",
        2,
        "expert",
        &[],
        &[],
        || Ok(()),
    )
    .unwrap();
    let requests = server.join().unwrap();
    assert_eq!(
        requests.len(),
        3,
        "duels must arrange a chair, say ready, then start"
    );
    assert!(requests[0].0.starts_with("POST /lobby/games/game/seats/1 "));
    assert_eq!(requests[0].1["ai"], "expert");
    assert!(requests[1].0.starts_with("POST /lobby/games/game/ready "));
    assert!(requests[2].0.starts_with("POST /lobby/games/game/start "));
}

/// `--bridge profile:<name>` plays a profile of the bridge's settings
/// file; anything else names its mind.
#[test]
fn a_bridge_plays_a_profile_or_a_mind() {
    assert_eq!(super::bridge_mind("profile:opus"), ["--profile", "opus"]);
    assert_eq!(super::bridge_mind("anthropic"), ["--mind", "anthropic"]);
    let model = "openai:deepseek-chat";
    assert_eq!(super::bridge_mind(model), ["--mind", model]);
}

/// A bridge's chair is left to the bridge, and the table is not said
/// ready before the bridge has sat down.
#[test]
fn a_dev_table_with_a_bridge_leaves_its_chair_open_and_starts_after_it() {
    let (address, server) = fake_lobby(3);
    let requests_before_start = std::cell::Cell::new(None);
    super::arrange_room(
        &ureq::Agent::new_with_defaults(),
        &format!("http://{address}"),
        "test",
        "game",
        3,
        "expert",
        &[],
        &[1],
        || {
            requests_before_start.set(Some(()));
            Ok(())
        },
    )
    .unwrap();
    assert!(
        requests_before_start.get().is_some(),
        "the bridge was waited for"
    );
    let requests = server.join().unwrap();
    let lines: Vec<&str> = requests.iter().map(|(line, _)| line.as_str()).collect();
    assert_eq!(requests.len(), 3, "{lines:?}");
    assert!(
        lines[0].starts_with("POST /lobby/games/game/seats/2 "),
        "{lines:?}"
    );
    assert!(
        lines[1].starts_with("POST /lobby/games/game/ready "),
        "{lines:?}"
    );
    assert!(
        lines[2].starts_with("POST /lobby/games/game/start "),
        "{lines:?}"
    );
}

/// A bridge that never sits down leaves the room arranged and unstarted:
/// nothing is said ready before it has.
#[test]
fn a_dev_table_whose_bridge_never_sits_down_is_not_started() {
    let (address, server) = fake_lobby(1);
    let error = super::arrange_room(
        &ureq::Agent::new_with_defaults(),
        &format!("http://{address}"),
        "test",
        "game",
        3,
        "expert",
        &[],
        &[1],
        || Err(anyhow::anyhow!("the bridge did not sit down")),
    )
    .expect_err("no start without the bridge");
    assert!(error.to_string().contains("did not sit down"), "{error}");
    let requests = server.join().unwrap();
    let lines: Vec<&str> = requests.iter().map(|(line, _)| line.as_str()).collect();
    assert_eq!(lines.len(), 1, "{lines:?}");
    assert!(
        lines[0].starts_with("POST /lobby/games/game/seats/2 "),
        "{lines:?}"
    );
}

/// The branch the pool does not reach, and the reason it is written.
///
/// [`printed_subtypes`] is the honesty gate on
/// [`check_type_line_matches_the_printing`]: a word the catalog does not
/// know skips the face, so what counts as "known" decides which faces are
/// compared at all. "Time Lord" is the one subtype in the whole catalog
/// spelled as two words, no card in this pool prints it, and deleting the
/// longest-match pass therefore changes nothing `validate` says today —
/// which is exactly why the pass needs a test rather than a mutant. The
/// first Doctor Who card in the pool would otherwise read as two words
/// that name no subtype, and the whole face would go unchecked.
/// Two scripts that read as the same token are one row; two that read as
/// *different* tokens under one name are two, so the ledger can refuse
/// them.
///
/// The second half is the one that has to be a test. A set keyed on the
/// constant passes the first half perfectly and silently discards the
/// second body, which leaves `tokenledger::assign`'s collision refusal
/// unreachable from a `codegen` run — a guard that cannot fire, with
/// three files saying it does. `b_1_1_skeleton` beside
/// `b_1_1_skeleton_regenerate` is the reference's own shape.
#[test]
fn two_stems_are_one_row_only_when_they_read_as_one_token() {
    let body = |constant: &str, literal: &str| tokengen::TokenBody {
        constant: constant.to_string(),
        doc: "1/1 black Skeleton.".to_string(),
        literal: literal.to_string(),
        modules: vec!["creature".to_string()],
        says: Vec::new(),
        card: None,
    };
    let plain = body("SKELETON_1_1_BLACK", "TokenDef { a }");
    let same = body("SKELETON_1_1_BLACK", "TokenDef { a }");
    let regenerating = body("SKELETON_1_1_BLACK", "TokenDef { a, abilities: b }");

    let one = one_row_per_token(vec![plain.clone(), same].into_iter());
    assert_eq!(one.len(), 1, "one token read twice is one row");

    let two = one_row_per_token(vec![plain, regenerating].into_iter());
    assert_eq!(
        two.len(),
        2,
        "two definitions at one name both reach the ledger"
    );
    assert_eq!(
        tokenledger::assign(Vec::new(), &[], &two),
        Err(tokenledger::LedgerError::Collision(
            "SKELETON_1_1_BLACK".to_string()
        )),
        "and the ledger is what refuses them"
    );
}

#[test]
fn a_two_word_subtype_is_one_subtype() {
    assert_eq!(
        printed_subtypes("Legendary Creature \u{2014} Time Lord"),
        Some(vec![subtypes::creature::TIME_LORD]),
    );
}

/// A type line with no dash prints no subtypes, and that is an answer.
///
/// Not a refusal: "this card has none" is a line worth comparing, and it
/// is the half Raffine's Tower needed — a `TypeSet::LAND` with an empty
/// subtype list against a printing that names three.
#[test]
fn a_type_line_with_no_dash_names_no_subtypes() {
    assert_eq!(printed_subtypes("Artifact"), Some(Vec::new()));
}

/// A word the catalog does not know refuses the whole line.
///
/// The catalogs are what `codegen` builds the constants from, so an
/// unknown word is this command's own gap and never a fact about the
/// card. `PrintingTally::type_lines` is what keeps a refusal from being
/// silent.
#[test]
fn an_unknown_word_refuses_the_line_rather_than_guessing() {
    assert_eq!(printed_subtypes("Creature \u{2014} Wizard Nonesuch"), None);
}

/// The two sentences the pool prints, read straight.
#[test]
fn an_unless_you_control_sentence_states_its_bound_as_printed() {
    assert_eq!(
        printed_enters_tapped_bound(
            "This land enters tapped unless you control two or more other lands."
        ),
        Some(PrintedBound::AtLeast(2))
    );
    assert_eq!(
        printed_enters_tapped_bound(
            "This land enters tapped unless you control two or fewer other lands."
        ),
        Some(PrintedBound::AtMost(2))
    );
    assert_eq!(
        printed_enters_tapped_bound(
            "This land enters tapped unless you control three or more other Islands."
        ),
        Some(PrintedBound::AtLeast(3))
    );
}

/// And the third, which is the second turned round.
///
/// "Tapped from two upwards" is "untapped at one and below", so the
/// number the card prints is one higher than the number the code holds.
/// Reading it straight is the defect this whole check was written for:
/// Lair of the Hydra wrote `at_most: 2` where its four cyclemates wrote
/// `at_most: 1`, and came down untapped off exactly two other lands.
#[test]
fn an_if_you_control_sentence_is_the_same_bound_one_lower() {
    assert_eq!(
        printed_enters_tapped_bound(
            "If you control two or more other lands, this land enters tapped."
        ),
        Some(PrintedBound::AtMost(1))
    );
}

/// "Unless you control" is an ordinary clause, and a card is allowed to
/// print one that has nothing to do with how it arrives.
///
/// The scan is per sentence for exactly this: over the whole text these
/// two lines would read as one, and the Bog would be reported as a land
/// whose coded bound is missing.
#[test]
fn an_unrelated_unless_clause_states_no_arrival_bound() {
    assert_eq!(
        printed_enters_tapped_bound(
            "This land enters tapped. When it enters, sacrifice it unless you \
             control two or more Swamps."
        ),
        None
    );
    assert_eq!(printed_enters_tapped_bound("{T}: Add {G}."), None);
}

/// Modern and legacy arrival phrases keep all three counted-bound forms.
#[test]
fn enters_tapped_phrases_preserve_counted_arrival_bounds() {
    for arrival in ["enters tapped", "enters the battlefield tapped"] {
        for (text, expected) in [
            (
                format!("This land {arrival} unless you control two or more other lands."),
                PrintedBound::AtLeast(2),
            ),
            (
                format!("This land {arrival} unless you control two or fewer other lands."),
                PrintedBound::AtMost(2),
            ),
            (
                format!("If you control two or more other lands, this land {arrival}."),
                PrintedBound::AtMost(1),
            ),
        ] {
            assert_eq!(printed_enters_tapped_bound(&text), Some(expected), "{text}");
        }
    }
}

/// A counted ETB condition and a tapped target do not describe entering tapped.
#[test]
fn enters_tapped_bound_ignores_conditional_etb_tapped_targets() {
    for arrival in ["enters", "enters the battlefield"] {
        let text = format!(
            "When this creature {arrival}, if you control two or more Forests, \
             you may gain 3 life.\n\
             When this creature {arrival}, if you control two or more Islands, \
             you may return target tapped creature to its owner's hand."
        );
        assert_eq!(printed_enters_tapped_bound(&text), None, "{text}");
    }
}

/// Ignoring an ETB trigger must still leave a real arrival bound on the face.
#[test]
fn enters_tapped_bound_is_still_checked_beside_a_conditional_etb() {
    let trigger = "When this land enters, if you control two or more Islands, \
                   you may return target tapped creature to its owner's hand.";
    let arrival = "If you control three or more other lands, this land enters tapped.";
    for text in [
        format!("{trigger}\n{arrival}"),
        format!("{arrival}\n{trigger}"),
    ] {
        assert_eq!(
            printed_enters_tapped_bound(&text),
            Some(PrintedBound::AtMost(2)),
            "{text}"
        );
    }
}

/// Formatting many sources at once gives each what formatting it alone
/// gives it, in order, across more than one rustfmt process, and a source
/// rustfmt cannot parse is kept as it was.
#[test]
fn formatting_many_at_once_is_formatting_each_alone() {
    let kinds = [
        "fn  a ( ) -> u8 {1}".to_string(),
        "use std::collections::{HashMap,BTreeMap};\nconst X:&[u32]=&[1,2,3,4,5,6,7,8,9,10,11,12,13,14,15,16,17,18,19,20,21,22,23,24,25,26,27,28,29,30];"
            .to_string(),
        "fn broken( {".to_string(),
        std::fs::read_to_string(
            std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
                .join("../crates/cards/pool/src/generated.rs"),
        )
        .expect("the registry"),
    ];
    let many: Vec<String> = (0..24).map(|i| kinds[i % kinds.len()].clone()).collect();
    let scratch = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../target");
    let together = super::format_rust_many(&scratch, &many).expect("formatting together");
    let alone: Vec<String> = many
        .iter()
        .map(|source| super::format_rust(source).expect("formatting alone"))
        .collect();
    assert_eq!(together, alone);
    assert_eq!(
        together[2], "fn broken( {",
        "an unparseable source is kept as it was"
    );
    assert_ne!(together[0], many[0], "and the rest were formatted");
}

#[test]
fn the_attack_without_tapping_verb_carries_controller_scope() {
    let payload = serde_json::json!({"oracle_text": "Attacking does not cause creatures you control to tap."});
    for (name, expected) in [("Johan", 0), ("Fog", 1)] {
        let def = baylee_cards::decks::by_name(name)
            .and_then(baylee_cards::by_index)
            .unwrap();
        let mut problems = 0;
        super::check_scope_matches_the_text(
            "fixture",
            "Not An Exception",
            def,
            &payload,
            &mut problems,
        );
        assert_eq!(problems, expected, "{name}");
    }
}

/// A `Coverage::Generated` card is untested by definition: once a card test
/// named after it exists under `card_tests/`, codegen writes it `Implemented`
/// unless an explicit coverage hold documents incomplete acceptance. Otherwise
/// a tree holding both is one codegen run behind (`stubgen::read_coverage`).
#[test]
fn no_generated_card_already_has_its_card_test() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .parent()
        .expect("xtask lives in <workspace>/xtask");
    let tested = super::layout::tested_slugs(&root.join(super::layout::CARD_TESTS_DIR)).unwrap();
    let holds = crate::coverage_holds::load(root).unwrap();
    let files = super::card_files(&root.join(super::layout::SETS_DIR)).unwrap();
    assert!(
        files.len() > 1000,
        "the walk found {} card files",
        files.len()
    );
    let behind: Vec<String> = files
        .iter()
        .filter(|(slug, path)| {
            std::fs::read_to_string(path).is_ok_and(|text| {
                let id = crate::files::knob(&text, "oracle_id")
                    .and_then(|value| crate::files::quoted_value(value, "\""));
                crate::files::knob(&text, "coverage")
                    .is_some_and(|value| value.starts_with("Coverage::Generated"))
                    && id.is_some_and(|id| holds.accepts_tests(&id, tested.contains(*slug)))
            })
        })
        .map(|(_, path)| path.display().to_string())
        .collect();
    assert!(
        behind.is_empty(),
        "these cards are tested but still say Coverage::Generated; rerun \
         `cargo run -p xtask -- codegen` to promote them: {behind:?}"
    );
}

#[test]
fn batch_registry_growth_is_expected_but_other_module_changes_are_not() {
    let asked = std::collections::BTreeSet::new();
    for status in [" M", "M ", "??"] {
        for generated in [
            "crates/cards/sets/1993/src/lib.rs",
            "crates/cards/sets/2021-q1/Cargo.toml",
            "crates/cards/pool/src/generated.rs",
            "crates/cards/pool/Cargo.toml",
        ] {
            assert!(
                super::drift_from_status(&format!("{status} {generated}\n"), &asked).is_empty(),
                "{status} {generated}"
            );
        }
    }
    for line in [
        " D crates/cards/sets/1993/src/lib.rs",
        " M crates/cards/sets/1993/src/lea/lib.rs",
        "R  crates/cards/sets/x.rs -> crates/cards/sets/1993/src/lib.rs",
        " M crates/cards/sets/1993/src/lea/real_card.rs",
    ] {
        assert_eq!(super::drift_from_status(line, &asked).len(), 1, "{line}");
    }
}

#[test]
fn modal_activated_and_zone_grant_optional_checks_accept_printed_shapes() {
    use baylee_cards::dsl::{
        AbilityDef, AltCastPrice, AltCastZones, CardDef, Coverage, Effect, Filter, Modifier,
        PlayerRel, SpellMode, ZonePlayCastRider, ZonePlayGrant, ZonePlayManaSpending, cost,
        modal_activated, static_ability,
    };

    static MODAL_MODES: [SpellMode; 1] = [SpellMode {
        effects: &[Effect::draw(1)],
        targets: None,
        second_targets: None,
        cost_override: None,
        additional_cost: None,
        escalate: false,
        pawprints: 0,
    }];
    static MODAL_ABILITIES: [AbilityDef; 1] =
        [modal_activated!(cost!("{4}", TapSelf), &MODAL_MODES)];
    static MODAL_CARD: CardDef = CardDef {
        coverage: Coverage::Generated,
        abilities: &MODAL_ABILITIES,
        ..CardDef::DEFAULT
    };
    static ZONE_GRANT_ABILITIES: [AbilityDef; 1] = [static_ability!(
        Filter::Any,
        Modifier::ZonePlayGrant(ZonePlayGrant {
            who: PlayerRel::You,
            zones: AltCastZones::LinkedExile,
            grant_zone_permission: true,
            allow_lands: true,
            with_flash: false,
            max_mana_value: None,
            once_per_turn: false,
            price: AltCastPrice::Normal,
            mana_spending: ZonePlayManaSpending::AnyColor,
            rider: ZonePlayCastRider::None,
            your_turn_only: false,
            as_sorcery_only: false,
            mana_cost_must_contain: None,
        })
    )];
    static ZONE_GRANT_CARD: CardDef = CardDef {
        coverage: Coverage::Generated,
        abilities: &ZONE_GRANT_ABILITIES,
        ..CardDef::DEFAULT
    };

    let mut tally = crate::PrintingTally::default();
    let mut problems = 0;
    super::check_activation_cost_matches_the_printing(
        "modal_proxy",
        &MODAL_CARD,
        "{4}, {T}: Choose one \u{2014}\n\u{2022} Draw a card.",
        &mut tally,
        &mut problems,
    );
    assert_eq!(problems, 0, "modal_activated cost must match printed {{4}}");
    assert_eq!(tally.activation_costs, 1);

    let zone_payload = serde_json::json!({
        "oracle_text": "You may play cards from among cards exiled with this creature."
    });
    super::check_text::check_optional_clauses_are_offered(
        "zone_grant_proxy",
        &ZONE_GRANT_CARD,
        &zone_payload,
        &mut tally,
        &mut problems,
    );
    assert_eq!(
        problems, 0,
        "ZonePlayGrant with permission must satisfy check_optional"
    );
}

#[test]
fn scope_checks_cover_hexproof_planeswalkers_and_highest_controlled() {
    use baylee_cards::dsl::{
        AbilityDef, Amount, AttackTaxTarget, CardDef, Coverage, Effect, Filter, Modifier,
        PlayerRel, spell, static_ability,
    };

    static HEXPROOF_ABILITIES: [AbilityDef; 1] = [static_ability!(
        Filter::Any,
        Modifier::IgnoreOpponentsHexproofMatching {
            permanent_filter: &Filter::CREATURE,
            players: true,
        }
    )];
    static HEXPROOF_CARD: CardDef = CardDef {
        coverage: Coverage::Generated,
        abilities: &HEXPROOF_ABILITIES,
        ..CardDef::DEFAULT
    };
    static TAX_ABILITIES: [AbilityDef; 1] = [static_ability!(
        Filter::Any,
        Modifier::AttackManaTax {
            target: AttackTaxTarget::PlaneswalkersYouControl,
            amount: Amount::Fixed(1),
        }
    )];
    static TAX_CARD: CardDef = CardDef {
        coverage: Coverage::Generated,
        abilities: &TAX_ABILITIES,
        ..CardDef::DEFAULT
    };
    static DRAGON_ABILITIES: [AbilityDef; 1] = [spell!(&[Effect::GainLife {
        amount: Amount::HighestControlledCount {
            among: PlayerRel::EachOpponent,
            filter: &Filter::ARTIFACT,
        },
    }])];
    static DRAGON_CARD: CardDef = CardDef {
        coverage: Coverage::Generated,
        abilities: &DRAGON_ABILITIES,
        ..CardDef::DEFAULT
    };

    let mut problems = 0;
    super::check_scope_matches_the_text(
        "hexproof_proxy",
        "Not An Exception",
        &HEXPROOF_CARD,
        &serde_json::json!({
            "oracle_text": "Creatures you control can target creatures an opponent controls with hexproof."
        }),
        &mut problems,
    );
    assert_eq!(
        problems, 0,
        "IgnoreOpponentsHexproofMatching must cover both scopes"
    );

    super::check_scope_matches_the_text(
        "tax_proxy",
        "Not An Exception",
        &TAX_CARD,
        &serde_json::json!({
            "oracle_text": "Creatures can't attack planeswalkers you control unless their controller pays {1}."
        }),
        &mut problems,
    );
    assert_eq!(
        problems, 0,
        "PlaneswalkersYouControl must satisfy you-control scope"
    );

    super::check_scope_matches_the_text(
        "dragon_proxy",
        "Not An Exception",
        &DRAGON_CARD,
        &serde_json::json!({
            "oracle_text": "You gain X life, where X is the greatest number of artifacts an opponent controls."
        }),
        &mut problems,
    );
    assert_eq!(
        problems, 0,
        "HighestControlledCount(EachOpponent) must satisfy opponent-controls scope"
    );
}

#[test]
fn up_to_remove_counters_target_count_accepts_remove_counter_count_up_to() {
    let mut tally = crate::PrintingTally::default();
    let mut problems = 0;
    super::check_target_counts_match_the_printing(
        "gremlin_mine_proxy",
        "Effect::RemoveCounters { subject: RemoveCounterSubject::Target, kind: Some(CounterKind::CHARGE), count: RemoveCounterCount::UpTo(Amount::Fixed(4)) }",
        &serde_json::json!({
            "oracle_text": "{1}, {T}, Sacrifice this artifact: Remove up to four charge counters from target artifact."
        }),
        &mut tally,
        &mut problems,
    );
    assert_eq!(
        problems, 0,
        "RemoveCounterCount::UpTo must satisfy up-to counter target check"
    );
}
