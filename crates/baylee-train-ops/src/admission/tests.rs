use super::*;
use flate2::{Compression, write::GzEncoder};
use std::fs::File;
use std::io::Write;

fn row(seat: u8, cursor: u32, terminal: bool) -> Value {
    json!({"game_id":1,"seat":seat,"step_cursor":cursor,"is_terminal":terminal,"is_decision":true,"outcome":if seat==0 {1.0}else{0.0},"head":0,"cand_feat":[[],[]],"pairs":[],"target":{"single_idx":0},"provenance":{"source":"Net","temperature":0.7,"thinking_steps":2,"has_logprob":true,"behavior_logprob":-0.7}})
}

fn setup(edit: impl FnOnce(&mut Vec<Value>, &mut Value)) -> (tempfile::TempDir, PathBuf, PathBuf) {
    let temp = tempfile::tempdir().unwrap();
    let root = temp.path();
    fs::create_dir(root.join("train")).unwrap();
    fs::write(root.join("net.pt"), b"test checkpoint identity only").unwrap();
    let sha = files::sha256(&root.join("net.pt")).unwrap();
    let mut meta = json!({"trajectory_version":2,"encoder_version":8,"policy_provenance_version":2,"sampling_version":2,"action_probability_contract":ACTION_PROBABILITY_CONTRACT,"train_shards":["steps-0.jsonl.gz"],"val_shards":[]});
    let mut rows = vec![
        row(0, 0, false),
        row(1, 0, false),
        row(0, 1, true),
        row(1, 1, true),
    ];
    edit(&mut rows, &mut meta);
    files::atomic_json(&root.join("meta.json"), &meta).unwrap();
    for file in [
        "card_structure.json",
        "card_dsl.bin",
        "card_dsl_back.bin",
        "token_dsl.bin",
    ] {
        fs::write(root.join(file), b"bound fixture").unwrap();
    }
    let mut gz = GzEncoder::new(
        File::create(root.join("train/steps-0.jsonl.gz")).unwrap(),
        Compression::fast(),
    );
    for row in rows {
        serde_json::to_writer(&mut gz, &row).unwrap();
        gz.write_all(b"\n").unwrap();
    }
    gz.finish().unwrap();
    let collection = json!({"version":1,"purpose":"on_policy_training","source_checkpoint_sha256":sha,"mode":"raw","precision":"float32","policy_provenance_version":2,"sampling_version":2,"dataset_files":seal_dataset_files(root,&meta).unwrap(),"games":[{"game_id":1,"source_game":"fixture-game-1","source_run_sha256":"b".repeat(64),"record_sha256":"c".repeat(64),"complete":true,"capped":false,"fallback_answers":0,"refused_answers":0,"unencoded_decisions":0,"seats":[{"seat":0,"role":"learner","checkpoint_sha256":sha,"thinking_steps":2,"temperature":0.7},{"seat":1,"role":"historical","checkpoint_sha256":"a".repeat(64),"thinking_steps":2,"temperature":0.7}]}]});
    let mut collection = collection;
    collection["action_probability_contract"] = json!(ACTION_PROBABILITY_CONTRACT);
    collection["games"][0]["source_run_sha256"] = json!("c".repeat(64));
    collection["games"][0]["record_sha256"] = json!("d".repeat(64));
    collection["games"][0]["source_game"] = json!("fixture-game");
    let manifest = root.join("collection.json");
    files::atomic_json(&manifest, &collection).unwrap();
    let checkpoint = root.join("net.pt");
    (temp, checkpoint, manifest)
}

#[test]
fn admits_a_collection_recording_its_excluded_games() {
    let (temp, checkpoint, manifest) = setup(|_, _| {});
    let mut value: Value = serde_json::from_slice(&fs::read(&manifest).unwrap()).unwrap();
    let excluded = json!({"kind":"excluded_unclean_game","run":"r","source_run_sha256":"c".repeat(64),
        "source_game":"fallback-game","reason":"fallback_answers=1","fallback_answers":1});
    value["excluded_games"] = json!([excluded.clone()]);
    files::atomic_json(&manifest, &value).unwrap();
    let report = admit(temp.path(), &checkpoint, &manifest).unwrap();
    assert_eq!(report["decisions"], 2);
    // A game cannot be both kept and excluded, and a record names its reason.
    let mut both = excluded.clone();
    both["source_game"] = json!("fixture-game");
    value["excluded_games"] = json!([both]);
    files::atomic_json(&manifest, &value).unwrap();
    assert!(admit(temp.path(), &checkpoint, &manifest).is_err());
    value["excluded_games"] = json!([{"kind":"excluded_unclean_game"}]);
    files::atomic_json(&manifest, &value).unwrap();
    assert!(admit(temp.path(), &checkpoint, &manifest).is_err());
}

#[test]
fn admits_only_learner_and_binds_all_content() {
    let (temp, checkpoint, manifest) = setup(|_, _| {});
    let report = admit(temp.path(), &checkpoint, &manifest).unwrap();
    assert_eq!(report["decisions"], 2);
    assert_eq!(
        report["admitted_learner_histories"],
        json!([{"game_id":1,"seat":0}])
    );
    let receipt = temp.path().join("admission.json");
    files::atomic_json(&receipt, &report).unwrap();
    assert_eq!(verify(temp.path(), &checkpoint, &receipt).unwrap(), report);
    fs::write(temp.path().join("token_dsl.bin"), b"changed").unwrap();
    assert!(verify(temp.path(), &checkpoint, &receipt).is_err());
}

#[test]
fn pair_and_subset_frames_stay_in_history_without_action_probability() {
    for head in [1, 2] {
        for claims_probability in [false, true] {
            let (temp, checkpoint, manifest) = setup(|rows, _| {
                let row = &mut rows[0];
                row["head"] = json!(head);
                row["pairs"] = json!([[0, 1], [1, 2]]);
                row["target"] = json!({"multi_mask":[1,1],"free_mask":[1,1]});
                if !claims_probability {
                    row["provenance"]["has_logprob"] = json!(false);
                    row["provenance"]["behavior_logprob"] = json!(0.0);
                }
            });
            let result = admit(temp.path(), &checkpoint, &manifest);
            if claims_probability {
                assert!(result.is_err());
            } else {
                let receipt = result.unwrap();
                assert_eq!(receipt["decisions"], 1);
                assert_eq!(receipt["learner_histories"], 1);
            }
        }
    }
}

/// A dataset and its collection under `contract`; `edit` sees the rows.
fn setup_under(
    contract: ProbabilityContract,
    edit: impl FnOnce(&mut Vec<Value>, &mut Value),
) -> (tempfile::TempDir, PathBuf, PathBuf) {
    let (temp, checkpoint, manifest) = setup(|rows, meta| {
        meta["action_probability_contract"] = json!(contract.name());
        edit(rows, meta);
    });
    let mut value = files::read_json(&manifest).unwrap();
    value["action_probability_contract"] = json!(contract.name());
    files::atomic_json(&manifest, &value).unwrap();
    (temp, checkpoint, manifest)
}

/// The learner's first decision as a combat draw with a probability.
fn combat(rows: &mut [Value], head: u8, kind: u8, free_mask: &Value) {
    let row = &mut rows[0];
    row["head"] = json!(head);
    row["pending_kind"] = json!(kind);
    row["cand_feat"] = json!([[], []]);
    row["pairs"] = json!([[0, 1], [1, 2]]);
    row["target"] = json!({"multi_mask":[1,0],"free_mask":free_mask});
    row["provenance"]["behavior_logprob"] = json!(-1.3);
}

/// Under the combat contract an attackers' subset and a blockers' pair with
/// a free entry carry their probability and count as actor decisions, as a
/// single choice does; the receipt names the contract.
#[test]
fn combat_contract_counts_attacker_and_blocker_draws() {
    for (contract, head, kind) in [ProbabilityContract::Combat, ProbabilityContract::CombatMana]
        .into_iter()
        .flat_map(|contract| {
            [(1, ATTACKERS_PENDING_KIND), (2, BLOCKERS_PENDING_KIND)]
                .map(|(head, kind)| (contract, head, kind))
        })
    {
        let (temp, checkpoint, manifest) = setup_under(contract, |rows, _| {
            combat(rows, head, kind, &json!([1, 1]));
        });
        let report = admit(temp.path(), &checkpoint, &manifest).unwrap();
        assert_eq!(report["decisions"], 2, "head {head}");
        assert_eq!(
            report["collection_contract"]["action_probability_contract"],
            contract.name()
        );
        let receipt = temp.path().join("admission.json");
        files::atomic_json(&receipt, &report).unwrap();
        assert_eq!(verify(temp.path(), &checkpoint, &receipt).unwrap(), report);
    }
}

/// What the combat contract still refuses: a draw without a free entry, a
/// subset other than the attackers', a pair other than the blockers', a
/// probability above zero; and the same draws under the categorical
/// contract, whose datasets admit exactly as before.
#[test]
fn combat_probabilities_outside_the_contract_are_refused() {
    type Edit = fn(&mut Vec<Value>);
    let variants: [(&str, Edit); 5] = [
        ("no free entry", |rows| {
            combat(rows, 1, ATTACKERS_PENDING_KIND, &json!([0, 0]));
        }),
        ("a subset of cards", |rows| {
            combat(rows, 1, 7, &json!([1, 1]));
        }),
        ("an attackers' kind on the pair head", |rows| {
            combat(rows, 2, ATTACKERS_PENDING_KIND, &json!([1, 1]));
        }),
        ("no pending kind", |rows| {
            combat(rows, 1, ATTACKERS_PENDING_KIND, &json!([1, 1]));
            rows[0].as_object_mut().unwrap().remove("pending_kind");
        }),
        ("a positive log-probability", |rows| {
            combat(rows, 2, BLOCKERS_PENDING_KIND, &json!([1, 1]));
            rows[0]["provenance"]["behavior_logprob"] = json!(0.5);
        }),
    ];
    for contract in [ProbabilityContract::Combat, ProbabilityContract::CombatMana] {
        for (why, edit) in variants {
            let (temp, checkpoint, manifest) = setup_under(contract, |rows, _| edit(rows));
            assert!(admit(temp.path(), &checkpoint, &manifest).is_err(), "{why}");
        }
    }
    for (head, kind) in [(1, ATTACKERS_PENDING_KIND), (2, BLOCKERS_PENDING_KIND)] {
        let (temp, checkpoint, manifest) =
            setup_under(ProbabilityContract::Categorical, |rows, _| {
                combat(rows, head, kind, &json!([1, 1]));
            });
        assert!(
            admit(temp.path(), &checkpoint, &manifest).is_err(),
            "head {head} under {ACTION_PROBABILITY_CONTRACT}"
        );
    }
}

/// A dataset under one contract and its collection under the other is no
/// admission, either way round.
#[test]
fn dataset_and_collection_must_name_the_same_contract() {
    for (dataset, collection) in [
        (
            ProbabilityContract::Categorical,
            ProbabilityContract::Combat,
        ),
        (
            ProbabilityContract::Combat,
            ProbabilityContract::Categorical,
        ),
        (ProbabilityContract::Combat, ProbabilityContract::CombatMana),
        (ProbabilityContract::CombatMana, ProbabilityContract::Combat),
    ] {
        let (temp, checkpoint, manifest) = setup_under(dataset, |_, _| {});
        let mut value = files::read_json(&manifest).unwrap();
        value["action_probability_contract"] = json!(collection.name());
        files::atomic_json(&manifest, &value).unwrap();
        assert!(admit(temp.path(), &checkpoint, &manifest).is_err());
    }
    let (temp, checkpoint, manifest) = setup(|_, _| {});
    let mut value = files::read_json(&manifest).unwrap();
    value["action_probability_contract"] = json!("injective_categorical_menu_v3");
    files::atomic_json(&manifest, &value).unwrap();
    assert!(admit(temp.path(), &checkpoint, &manifest).is_err());
}

/// A categorical collection's receipt is the one this admission always
/// issued: its contract field and decision count are unchanged, so receipts
/// issued before the combat contract still verify.
#[test]
fn categorical_receipts_are_unchanged() {
    let (temp, checkpoint, manifest) = setup(|_, _| {});
    let report = admit(temp.path(), &checkpoint, &manifest).unwrap();
    assert_eq!(
        report["collection_contract"],
        json!({"mode":"raw","actor_role":"learner","precision":"float32","thinking_steps":2,
            "temperature":0.7,"action_probability_contract":"injective_categorical_menu_v1"})
    );
    assert_eq!(report["decisions"], 2);
    assert_eq!(
        ProbabilityContract::of(&json!(ACTION_PROBABILITY_CONTRACT)),
        Some(ProbabilityContract::Categorical)
    );
    assert_eq!(
        ProbabilityContract::of(&json!(COMBAT_PROBABILITY_CONTRACT)),
        Some(ProbabilityContract::Combat)
    );
    assert_eq!(
        ProbabilityContract::of(&json!(MANA_PROBABILITY_CONTRACT)),
        Some(ProbabilityContract::CombatMana)
    );
    assert_eq!(
        ProbabilityContract::COLLECTED,
        ProbabilityContract::CombatMana
    );
    assert!(ProbabilityContract::CombatMana.certifies_combat());
    assert!(
        !ProbabilityContract::Combat.certifies_mana_aliases()
            && !ProbabilityContract::Categorical.certifies_mana_aliases()
    );
    assert_eq!(ProbabilityContract::of(&Value::Null), None);
}

#[test]
fn archived_attempt_without_action_contract_is_refused() {
    let (temp, checkpoint, manifest) = setup(|_, meta| {
        meta.as_object_mut()
            .unwrap()
            .remove("action_probability_contract");
    });
    assert!(admit(temp.path(), &checkpoint, &manifest).is_err());
}

#[test]
fn encoder9_admission_requires_real82_column_rows() {
    for width in [0, 80, 82] {
        let (temp, checkpoint, manifest) = setup(|rows, meta| {
            meta["encoder_version"] = json!(9);
            meta["global_feat_width"] = json!(82);
            for row in rows {
                row["state"] = json!({"global_feat":vec![0.0;width]});
            }
        });
        assert_eq!(
            admit(temp.path(), &checkpoint, &manifest).is_ok(),
            width == 82
        );
    }
}

#[test]
fn rejects_broken_history_and_off_policy_actions() {
    for variant in 0..7 {
        let (temp, checkpoint, manifest) = setup(|rows, meta| match variant {
            0 => rows[2]["step_cursor"] = json!(2),
            1 => rows[2]["is_terminal"] = json!(false),
            2 => rows[0]["provenance"]["source"] = json!("House"),
            3 => rows[0]["provenance"]["has_logprob"] = json!(false),
            4 => rows[0]["provenance"]["thinking_steps"] = json!(8),
            5 => meta["ppo_eligible"] = json!(false),
            _ => {
                rows[0]["head"] = json!(1);
                rows[0]["target"] = json!({"multi_mask":[1,0],"free_mask":[1]});
            }
        });
        assert!(
            admit(temp.path(), &checkpoint, &manifest).is_err(),
            "variant {variant}"
        );
    }
}

/// A runtime fallback on a neural seat (the house's answer, no probability)
/// is admitted; one that claims a probability is not.
#[test]
fn a_runtime_fallback_without_probability_is_admitted() {
    for (logprob, admitted) in [(false, true), (true, false)] {
        let (temp, checkpoint, manifest) = setup(|rows, _| {
            rows[0]["provenance"]["source"] = json!("House");
            rows[0]["provenance"]["has_logprob"] = json!(logprob);
            if !logprob {
                rows[0]["provenance"]["behavior_logprob"] = json!(0.0);
            }
        });
        assert_eq!(
            admit(temp.path(), &checkpoint, &manifest).is_ok(),
            admitted,
            "has_logprob {logprob}"
        );
    }
}

/// A blocker draw without probability (`sample_pairs_constrained` /
/// `injective_categorical_menu_v1`): it is admitted but counts as no actor
/// decision, and excluded neural actions must carry a zero logprob.
#[test]
fn a_blocker_draw_without_probability_is_admitted_but_not_counted() {
    let undrawn = |rows: &mut Vec<Value>, head: u8, logprob: f64| {
        rows[0]["head"] = json!(head);
        rows[0]["cand_feat"] = json!([[], []]);
        rows[0]["pairs"] = json!([[], []]);
        if head != 0 {
            rows[0]["target"] = json!({"multi_mask":[1,0],"free_mask":[1,0]});
        }
        rows[0]["provenance"]["has_logprob"] = json!(false);
        rows[0]["provenance"]["behavior_logprob"] = json!(logprob);
    };
    let (temp, checkpoint, manifest) = setup(|rows, _| undrawn(rows, 2, 0.0));
    let report = admit(temp.path(), &checkpoint, &manifest).unwrap();
    assert_eq!(report["decisions"], 1);
    for (head, logprob) in [(0, -0.7), (1, -0.7), (2, -0.7)] {
        let (temp, checkpoint, manifest) = setup(|rows, _| undrawn(rows, head, logprob));
        assert!(
            admit(temp.path(), &checkpoint, &manifest).is_err(),
            "head {head}, logprob {logprob}"
        );
    }
}

#[test]
fn rejects_unbound_roles_and_invalid_games() {
    for variant in 0..5 {
        let (temp, checkpoint, manifest) = setup(|_, _| {});
        let mut value = files::read_json(&manifest).unwrap();
        match variant {
            0 => value["games"][0]["capped"] = json!(true),
            1 => value["games"][0]["fallback_answers"] = json!(1),
            2 => value["games"][0]["seats"][0]["checkpoint_sha256"] = json!("b".repeat(64)),
            3 => value["purpose"] = json!("development_evaluation"),
            _ => value["games"][0]["seats"][0]["role"] = json!("unknown"),
        }
        files::atomic_json(&manifest, &value).unwrap();
        assert!(
            admit(temp.path(), &checkpoint, &manifest).is_err(),
            "variant {variant}"
        );
    }
}

#[test]
fn original_source_namespace_cannot_be_counted_as_multiple_converted_games() {
    for variant in 0..4 {
        let (temp, checkpoint, manifest) = setup(|rows, _| {
            let duplicate = rows
                .iter()
                .cloned()
                .map(|mut row| {
                    row["game_id"] = json!(2);
                    row
                })
                .collect::<Vec<_>>();
            rows.extend(duplicate);
        });
        let mut value = files::read_json(&manifest).unwrap();
        let mut second = value["games"][0].clone();
        second["game_id"] = json!(2);
        match variant {
            1 => second["record_sha256"] = json!("e".repeat(64)),
            2 => second["source_game"] = json!("different-original-game"),
            3 => second["source_run_sha256"] = json!("f".repeat(64)),
            _ => {}
        }
        value["games"].as_array_mut().unwrap().push(second);
        files::atomic_json(&manifest, &value).unwrap();
        let result = admit(temp.path(), &checkpoint, &manifest);
        if variant < 2 {
            assert!(
                result
                    .unwrap_err()
                    .to_string()
                    .contains("duplicate original source game")
            );
        } else {
            let receipt = result.unwrap();
            assert_eq!(receipt["completed_games"], 2);
            assert_eq!(receipt["learner_histories"], 2);
            assert_eq!(receipt["decisions"], 4);
        }
    }
}

mod mixture {
    use super::*;
    use crate::exploration::{
        CONTRACT, NetBehavior, RuleProposal, mixture_logprob, net_probability,
    };

    const EPSILON: f64 = 0.25;

    /// The learner (seat 0) explored: its first decision played the layer's
    /// answer (`rule:mass`), its second sampled what the layer answered.
    fn explore(rows: &mut [Value], meta: &mut Value) {
        meta["behavior_mixture"] = json!({"version":1,"contract":CONTRACT,
            "supervised_policy_weight":0.0,"proposers":["net","rules","rule:mass"]});
        for (at, row) in rows.iter_mut().enumerate() {
            row["loss_weight"] = json!(0.0);
            if row["seat"] == 0 {
                let played = at == 0;
                let rule = if played {
                    RuleProposal::Differs
                } else {
                    RuleProposal::Same
                };
                let mu = mixture_logprob(
                    net_probability(NetBehavior::Sampled(-0.7), played),
                    EPSILON,
                    rule,
                    played,
                );
                row["behavior_mixture"] = json!({"mixture_logprob":mu,"rule":rule,
                    "played":played,"proposer":if played {2} else {0}});
            }
        }
    }

    fn declare(manifest: &Path, epsilon: f64) {
        let mut value = files::read_json(manifest).unwrap();
        value["games"][0]["behavior_mixture"] = json!({"contract":CONTRACT,"epsilon":epsilon});
        files::atomic_json(manifest, &value).unwrap();
    }

    #[test]
    fn a_consistent_mixture_is_admitted_and_counted() {
        let (temp, checkpoint, manifest) = setup(|rows, meta| explore(rows, meta));
        declare(&manifest, EPSILON);
        let report = admit(temp.path(), &checkpoint, &manifest).unwrap();
        assert_eq!(report["decisions"], 2, "π is audited as before");
        assert_eq!(report["behavior_mixture"]["explored_decisions"], 2);
        assert_eq!(report["behavior_mixture"]["rule_answers_played"], 1);
        let receipt = temp.path().join("admission.json");
        files::atomic_json(&receipt, &report).unwrap();
        assert_eq!(verify(temp.path(), &checkpoint, &receipt).unwrap(), report);
        // Without exploration the receipt names none.
        let (plain, checkpoint, manifest) = setup(|_, _| {});
        let report = admit(plain.path(), &checkpoint, &manifest).unwrap();
        assert!(report.get("behavior_mixture").is_none());
    }

    #[test]
    fn a_tampered_mixture_is_refused() {
        type Edit = fn(&mut Vec<Value>, &mut Value);
        let variants: [(&str, Edit); 9] = [
            ("μ moved", |rows, _| {
                let mu = rows[0]["behavior_mixture"]["mixture_logprob"]
                    .as_f64()
                    .unwrap();
                rows[0]["behavior_mixture"]["mixture_logprob"] = json!(mu - 0.01);
            }),
            ("π moved under the same μ", |rows, _| {
                rows[0]["provenance"]["behavior_logprob"] = json!(-0.8);
            }),
            ("played what did not differ", |rows, _| {
                rows[0]["behavior_mixture"]["rule"] = json!("same");
            }),
            ("a played answer credited to the net", |rows, _| {
                rows[0]["behavior_mixture"]["proposer"] = json!(0);
            }),
            ("a proposer outside the table", |rows, _| {
                rows[0]["behavior_mixture"]["proposer"] = json!(7);
            }),
            ("an explored decision without μ", |rows, _| {
                rows[2].as_object_mut().unwrap().remove("behavior_mixture");
            }),
            ("μ on the opponent's frame", |rows, _| {
                rows[1]["behavior_mixture"] = rows[2]["behavior_mixture"].clone();
            }),
            ("a decision with a supervised weight", |rows, _| {
                rows[1]["loss_weight"] = json!(1.0);
            }),
            ("a dataset that does not declare its mixture", |_, meta| {
                meta.as_object_mut().unwrap().remove("behavior_mixture");
            }),
        ];
        for (why, edit) in variants {
            let (temp, checkpoint, manifest) = setup(|rows, meta| {
                explore(rows, meta);
                edit(rows, meta);
            });
            declare(&manifest, EPSILON);
            assert!(admit(temp.path(), &checkpoint, &manifest).is_err(), "{why}");
        }
        // The manifest's ε is part of the check, and so is its declaration.
        let (temp, checkpoint, manifest) = setup(|rows, meta| explore(rows, meta));
        declare(&manifest, 0.3);
        assert!(
            admit(temp.path(), &checkpoint, &manifest).is_err(),
            "another ε"
        );
        let (temp, checkpoint, manifest) = setup(|rows, meta| explore(rows, meta));
        assert!(
            admit(temp.path(), &checkpoint, &manifest).is_err(),
            "frames with μ in a game that declares none"
        );
    }

    /// The learner's first decision is a blocker answer the attackers' counts
    /// moved, the net's own, with the layer answering otherwise: no π, so
    /// its mixture carries no μ (`null`, `frame::NO_PROBABILITY`). It is
    /// admitted and explored, but no actor decision.
    fn undrawn(rows: &mut [Value], meta: &mut Value) {
        explore(rows, meta);
        rows[0]["head"] = json!(2);
        rows[0]["cand_feat"] = json!([[], []]);
        rows[0]["pairs"] = json!([[], []]);
        rows[0]["target"] = json!({"multi_mask":[1,0],"free_mask":[1,0]});
        rows[0]["provenance"]["has_logprob"] = json!(false);
        rows[0]["provenance"]["behavior_logprob"] = json!(0.0);
        rows[0]["behavior_mixture"] = json!({"mixture_logprob":null,"rule":"differs",
            "played":false,"proposer":0});
    }

    #[test]
    fn a_blocker_answer_without_probability_carries_no_mixture() {
        type Edit = fn(&mut Vec<Value>, &mut Value);
        let (temp, checkpoint, manifest) = setup(|rows, meta| undrawn(rows, meta));
        declare(&manifest, EPSILON);
        let report = admit(temp.path(), &checkpoint, &manifest).unwrap();
        assert_eq!(report["decisions"], 1, "no actor decision without π");
        assert_eq!(report["behavior_mixture"]["explored_decisions"], 2);
        assert_eq!(report["behavior_mixture"]["rule_answers_played"], 0);
        let variants: [(&str, Edit); 4] = [
            ("μ made up as zero", |rows, _| {
                rows[0]["behavior_mixture"]["mixture_logprob"] = json!(0.0);
            }),
            ("μ made up as a number's point mass", |rows, _| {
                rows[0]["behavior_mixture"]["mixture_logprob"] = json!((1.0 - EPSILON).ln());
            }),
            ("no μ beside a sampled π", |rows, _| {
                rows[2]["behavior_mixture"]["mixture_logprob"] = Value::Null;
            }),
            ("no μ on a number", |rows, _| {
                rows[0]["head"] = json!(3);
            }),
        ];
        for (why, edit) in variants {
            let (temp, checkpoint, manifest) = setup(|rows, meta| {
                undrawn(rows, meta);
                edit(rows, meta);
            });
            declare(&manifest, EPSILON);
            assert!(admit(temp.path(), &checkpoint, &manifest).is_err(), "{why}");
        }
    }
}
