use super::*;
use serde_json::json;
fn golden() -> Value {
    serde_json::from_str(include_str!("fixtures/python_golden.json")).unwrap()
}
fn comparison(c: &Value, r: &Value) -> Result<Value> {
    let g = golden();
    compare(c, r, &g["provenance"], &g["provenance"], 100, false)
}
#[test]
fn python_golden_metrics_and_reporting_match() {
    let g = golden();
    let mut actual = comparison(&g["candidate"], &g["reference"]).unwrap();
    let mut expected = g["comparison"].clone();
    // The archived Python report predates the sign test and strict raw aborts.
    for added in ["sign_test", "strict_aborts"] {
        actual.as_object_mut().unwrap().remove(added);
    }
    // Bootstrap stream is explicitly versioned; compare every deterministic field.
    actual["paired_uncertainty"]
        .as_object_mut()
        .unwrap()
        .remove("bootstrap_rng");
    actual["paired_uncertainty"]
        .as_object_mut()
        .unwrap()
        .remove("table_bootstrap_95_percent_interval");
    expected["paired_uncertainty"]
        .as_object_mut()
        .unwrap()
        .remove("table_bootstrap_95_percent_interval");
    assert_eq!(actual, expected);
}
/// A strict raw evaluation of `outcomes` (None: a strict abort) against a fixed model.
fn strict(model: &str, outcomes: &[Option<f64>]) -> Value {
    let rows: Vec<_> = outcomes
        .iter()
        .enumerate()
        .map(|(deal, outcome)| {
            let mut row = json!({"table":deal / 2,"seed":7 + deal / 2,"decks":["a","b"],"focal_seat":deal % 2,
                "game":format!("{}/seat{}", deal / 2, deal % 2),"net_utility":outcome,"base_utility":null,
                "net_capped":false,"base_capped":false});
            if outcome.is_none() {
                row["strict_abort"] = json!({"decision_seq":3,"diagnostic":{"error":"strict raw answer was not offered"}});
            }
            row
        })
        .collect();
    json!({"model":model,"deals":outcomes.len(),"deal_details":rows,"against":"steady","baseline":null,
        "seats":2,"shape":"constructed","teams":[],"deck_split":"test","held_out_cards":false,"first_seed":7,
        "deal_offset":0,"policy_seed":123,"temperature":0.0,"thinking_steps":2,"policy_mode":"raw",
        "policy_contract":"raw_neural_sampler2_v1","no_baseline":true,"strict_raw_policy":true,"precision":"float16",
        "opponent":{"model":"/refs/opp/fp16","legacy_v3":false,"policy":null}})
}
fn strict_provenance(opponent: &str) -> Value {
    json!({"engine_sha256":"e","deck_manifest_sha256":"d","opponent_sha256":opponent,"max_decisions":3500,
        "fair_scouting":true,"holdout_tier":"","generated":0})
}
#[test]
fn strict_raw_aborts_leave_the_partition_and_the_sign_test() {
    let candidate = strict(
        "c",
        &[
            Some(1.),
            Some(1.),
            None,
            Some(0.),
            Some(1.),
            None,
            Some(1.),
            Some(0.),
        ],
    );
    let reference = strict(
        "r",
        &[
            Some(0.),
            Some(1.),
            Some(1.),
            Some(0.),
            Some(0.),
            None,
            Some(0.),
            Some(1.),
        ],
    );
    let p = strict_provenance("o");
    let report = compare(&candidate, &reference, &p, &p, 100, false).unwrap();
    let outcomes = &report["outcomes"];
    assert_eq!(
        [&outcomes["better"], &outcomes["worse"], &outcomes["equal"]],
        [&json!(3), &json!(1), &json!(2)]
    );
    assert_eq!(outcomes["strict_abort_candidate"], 1);
    assert_eq!(outcomes["strict_abort_both"], 1);
    assert_eq!(outcomes["strict_abort_reference"], 0);
    assert_eq!(report["paired_uncertainty"]["deals"], 6);
    assert_eq!(report["sign_test"]["discordant"], 4);
    // Two-sided exact: 2 * (C(4,0) + C(4,1)) / 2^4.
    assert_eq!(report["sign_test"]["two_sided_p"], 0.625);
    // The opponent is the audit of a strict comparison: another one, or none frozen, is refused.
    assert!(
        compare(
            &candidate,
            &reference,
            &p,
            &strict_provenance("x"),
            100,
            false
        )
        .is_err()
    );
    let unfrozen = json!({"opponent_sha256":null});
    let mut q = p.clone();
    q["opponent_sha256"] = unfrozen["opponent_sha256"].clone();
    assert!(compare(&candidate, &reference, &q, &q, 100, false).is_err());
    let mut house = reference.clone();
    house["strict_raw_policy"] = json!(false);
    assert!(compare(&candidate, &house, &p, &p, 100, false).is_err());
    // A missing outcome without a strict abort stays an error.
    let mut broken = reference.clone();
    broken["deal_details"][0]["net_utility"] = Value::Null;
    assert!(compare(&candidate, &broken, &p, &p, 100, false).is_err());
}
#[test]
fn sign_test_is_exact_and_finite_for_thousands_of_deals() {
    let small = super::paired::sign_test(9, 1);
    assert!((small["two_sided_p"].as_f64().unwrap() - 22.0 / 1024.0).abs() < 1e-12);
    let even = super::paired::sign_test(2000, 2000);
    assert!((even["two_sided_p"].as_f64().unwrap() - 1.0).abs() < 1e-12);
    let skewed = super::paired::sign_test(1150, 1000)["two_sided_p"]
        .as_f64()
        .unwrap();
    assert!(skewed > 0.0005 && skewed < 0.002, "{skewed}");
}
#[test]
fn a_supervised_job_is_read_after_its_wrappers() {
    let dir = tempfile::tempdir().unwrap();
    let eval = dir.path().join("eval.json");
    let job = dir.path().join("job.json");
    let mut value = strict("/refs/cand", &[Some(1.), Some(0.)]);
    value["decks_manifest"] = json!("/decks.json");
    std::fs::write(&eval, serde_json::to_vec(&value).unwrap()).unwrap();
    let out = eval.to_str().unwrap();
    let run = json!({"status":"complete","executable_sha256":"nice","command":["/usr/bin/nice","-n","10",
        "/usr/bin/taskset","-c","0-11","/lib/ld-linux-x86-64.so.2","--library-path","/lib","/engine/eval4",
        "--model","/refs/cand","--strict-raw-policy","--raw-policy","--decks-manifest","/decks.json",
        "--max-decisions","3500","--generated","0","--out",out],
        "inputs":{"/engine/eval4":"engine","/decks.json":"decks","/refs/opp/fp16/model.onnx.json":"opponent"}});
    std::fs::write(&job, serde_json::to_vec(&run).unwrap()).unwrap();
    let (_, provenance, _) = read_verified(&eval, &job).unwrap();
    assert_eq!(provenance["engine_sha256"], "engine");
    assert_eq!(provenance["opponent_sha256"], "opponent");
    assert_eq!(provenance["max_decisions"], 3500);
    assert_eq!(provenance["generated"], 0);
}
/// A completed strict raw job of `eval` as a GPU supervisor records it:
/// wrappers, the loader, eval4, then `options` before the outputs.
fn strict_job(eval: &std::path::Path, model: &str, options: &[&str], outputs: &[&str]) -> Value {
    let mut command = vec![
        "/usr/bin/flock",
        "-w",
        "4600",
        "/content/gpu.lock",
        "/usr/bin/taskset",
        "-c",
        "0-11",
        "/usr/bin/env",
        "BAYLEE_EP=cuda",
        "/lib/ld-linux-x86-64.so.2",
        "--library-path",
        "/lib",
        "/engine/eval4",
        "--model",
        model,
        "--opponent-model",
        "/refs/opp",
        "--opponent-policy",
        "raw",
        "--raw-policy",
        "--strict-raw-policy",
        "--ranked-duel-format",
        "commander",
        "--numbers-only",
        "--no-baseline",
        "--decks-manifest",
        "/decks.json",
        "--deck-schedule",
        "fixed",
        "--first-seed",
        "7",
        "--policy-seed",
        "123",
    ];
    command.extend(options);
    command.extend(["--out", eval.to_str().unwrap()]);
    command.extend(outputs);
    json!({"status":"complete","executable_sha256":"flock","command":command,
        "inputs":{"/engine/eval4":"engine","/decks.json":"decks","/refs/opp/fp16/model.onnx.json":"opponent"}})
}
#[test]
fn the_decision_trace_switch_takes_no_value() {
    let dir = tempfile::tempdir().unwrap();
    let eval = dir.path().join("eval.json");
    let mut value = strict("/refs/cand", &[Some(1.), Some(0.)]);
    value["decks_manifest"] = json!("/decks.json");
    atomic_json(&eval, &value).unwrap();
    let job = dir.path().join("job.json");
    let records = dir.path().join("records");
    let records = records.to_str().unwrap();
    // The switch before a valued option: the value stays that option's.
    let run = strict_job(
        &eval,
        "/refs/cand",
        &[
            "--decision-trace",
            "--max-decisions",
            "3500",
            "--record-out",
            records,
        ],
        &[],
    );
    atomic_json(&job, &run).unwrap();
    let (_, provenance, _) = read_verified(&eval, &job).unwrap();
    assert_eq!(provenance["max_decisions"], 3500);
    assert_eq!(provenance["engine_sha256"], "engine");
    assert_eq!(
        outcome_neutral_options(&job).unwrap(),
        json!({"--decision-trace":true,"--record-out":records})
    );
}
#[test]
fn a_traced_run_pairs_with_an_untraced_anchor_of_the_same_deals() {
    let dir = tempfile::tempdir().unwrap();
    let mut verified = Vec::new();
    for (label, outcomes, traced) in [
        ("candidate", [Some(1.), Some(0.), Some(1.), None], true),
        ("anchor", [Some(0.), Some(0.), Some(1.), Some(1.)], false),
    ] {
        let model = format!("/refs/{label}");
        let eval = dir.path().join(format!("{label}.json"));
        let mut value = strict(&model, &outcomes);
        value["decks_manifest"] = json!("/decks.json");
        atomic_json(&eval, &value).unwrap();
        let records = dir.path().join(format!("{label}-records"));
        // The trace block's switch is the last word, as the replay supervisor wrote it.
        let outputs = if traced {
            vec![
                "--record-out",
                records.to_str().unwrap(),
                "--decision-trace",
            ]
        } else {
            vec![]
        };
        let job = dir.path().join(format!("{label}-job.json"));
        atomic_json(
            &job,
            &strict_job(&eval, &model, &["--max-decisions", "3500"], &outputs),
        )
        .unwrap();
        let neutral = outcome_neutral_options(&job).unwrap();
        assert_eq!(
            neutral.as_object().unwrap().len(),
            if traced { 2 } else { 0 }
        );
        verified.push(read_verified(&eval, &job).unwrap());
    }
    let ((c, cp, _), (r, rp, _)) = (&verified[0], &verified[1]);
    // Trace and records are not part of the compared provenance.
    assert_eq!(cp, rp);
    let report = compare(c, r, cp, rp, 100, false).unwrap();
    assert_eq!(report["outcomes"]["better"], 1);
    assert_eq!(report["outcomes"]["equal"], 2);
    assert_eq!(report["outcomes"]["strict_abort_candidate"], 1);
}
#[test]
fn every_eval4_switch_is_read_without_a_value() {
    let options = include_str!("../../../baylee-train/src/bin/eval4/options.rs");
    let args = options
        .split_once("struct Args {")
        .unwrap()
        .1
        .split_once("\n}")
        .unwrap()
        .0;
    let switches: Vec<_> = args
        .lines()
        .filter_map(|line| line.trim().strip_suffix(": bool,"))
        .map(|field| format!("--{}", field.replace('_', "-")))
        .collect();
    assert_eq!(switches.len(), super::paired::EVAL4_SWITCHES.len());
    for switch in &switches {
        assert!(
            super::paired::EVAL4_SWITCHES.contains(&switch.as_str()),
            "{switch} is an eval4 switch: paired_eval4 must read it without a value"
        );
    }
}
#[test]
fn worker_order_does_not_change_statistics() {
    let g = golden();
    let c = g["candidate"].clone();
    let mut r = g["reference"].clone();
    let expected = comparison(&c, &r).unwrap();
    r["deal_details"].as_array_mut().unwrap().reverse();
    assert_eq!(comparison(&c, &r).unwrap(), expected);
}
#[test]
fn cap_is_unknown_and_analytic_bounds_match_python() {
    let g = golden();
    let row = json!({"table":0,"seed":1,"decks":["a","b"],"net_utility":0.5,"base_utility":1.,"net_capped":true,"base_capped":false});
    let mut report = summarize(&json!({"deal_details":[row]}), 100).unwrap();
    report.as_object_mut().unwrap().remove("bootstrap_rng");
    assert_eq!(report, g["capped_summary"]);
}
#[test]
fn focal_rotations_do_not_multiply_independence() {
    let rows:Vec<_>=(0..8).map(|i|json!({"table":i,"seed":i,"decks":["a","b"],"net_utility":f64::from(i%2),"base_utility":0.5,"net_capped":false,"base_capped":false})).collect();
    let a = summarize(&json!({"deal_details":rows}), 100).unwrap();
    let b = summarize(
        &json!({"deal_details":(0..8).flat_map(|_| rows.clone()).collect::<Vec<_>>()}),
        100,
    )
    .unwrap();
    for k in [
        "independent_tables",
        "table_bootstrap_95_percent_interval",
        "bounded_independent_table_95_percent_interval",
    ] {
        assert_eq!(a[k], b[k]);
    }
}
#[test]
fn protocol_and_case_mismatches_rejected() {
    let g = golden();
    let c = &g["candidate"];
    for key in [
        "against",
        "thinking_steps",
        "policy_mode",
        "policy_contract",
    ] {
        let mut r = c.clone();
        r[key] = json!("different");
        assert!(comparison(c, &r).is_err(), "{key}");
    }
    for key in ["seed", "decks", "focal_seat", "base_utility"] {
        let mut r = c.clone();
        r["deal_details"][0][key] = json!(999);
        assert!(comparison(c, &r).is_err(), "{key}");
    }
    let mut r = c.clone();
    r["deal_details"].as_array_mut().unwrap().pop();
    assert!(comparison(c, &r).is_err());
    let mut r = c.clone();
    let row = r["deal_details"][0].clone();
    r["deal_details"].as_array_mut().unwrap().push(row);
    assert!(comparison(c, &r).is_err());
}
#[test]
fn depth_exception_keeps_other_protocol_checks() {
    let g = golden();
    let c = &g["candidate"];
    let mut r = c.clone();
    r["thinking_steps"] = json!(4);
    assert!(comparison(c, &r).is_err());
    let p = &g["provenance"];
    let result = compare(c, &r, p, p, 100, true).unwrap();
    assert_eq!(result["thinking_steps"]["reference"], 4);
    r["against"] = json!("other");
    assert!(compare(c, &r, p, p, 100, true).is_err());
}
#[test]
fn invalid_statistics_fail_closed() {
    assert!(summarize(&json!({"deal_details":[]}), 100).is_err());
    assert!(summarize(&golden()["candidate"], 0).is_err());
    let mut c = golden()["candidate"].clone();
    c["deal_details"][0]["net_utility"] = json!(2.0);
    assert!(summarize(&c, 100).is_err());
}
#[test]
fn raw_boolean_flag_preserves_next_option_and_frozen_job_binding() {
    let root = std::env::temp_dir().join(format!("baylee-eval-{}", uuid::Uuid::now_v7()));
    std::fs::create_dir_all(&root).unwrap();
    let outcome = (|| -> Result<()> {
        let path = root.join("evaluation.json");
        let job = root.join("job.json");
        let mut c = golden()["candidate"].clone();
        c["decks_manifest"] = json!("decks.json");
        atomic_json(&path, &c)?;
        let mut run = json!({"status":"complete","executable_sha256":"engine","inputs":{"decks.json":"decks"},"command":["eval4","--raw-policy","--out",path,"--model","test","--decks-manifest","decks.json","--max-decisions","42"]});
        atomic_json(&job, &run)?;
        let (_, p, h) = read_verified(&path, &job)?;
        assert_eq!(p["max_decisions"], 42);
        assert_eq!(h.len(), 64);
        // The catalog flags take no value either.
        run["command"] = json!([
            "eval4",
            "--catalog-superset",
            "--catalog-drift",
            "--out",
            path,
            "--model",
            "test",
            "--decks-manifest",
            "decks.json",
            "--max-decisions",
            "41",
            "--search",
            "4,2,4"
        ]);
        atomic_json(&job, &run)?;
        assert_eq!(read_verified(&path, &job)?.1["max_decisions"], 41);
        run["status"] = json!("running");
        atomic_json(&job, &run)?;
        assert!(read_verified(&path, &job).is_err());
        Ok(())
    })();
    std::fs::remove_dir_all(root).unwrap();
    outcome.unwrap();
}

#[test]
fn heterogeneous_table_bootstrap_agrees_with_archived_numpy_distribution() {
    let g = golden();
    let actual = summarize(&g["heterogeneous_tables"], 20_000).unwrap();
    let expected = &g["heterogeneous_summary"];
    for key in [
        "paired_difference_with_caps_imputed_half",
        "censoring_bounds_on_observed_tables",
        "bounded_independent_table_95_percent_interval",
    ] {
        let a = &actual[key];
        let b = &expected[key];
        if let (Some(a), Some(b)) = (a.as_f64(), b.as_f64()) {
            assert!((a - b).abs() < 1e-12);
        } else {
            for (a, b) in a.as_array().unwrap().iter().zip(b.as_array().unwrap()) {
                assert!((a.as_f64().unwrap() - b.as_f64().unwrap()).abs() < 1e-12);
            }
        }
    }
    for (a, b) in actual["table_bootstrap_95_percent_interval"]
        .as_array()
        .unwrap()
        .iter()
        .zip(
            expected["table_bootstrap_95_percent_interval"]
                .as_array()
                .unwrap(),
        )
    {
        assert!((a.as_f64().unwrap() - b.as_f64().unwrap()).abs() < 0.015);
    }
}
#[test]
fn a_team_game_is_one_paired_case() {
    let g = golden();
    // One 2v2 table, the net as seats 0 and 2 and as seats 1 and 3, each side
    // written once per seat of its team.
    let team = |utilities: [f64; 4]| {
        let mut run = g["candidate"].clone();
        run["seats"] = json!(4);
        run["teams"] = json!([1, 2, 1, 2]);
        run["deals"] = json!(4);
        run["deal_details"] = (0..4)
            .map(|seat| {
                json!({"table": 0, "seed": 1, "focal_seat": seat, "decks": ["a", "b", "c", "d"],
                    "net_utility": utilities[seat], "net_capped": false,
                    "base_utility": 0.0, "base_capped": false})
            })
            .collect();
        run
    };
    let report = comparison(&team([1.0, 0.0, 1.0, 0.0]), &team([0.0; 4])).unwrap();
    assert_eq!(report["outcomes"]["better"], 1);
    assert_eq!(report["outcomes"]["equal"], 1);
    assert_eq!(
        report["paired_uncertainty"]["deals"], 2,
        "two games, not four rows"
    );
}
