use super::{
    Approved, Assignment, Binding, Evidence, FORMAT, ScenarioBinding, ScenarioEvidence, project,
};
use crate::opening_pins::{Observation, Proof};
use serde_json::json;

const A: &str = "aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa";
const B: &str = "bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb";

fn metadata() -> (Approved<'static>, ScenarioEvidence<'static>) {
    let assignment = Assignment {
        id: "row",
        role: "fit",
        window: "FirstMain",
        offer_sha256: A,
        position_sha256: B,
    };
    let initial = Observation {
        phase: "FirstMain",
        step: "Main",
        view_sha256: A,
        pending_sha256: B,
    };
    let opening = Proof {
        id: assignment.id,
        input_sha256: A,
        position_sha256: B,
        preset_sha256: A,
        initial,
    };
    let evidence = Evidence {
        slot: assignment,
        input_sha256: B,
        opening,
        replay: Proof {
            input_sha256: B,
            ..opening
        },
        divergence: initial,
        win_sha256: A,
        loss_sha256: B,
    };
    (
        Approved {
            assignment,
            format: FORMAT,
            preset_sha256: A,
        },
        ScenarioEvidence {
            evidence,
            slot_format: FORMAT,
            slot_preset_sha256: A,
            opening_format: FORMAT,
            replay_format: FORMAT,
        },
    )
}

#[test]
fn requires_all_independent_versions_and_presets() {
    let (order, row) = metadata();
    assert!(project(&[order], &[]).is_err());
    assert!(project(&[order], &[row, row]).is_err());
    assert!(
        project(
            &[Approved {
                format: "other",
                ..order
            }],
            &[row]
        )
        .is_err()
    );
    assert!(
        project(
            &[Approved {
                preset_sha256: B,
                ..order
            }],
            &[row]
        )
        .is_err()
    );
    for changed in [
        ScenarioEvidence {
            slot_format: "other",
            ..row
        },
        ScenarioEvidence {
            opening_format: "other",
            ..row
        },
        ScenarioEvidence {
            replay_format: "other",
            ..row
        },
        ScenarioEvidence {
            slot_preset_sha256: B,
            ..row
        },
    ] {
        assert!(project(&[order], &[changed]).is_err());
    }
    let mut changed = row;
    changed.evidence.replay.preset_sha256 = B;
    assert!(project(&[order], &[changed]).is_err());
    changed.evidence.opening.preset_sha256 = B;
    assert!(project(&[order], &[changed]).is_err());
    let mut changed = row;
    changed.evidence.divergence.pending_sha256 = A;
    assert!(project(&[order], &[changed]).is_err());
}

#[test]
fn versioned_wire_is_strict_at_both_object_boundaries() -> anyhow::Result<()> {
    let (order, row) = metadata();
    let bytes = serde_json::to_string(&project(&[order], &[row])?)?;
    let pins: Vec<ScenarioBinding> = serde_json::from_str(&bytes)?;
    assert_eq!(pins[0].format, "sol_scenario_v1");
    let opening = &pins[0].opening;
    assert_eq!(opening.win_sha256, A);
    assert_eq!(opening.loss_sha256, B);
    assert!(serde_json::from_str::<Vec<Binding>>(&bytes).is_err());
    let positional = json!(["fit", "first_main", B, A, A, B, A, B]);
    for malformed in [
        json!([opening]),
        json!([[FORMAT, opening]]),
        json!([{"format":FORMAT, "opening":positional}]),
        json!([{"format":"other", "opening":opening}]),
        json!([{"format":FORMAT, "opening":opening, "extra":true}]),
    ] {
        assert!(serde_json::from_value::<Vec<ScenarioBinding>>(malformed).is_err());
    }
    for (field, insertion) in [
        (r#""format":"#, r#""format":"sol_scenario_v1","#),
        (r#""split":"#, r#""split":"fit","#),
        (r#""split":"#, r#""extra":true,"#),
    ] {
        let changed = bytes.replacen(field, &format!("{insertion}{field}"), 1);
        assert!(serde_json::from_str::<Vec<ScenarioBinding>>(&changed).is_err());
    }
    Ok(())
}
