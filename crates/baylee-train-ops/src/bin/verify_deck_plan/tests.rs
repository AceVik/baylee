use super::*;
use std::io::Cursor;

#[test]
fn source_coverage_requires_one_receipt_version_without_forcing_table_output() -> Result<()> {
    let strict = Args::try_parse_from(["verify_deck_plan", ".", "--require-subtype-sources"])?;
    let both = Args::try_parse_from([
        "verify_deck_plan",
        "--require-subtype-menus=by-table",
        "--require-subtype-sources",
        ".",
    ])?;
    let old = Args::try_parse_from(["verify_deck_plan", ".", "--require-subtype-menus"])?;
    assert!(strict.requires_casts() && strict.requires_subtype_menus());
    assert!(strict.casts.subtype_report.is_none());
    assert!(matches!(
        both.casts.subtype_report,
        Some(SubtypeReport::ByTable)
    ));
    let (_, _, game) = frames();
    let mut legacy = game["plan_probe"]["trace"].clone();
    let mut coverage = json!(casts::Totals::default());
    for axis in ["mana_cast", "subtype_bonus"] {
        coverage[axis] = json!({
            "casts_with_match":0,"unknown_copies":0,"unmatched_copies":0,"matched_copies":0,
            "menus_with_match":0,"menus_with_contrast":0
        });
    }
    legacy["e11_cast_coverage"] = coverage;
    let mut current = legacy.clone();
    current["e11_cast_coverage"]["subtype_sources"] = json!({
        "menus_with_source":0,"source_copies":0,"menus_with_cast":0,"menus_with_alternatives":0
    });
    let add = |report: &mut Evidence, receipt: &Value| report.add(receipt, 2, &json!(11), false);
    let mut report = Evidence::default();
    add(&mut report, &legacy)?;
    report.check_casts(&old)?;
    assert!(report.check_casts(&strict).is_err());
    assert!(json!(&report.casts).get("subtype_sources").is_none());
    assert!(add(&mut report, &current).is_err());
    let mut report = Evidence::default();
    add(&mut report, &current)?;
    report.check_casts(&strict)?;
    report.check_casts(&both)?;
    let hand = Args::try_parse_from([
        "verify_deck_plan",
        ".",
        "--require-subtype-hand",
        "--require-subtype-menus=by-table",
    ])?;
    assert!(hand.requires_subtype_sources());
    assert!(report.check_casts(&hand).is_err());
    let mut latest = current.clone();
    latest["e11_cast_coverage"]["subtype_hand"] = json!({
        "menus_with_source":0,"source_copies":0,"menus_with_legal":0,
        "legal_copies":0,"menus_with_candidate":0,"candidate_copies":0
    });
    assert!(add(&mut report, &latest).is_err());
    let mut full = Evidence::default();
    add(&mut full, &latest)?;
    full.check_casts(&hand)?;
    assert!(add(&mut full, &current).is_err());
    latest["e11_cast_coverage"]
        .as_object_mut()
        .unwrap()
        .remove("subtype_sources");
    assert!(add(&mut Evidence::default(), &latest).is_err());
    assert!(add(&mut report, &legacy).is_err());
    current["e11_cast_coverage"]
        .as_object_mut()
        .unwrap()
        .remove("subtype_bonus");
    assert!(add(&mut Evidence::default(), &current).is_err());
    Ok(())
}

#[test]
fn subtype_menu_coverage_must_be_consistent_across_games() -> Result<()> {
    let strict = Args::try_parse_from(["verify_deck_plan", ".", "--require-subtype-menus"])?;
    let pairs =
        Args::try_parse_from(["verify_deck_plan", "--require-subtype-menus=by-table", "."])?;
    assert!(matches!(
        pairs.casts.subtype_report,
        Some(SubtypeReport::ByTable)
    ));
    assert!(matches!(
        strict.casts.subtype_report,
        Some(SubtypeReport::Summary)
    ));
    let old = Args::try_parse_from(["verify_deck_plan", ".", "--require-mana-menus"])?;
    let (_, _, game) = frames();
    let mut legacy = game["plan_probe"]["trace"].clone();
    let mut coverage = json!(casts::Totals::default());
    for key in ["priority_menus", "menus_with_hand_casts"] {
        coverage[key] = json!(1);
    }
    for key in [
        "legal_hand_casts",
        "linked_creatures",
        "partner_copies",
        "unknown_entry_copies",
    ] {
        coverage[key] = json!(2);
    }
    coverage["mana_cast"] = json!({
        "casts_with_match":0,"unknown_copies":2,"unmatched_copies":0,"matched_copies":0,
        "menus_with_match":0,"menus_with_contrast":0
    });
    legacy["e11_cast_coverage"] = coverage;
    let mut current = legacy.clone();
    current["e11_cast_coverage"]["subtype_bonus"] = json!({
        "casts_with_match":1,"unknown_copies":0,"unmatched_copies":1,"matched_copies":1,
        "menus_with_match":1,"menus_with_contrast":1
    });
    let add = |report: &mut Evidence, receipt: &Value| report.add(receipt, 2, &json!(11), false);
    let mut report = Evidence::default();
    assert!(strict.requires_casts());
    assert!(report.check_casts(&strict).is_err());
    add(&mut report, &legacy)?;
    report.check_casts(&old)?;
    assert!(report.check_casts(&pairs).is_err());
    assert!(report.check_casts(&strict).is_err());
    assert!(add(&mut report, &current).is_err());
    let mut report = Evidence::default();
    for _ in 0..2 {
        let (mana, subtype) = add(&mut report, &current)?;
        assert!(mana.is_some());
        let subtype = subtype.unwrap();
        assert_eq!(subtype.menus_with_match, 1);
        assert_eq!(subtype.menus_with_contrast, 1);
    }
    report.check_casts(&strict)?;
    report.check_casts(&old)?;
    let totals = json!(&report.casts);
    assert_eq!(totals["subtype_bonus"]["menus_with_contrast"], 2);
    assert_eq!(totals["mana_cast"]["menus_with_match"], 0);
    assert!(add(&mut report, &legacy).is_err());
    let mut malformed = current.clone();
    malformed["e11_cast_coverage"]["subtype_bonus"] = Value::Null;
    assert!(add(&mut Evidence::default(), &malformed).is_err());
    malformed["e11_cast_coverage"]["subtype_bonus"] = json!({
        "casts_with_match":0,"unknown_copies":2,"unmatched_copies":0,"matched_copies":0,
        "menus_with_match":0,"menus_with_contrast":0
    });
    add(&mut report, &malformed)?;
    report.check_casts(&strict)?;
    let mana = current["e11_cast_coverage"]["mana_cast"]
        .as_object_mut()
        .unwrap();
    mana.remove("menus_with_match");
    mana.remove("menus_with_contrast");
    assert!(add(&mut Evidence::default(), &current).is_err());
    Ok(())
}

#[test]
fn mana_cast_coverage_is_optional_only_for_whole_trials() -> Result<()> {
    let strict = Args::try_parse_from(["verify_deck_plan", ".", "--require-mana-casts"])?;
    let old = Args::try_parse_from(["verify_deck_plan", ".", "--require-casts"])?;
    let (_, _, game) = frames();
    let mut legacy = game["plan_probe"]["trace"].clone();
    legacy["e11_cast_coverage"] = json!(casts::Totals::default());
    let mut current = legacy.clone();
    current["e11_cast_coverage"]["mana_cast"] = json!({
        "casts_with_match":0,"unknown_copies":0,"unmatched_copies":0,"matched_copies":0
    });
    let add = |report: &mut Evidence, receipt: &Value| report.add(receipt, 2, &json!(11), true);
    let mut report = Evidence::default();
    assert!(report.check_casts(&strict).is_err());
    add(&mut report, &legacy)?;
    report.check_casts(&old)?;
    assert!(report.check_casts(&strict).is_err());
    assert!(json!(&report.casts).get("mana_cast").is_none());
    assert!(add(&mut report, &current).is_err());
    let mut report = Evidence::default();
    add(&mut report, &current)?;
    report.check_casts(&strict)?;
    assert!(add(&mut report, &legacy).is_err());
    let menus = Args::try_parse_from(["verify_deck_plan", ".", "--require-mana-menus"])?;
    assert!(report.check_casts(&menus).is_err());
    let mut latest = current.clone();
    latest["e11_cast_coverage"]["mana_cast"]["menus_with_match"] = json!(0);
    latest["e11_cast_coverage"]["mana_cast"]["menus_with_contrast"] = json!(0);
    assert!(add(&mut report, &latest).is_err());
    let mut report = Evidence::default();
    add(&mut report, &latest)?;
    report.check_casts(&menus)?;
    assert!(add(&mut report, &current).is_err());
    Ok(())
}

#[test]
fn cast_coverage_requires_frames_and_all_games() -> Result<()> {
    let mut report = Evidence::default();
    let mut receipt = json!({
        "exact_record_sha256":"a".repeat(64),
        "replayed_e11_rows":{"converted":1,"trigger_orders":0,"single_groups":0},
        "e11_cast_coverage":casts::Totals::default()
    });
    assert!(report.add(&receipt, 1, &json!(11), true).is_err());
    receipt["e11_bindings"] = json!({});
    report.add(&receipt, 1, &json!(11), true)?;
    receipt.as_object_mut().unwrap().remove("e11_cast_coverage");
    assert!(report.add(&receipt, 1, &json!(11), true).is_err());
    let mut legacy = Evidence::default();
    legacy.add(&receipt, 1, &json!(11), true)?;
    receipt["e11_cast_coverage"] = json!(casts::Totals::default());
    assert!(legacy.add(&receipt, 1, &json!(11), true).is_err());
    Ok(())
}

#[test]
fn replay_receipts_cover_every_row_with_one_consistent_mode() -> Result<()> {
    let mut report = Evidence::default();
    let encoder = json!(11);
    let mut receipt = json!({"exact_record_sha256":"a".repeat(64)});
    assert!(report.add(&receipt, 3, &encoder, true).is_err());
    receipt["replayed_e11_rows"] = json!({"converted":1,"trigger_orders":1,"single_groups":1});
    assert!(report.add(&receipt, 2, &encoder, true).is_err());
    assert!(report.add(&receipt, 3, &json!(10), true).is_err());
    report.add(&receipt, 3, &encoder, true)?;
    assert_eq!(report.totals.trigger_orders, 1);
    assert!(report.add(&json!({}), 3, &encoder, false).is_err());
    receipt["replayed_e11_rows"]["converted"] = json!(u64::MAX);
    assert!(report.add(&receipt, 1, &encoder, true).is_err());
    receipt["replayed_e11_rows"]["converted"] = json!(1);
    receipt["exact_record_sha256"] = json!("torn");
    assert!(report.add(&receipt, 3, &encoder, true).is_err());
    receipt
        .as_object_mut()
        .unwrap()
        .remove("exact_record_sha256");
    assert!(
        Evidence::default()
            .add(&receipt, 3, &encoder, true)
            .is_err()
    );
    Ok(())
}

fn fixture() -> (Vec<String>, Value, Value) {
    let header = json!({"schema":"deck_plan_trace_v1", "game":{"seat":0}});
    let frame = json!({"turn":1,"entities":[null,[0.0,0.0,0.0,0.0]]});
    let mut lines = vec![format!("{header}\n")];
    for (ordinal, seq) in [1, 4].into_iter().enumerate() {
        let value = json!({"ordinal":ordinal,"decision_seq":seq,
            "pending_sha256":"a".repeat(64),"encoded_state_sha256":"b".repeat(64),
            "candidates_sha256":"c".repeat(64),"frame":frame});
        lines.push(format!("{value}\n"));
    }
    let game = json!({"decisions":6, "turn":2, "plan_probe":{
        "first_entity_match":frame, "with_entity_input":2,"neural_decisions":2,
        "trace":{"rows":2,"sha256":hex(&Sha256::digest(lines.concat().as_bytes()))}
    }});
    (lines, header, game)
}

#[test]
fn order_truncation_and_header_are_checked_independently_of_receipt() {
    let (mut lines, mut header, mut game) = fixture();
    let check = |lines: &[String], header: &Value, game: &mut Value| {
        let data = lines.concat();
        game["plan_probe"]["trace"]["sha256"] = json!(hex(&Sha256::digest(data.as_bytes())));
        check_file(Cursor::new(data), header, game, &[[0.; 4]])
    };
    assert_eq!(check(&lines, &header, &mut game).unwrap(), 2);
    lines.swap(1, 2);
    assert!(check(&lines, &header, &mut game).is_err());
    lines.swap(1, 2);
    assert!(check(&lines[..2], &header, &mut game).is_err());
    header["game"]["seat"] = json!(1);
    assert!(check(&lines, &header, &mut game).is_err());
}

#[test]
fn a_foreign_signal_or_a_corrupted_seal_is_rejected() {
    let (lines, header, mut game) = fixture();
    let data = lines.concat();
    assert!(check_file(Cursor::new(&data), &header, &game, &[[1.; 4]]).is_err());
    game["plan_probe"]["trace"]["sha256"] = json!("d".repeat(64));
    assert!(check_file(Cursor::new(&data), &header, &game, &[[0.; 4]]).is_err());
}

fn seal(receipt: &mut Value) {
    let hash = fingerprint(&json!([
        "deck_plan_frames_v1",
        receipt["sha256"],
        receipt["exact_record_sha256"],
        receipt["e11_bindings"]["rows"]
    ]))
    .unwrap();
    receipt["e11_bindings"]["sha256"] = json!(hash);
}

fn frames() -> (String, Value, Value) {
    let (mut lines, header, mut game) = fixture();
    // Whitespace is part of the row hash. Only the final LF is excluded.
    lines[1].insert(0, ' ');
    let data = lines.concat();
    let mut rows = Vec::new();
    for (i, seq) in [1, 4].into_iter().enumerate() {
        let line = lines[i + 1].strip_suffix('\n').unwrap();
        rows.push(json!({
            "kind":"converted", "ordinal":i, "decision_seq":seq, "seat":0,
            "row_sha256":hex(&Sha256::digest(line.as_bytes())),
            "input_n":4 + i * 4, "seat_input":i * 3, "step_cursor":2 + i * 5,
            "frame_sha256":"a".repeat(64)
        }));
    }
    let receipt = &mut game["plan_probe"]["trace"];
    receipt["sha256"] = json!(hex(&Sha256::digest(data.as_bytes())));
    receipt["exact_record_sha256"] = json!("d".repeat(64));
    receipt["replayed_e11_rows"] = json!({"converted":2,"trigger_orders":0,"single_groups":0});
    receipt["e11_bindings"] = json!({"schema":"deck_plan_frames_v1","rows":rows});
    seal(receipt);
    (data, header, game)
}

#[test]
fn frame_binding_rejects_replaced_or_unordered_rows_even_when_resealed() {
    let (data, header, game) = frames();
    let check = |g: &Value| check_file(Cursor::new(&data), &header, g, &[[0.; 4]]);
    assert_eq!(check(&game).unwrap(), 2);
    for (key, wrong) in [
        ("input_n", json!(4)),
        ("seat_input", json!(0)),
        ("step_cursor", json!(1)),
        ("step_cursor", json!(u64::MAX)),
        ("kind", json!("unknown")),
        ("ordinal", json!(0)),
        ("decision_seq", json!(1)),
        ("seat", json!(1)),
        ("row_sha256", json!("a".repeat(64))),
        ("frame_sha256", json!("torn")),
        ("extra", Value::Null),
    ] {
        let mut modified = game.clone();
        let receipt = &mut modified["plan_probe"]["trace"];
        receipt["e11_bindings"]["rows"][1][key] = wrong;
        seal(receipt);
        assert!(check(&modified).is_err(), "{key}");
    }
    for len in [1, 3] {
        let mut modified = game.clone();
        let receipt = &mut modified["plan_probe"]["trace"];
        receipt["e11_bindings"]["rows"]
            .as_array_mut()
            .unwrap()
            .resize(len, Value::Null);
        seal(receipt);
        assert!(check(&modified).is_err());
    }
}

#[test]
fn input_only_bindings_have_no_frame_fields_and_match_each_count() {
    let (data, header, mut game) = frames();
    let check = |g: &Value| check_file(Cursor::new(&data), &header, g, &[[0.; 4]]);
    let receipt = &mut game["plan_probe"]["trace"];
    for (i, kind) in ["single_group", "trigger_order"].into_iter().enumerate() {
        let row = &mut receipt["e11_bindings"]["rows"][i];
        row["kind"] = json!(kind);
        for field in ["input_n", "seat_input", "step_cursor", "frame_sha256"] {
            row.as_object_mut().unwrap().remove(field);
        }
    }
    seal(receipt);
    assert!(check(&game).is_err());
    game["plan_probe"]["trace"]["replayed_e11_rows"] =
        json!({"converted":0,"trigger_orders":1,"single_groups":1});
    assert_eq!(check(&game).unwrap(), 2);
    let receipt = &mut game["plan_probe"]["trace"];
    receipt["e11_bindings"]["rows"][0]["input_n"] = Value::Null;
    seal(receipt);
    assert!(check(&game).is_err());
}

#[test]
fn frame_receipts_are_bound_to_one_record_and_required_consistently() -> Result<()> {
    let (data, header, mut game) = frames();
    let mut evidence = Evidence::default();
    let receipt = &mut game["plan_probe"]["trace"];
    evidence.add(receipt, 2, &json!(11), false)?;
    assert!(evidence.mode == Some(Mode::Frames));
    let mut legacy = receipt.clone();
    legacy.as_object_mut().unwrap().remove("e11_bindings");
    assert!(evidence.add(&legacy, 2, &json!(11), false).is_err());
    let mut older = Evidence::default();
    older.add(&legacy, 2, &json!(11), true)?;
    assert!(older.mode == Some(Mode::Replay));
    assert!(older.add(receipt, 2, &json!(11), false).is_err());
    receipt["exact_record_sha256"] = json!("f".repeat(64));
    assert!(check_file(Cursor::new(&data), &header, &game, &[[0.; 4]]).is_err());
    game["plan_probe"]["trace"]["e11_bindings"] = Value::Null;
    assert!(check_file(Cursor::new(&data), &header, &game, &[[0.; 4]]).is_err());
    Ok(())
}
