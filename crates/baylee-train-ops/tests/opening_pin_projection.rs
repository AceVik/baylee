//! Abstract metadata only. No inputs, actions, engine, weights or file access.

use baylee_train_ops::opening_pins::{Assignment, Binding, Evidence, Observation, Proof, project};
use serde_json::json;

const A: &str = "aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa";
const B: &str = "bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb";
const C: &str = "cccccccccccccccccccccccccccccccccccccccccccccccccccccccccccccccc";
const D: &str = "dddddddddddddddddddddddddddddddddddddddddddddddddddddddddddddddd";
const E: &str = "eeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeee";
const F: &str = "ffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffff";
const G: &str = "0123456789abcdef0123456789abcdef0123456789abcdef0123456789abcdef";
const H: &str = "9876543210abcdef9876543210abcdef9876543210abcdef9876543210abcdef";

fn metadata() -> ([Assignment<'static>; 2], [Evidence<'static>; 2]) {
    let order = [
        Assignment {
            id: "z",
            role: "dev",
            window: "CombatBegin",
            position_sha256: A,
            offer_sha256: G,
        },
        Assignment {
            id: "a",
            role: "fit",
            window: "FirstMain",
            position_sha256: B,
            offer_sha256: H,
        },
    ];
    let evidence = order.map(|slot| {
        let (phase, step) = if slot.id == "z" {
            ("Combat", "CombatBegin")
        } else {
            ("FirstMain", "Main")
        };
        let initial = Observation {
            phase,
            step,
            view_sha256: C,
            pending_sha256: D,
        };
        let opening = Proof {
            id: slot.id,
            input_sha256: slot.offer_sha256,
            position_sha256: slot.position_sha256,
            preset_sha256: E,
            initial,
        };
        Evidence {
            slot,
            input_sha256: F,
            opening,
            replay: Proof {
                input_sha256: F,
                ..opening
            },
            divergence: initial,
            win_sha256: G,
            loss_sha256: H,
        }
    });
    (order, evidence)
}

#[test]
fn exact_wire_format_and_release_order() {
    let (order, evidence) = metadata();
    let pins = project(&order, &evidence).unwrap();
    let raw = serde_json::to_value(&pins).unwrap();
    assert_eq!(
        raw,
        json!([
            {
                "split":"dev", "start_step":"combat_begin", "position_sha256":A,
                "preset_sha256":E, "view_sha256":C, "pending_sha256":D,
                "win_sha256":G, "loss_sha256":H
            },
            {
                "split":"fit", "start_step":"first_main", "position_sha256":B,
                "preset_sha256":E, "view_sha256":C, "pending_sha256":D,
                "win_sha256":G, "loss_sha256":H
            }
        ])
    );
    let reread: Vec<Binding> = serde_json::from_value(raw.clone()).unwrap();
    for row in &reread {
        row.validate().unwrap();
    }
    assert_eq!(serde_json::to_value(reread).unwrap(), raw);
}

#[test]
fn no_partial_duplicate_or_reordered_selection() {
    let (order, mut evidence) = metadata();
    assert!(project(&[], &[]).is_err());
    assert!(project(&order, &evidence[..1]).is_err());
    assert!(project(&order[..1], &evidence).is_err());
    assert!(project(&[order[0]; 2], &[evidence[0]; 2]).is_err());
    evidence.swap(0, 1);
    assert!(project(&order, &evidence).is_err());
}

#[test]
fn identity_and_position_are_independently_unique() {
    let (mut order, mut evidence) = metadata();
    order[1].id = order[0].id;
    evidence[1].slot = order[1];
    evidence[1].opening.id = order[1].id;
    evidence[1].replay.id = order[1].id;
    assert!(project(&order, &evidence).is_err());
    let (mut order, mut evidence) = metadata();
    order[1].position_sha256 = order[0].position_sha256;
    evidence[1].slot = order[1];
    evidence[1].opening.position_sha256 = order[1].position_sha256;
    evidence[1].replay.position_sha256 = order[1].position_sha256;
    assert!(project(&order, &evidence).is_err());
}

#[test]
fn reject_inconsistent_proof_even_on_last_row() {
    let (order, evidence) = metadata();
    let changes: &[fn(&mut Evidence<'static>)] = &[
        |r| r.slot.role = "dev",
        |r| r.slot.window = "CombatBegin",
        |r| r.opening.id = "z",
        |r| r.replay.id = "z",
        |r| r.opening.input_sha256 = A,
        |r| r.replay.input_sha256 = A,
        |r| r.opening.position_sha256 = A,
        |r| r.replay.position_sha256 = A,
        |r| r.replay.preset_sha256 = A,
        |r| r.replay.initial.phase = "Combat",
        |r| r.divergence.step = "CombatBegin",
        |r| r.divergence.view_sha256 = B,
        |r| r.replay.initial.pending_sha256 = C,
        |r| r.loss_sha256 = "truncated",
        |r| r.win_sha256 = "",
    ];
    for (index, change) in changes.iter().enumerate() {
        let mut altered = evidence;
        change(&mut altered[1]);
        assert!(project(&order, &altered).is_err(), "change {index}");
    }
}

#[test]
fn internally_consistent_but_unscheduled_phase_or_invalid_role_fails() {
    let (mut order, mut evidence) = metadata();
    order[0].window = "FirstMain";
    evidence[0].slot = order[0];
    assert!(project(&order, &evidence).is_err());
    order[0].window = "CombatBegin";
    order[0].role = "other";
    evidence[0].slot = order[0];
    assert!(project(&order, &evidence).is_err());
}

#[test]
fn reject_non_literal_wire_step_and_unknown_fields() {
    let (order, evidence) = metadata();
    let mut row = serde_json::to_value(&project(&order, &evidence).unwrap()[0]).unwrap();
    for invalid in [
        json!({"combat_begin":null}),
        json!("CombatBegin"),
        json!(null),
    ] {
        row["start_step"] = invalid;
        assert!(serde_json::from_value::<Binding>(row.clone()).is_err());
    }
    row["start_step"] = json!("combat_begin");
    row["extra"] = json!(false);
    assert!(serde_json::from_value::<Binding>(row).is_err());
}
