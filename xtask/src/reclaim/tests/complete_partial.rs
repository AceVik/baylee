use super::{BOLT, BOUNCE, Cli, Cmd, Fixture, Parser, fs, write};
use crate::reclaim::complete_partials;
use crate::stubgen::{OWNED_MARKER, STUB_MARKER};

const PARTIAL: &str = "Coverage::Partial(\"fixture rule gap\")";

fn partial(fixture: &Fixture, name: &str) -> String {
    let path = fixture.add(name);
    let source = fs::read_to_string(&path)
        .unwrap()
        .replace("Coverage::Implemented", PARTIAL);
    write(&path, &source);
    source
}

fn run(fixture: &Fixture, names: &[&str], check: bool) -> anyhow::Result<()> {
    complete_partials(
        fixture.dir.path(),
        &fixture.cache,
        &fixture.scripts,
        &names.iter().map(ToString::to_string).collect::<Vec<_>>(),
        check,
    )
}

#[test]
fn a_partial_previews_then_completes_only_its_source_and_verifies_byte_for_byte() {
    let fixture = Fixture::new();
    let before = partial(&fixture, BOLT);
    let unrelated = partial(&fixture, BOUNCE);
    let bolt = fixture.source(BOLT);

    assert!(fixture.apply(&[BOLT], false).is_err());
    assert!(run(&fixture, &[BOLT], true).is_err());
    assert_eq!(fs::read_to_string(&bolt).unwrap(), before);
    run(&fixture, &[BOLT], false).unwrap();
    let after = fs::read_to_string(&bolt).unwrap();
    assert!(after.contains(OWNED_MARKER) && after.contains("Coverage::Implemented"));
    assert!(!after.contains(PARTIAL));
    assert_eq!(
        fs::read_to_string(fixture.source(BOUNCE)).unwrap(),
        unrelated
    );

    run(&fixture, &[BOLT], true).unwrap();
    run(&fixture, &[BOLT], false).unwrap();
    assert_eq!(fs::read_to_string(&bolt).unwrap(), after);
    let drifted = format!("{after}\n// Additional review notes\n");
    write(&bolt, &drifted);
    assert!(run(&fixture, &[BOLT], true).is_err());
    assert!(run(&fixture, &[BOLT], false).is_err());
    assert_eq!(fs::read_to_string(&bolt).unwrap(), drifted);
}

#[test]
fn missing_or_held_tests_keep_completed_partials_generated() {
    let fixture = Fixture::new();
    partial(&fixture, BOLT);
    partial(&fixture, BOUNCE);
    fs::remove_file(fixture.test(BOLT)).unwrap();
    let held = baylee_cards_index::row_by_name(BOUNCE).unwrap().oracle_id;
    write(
        &fixture.dir.path().join("data/card-test-holds.tsv"),
        format!("{held}\tfixture test still requires review\n"),
    );

    run(&fixture, &[BOLT, BOUNCE], false).unwrap();
    for name in [BOLT, BOUNCE] {
        let source = fs::read_to_string(fixture.source(name)).unwrap();
        assert!(source.contains(OWNED_MARKER) && source.contains("Coverage::Generated"));
    }
    run(&fixture, &[BOLT, BOUNCE], true).unwrap();
}

#[test]
fn other_ownership_states_and_rule_holds_cannot_complete() {
    let fixture = Fixture::new();
    let before = partial(&fixture, BOLT);
    let path = fixture.source(BOLT);
    for ineligible in [
        before.replace(PARTIAL, "Coverage::Implemented"),
        before.replace(PARTIAL, "Coverage::Generated"),
        before.replace(PARTIAL, "Coverage::Unimplemented"),
        before.replace(PARTIAL, "Coverage::Partial(\"\")"),
        format!("{before}\n{OWNED_MARKER}\n"),
        format!("{before}\n{STUB_MARKER}\n"),
    ] {
        write(&path, &ineligible);
        assert!(run(&fixture, &[BOLT], false).is_err());
        assert_eq!(fs::read_to_string(&path).unwrap(), ineligible);
    }
    write(&path, &before);
    write(
        &fixture.dir.path().join("data/held-back.tsv"),
        format!("{BOLT}\tfixture rules still require review\n"),
    );
    let error = run(&fixture, &[BOLT], true).unwrap_err().to_string();
    assert!(error.contains("held back for rules review"), "{error}");
    assert_eq!(fs::read_to_string(&path).unwrap(), before);
}

#[test]
fn unread_rules_or_a_wrong_printing_on_one_card_prevent_every_write() {
    let fixture = Fixture::new();
    let first = partial(&fixture, BOLT);
    let second = partial(&fixture, BOUNCE);
    let script_path = fixture.script(BOUNCE);
    let script = fs::read_to_string(&script_path).unwrap();
    let metadata_only = script.lines().take(3).collect::<Vec<_>>().join("\n");
    write(&script_path, metadata_only);
    let error = run(&fixture, &[BOLT, BOUNCE], false)
        .unwrap_err()
        .to_string();
    assert!(error.contains("not fully read"), "{error}");

    write(&script_path, format!("{script}\nUnsupportedLine:fixture\n"));
    let error = run(&fixture, &[BOLT, BOUNCE], false)
        .unwrap_err()
        .to_string();
    assert!(error.contains("not fully read"), "{error}");
    write(&script_path, script);

    let payload = fixture.payload(BOUNCE);
    let mut printing: serde_json::Value =
        serde_json::from_slice(&fs::read(&payload).unwrap()).unwrap();
    printing["id"] = serde_json::json!("019a0000-0000-7000-8000-000000000003");
    write(&payload, printing.to_string());
    let error = run(&fixture, &[BOLT, BOUNCE], false)
        .unwrap_err()
        .to_string();
    assert!(error.contains("another printing"), "{error}");
    assert_eq!(fs::read_to_string(fixture.source(BOLT)).unwrap(), first);
    assert_eq!(fs::read_to_string(fixture.source(BOUNCE)).unwrap(), second);
}

#[test]
fn cached_faces_must_have_oracle_text_and_match_the_reader_layout() {
    let fixture = Fixture::new();
    let before = partial(&fixture, BOLT);
    let payload = fixture.payload(BOLT);
    let mut printing: serde_json::Value =
        serde_json::from_slice(&fs::read(&payload).unwrap()).unwrap();
    printing["layout"] = serde_json::json!("modal_dfc");
    printing["card_faces"] = serde_json::json!([
        {"name": BOLT, "type_line": "Instant", "mana_cost": "{R}", "oracle_text": "This spell deals 3 damage to any target."},
        {"name": "Synthetic Back", "type_line": "Land", "mana_cost": ""},
    ]);
    write(&payload, printing.to_string());
    let error = run(&fixture, &[BOLT], false).unwrap_err().to_string();
    assert!(
        error.contains("missing the Oracle text of a face"),
        "{error}"
    );

    printing["card_faces"][1]["oracle_text"] = serde_json::json!("");
    write(&payload, printing.to_string());
    let error = run(&fixture, &[BOLT], false).unwrap_err().to_string();
    assert!(
        error.contains("would not retain the required fully read coverage"),
        "{error}"
    );
    assert_eq!(fs::read_to_string(fixture.source(BOLT)).unwrap(), before);
}

#[test]
fn complete_partial_cli_accepts_selected_names_and_excludes_other_write_modes() {
    let cli = Cli::try_parse_from([
        "xtask",
        "codegen",
        "--complete-partial",
        BOLT,
        "--complete-partial",
        BOUNCE,
        "--check",
    ])
    .unwrap();
    assert!(
        matches!(cli.cmd, Cmd::Codegen { check: true, complete_partial, .. }
        if complete_partial == [BOLT, BOUNCE])
    );
    for other in [
        vec!["--reclaim", BOLT],
        vec!["--complete-stub", BOLT],
        vec!["--promote-generated", BOLT],
        vec!["--hold-back", BOLT, "--hold-back-reason", "fixture"],
        vec!["--adopt-stub", BOLT],
        vec!["--tables"],
        vec!["--registry"],
        vec!["--subtypes"],
    ] {
        let mut args = vec!["xtask", "codegen", "--complete-partial", BOUNCE];
        args.extend(other);
        assert!(Cli::try_parse_from(args).is_err());
    }
}
