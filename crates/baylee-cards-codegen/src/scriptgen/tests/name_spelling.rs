//! A card is found by its printed name where the corpus types that name with
//! other signs, against made-up cards.

use super::*;

#[test]
fn a_printed_name_finds_the_script_that_types_it_differently() {
    let dir = tempfile::tempdir().expect("tempdir");
    for (name, cost) in [
        ("Ends in . . .", "1"),
        ("Rato:ton", "2"),
        ("Two-Part Half-Life", "3"),
        ("Half: Whole", "4"),
    ] {
        std::fs::write(
            dir.path().join(format!("{cost}.txt")),
            format!("Name:{name}\nManaCost:{cost}\nTypes:Creature Bear\nPT:1/1\n"),
        )
        .expect("write");
    }
    let index = crate::scripts::build_index(dir.path()).expect("index");
    let scripts = ScriptLookup::new(dir.path().to_path_buf(), index);
    for (printed, cost) in [
        ("Ends in...", "1"),
        ("Rato\u{a789}ton", "2"),
        ("Two\u{2014}Part Half-Life", "3"),
        ("Half: Whole", "4"),
    ] {
        let found = scripts.script(printed).expect("found by its printed name");
        assert_eq!(found.mana_cost, cost);
    }
    assert!(scripts.script("Ends in").is_none());
}
