use super::*;
use std::io::Cursor;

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
