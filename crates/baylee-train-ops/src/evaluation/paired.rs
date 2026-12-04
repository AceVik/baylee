use super::games::game_rows;
use super::{case_key, flag, number, read_json, summarize};
use anyhow::{Context, Result, ensure};
use serde_json::{Value, json};
use sha2::{Digest, Sha256};
use std::{
    collections::{BTreeMap, BTreeSet},
    path::Path,
};

/// The switches of `eval4`: every `bool` of its `Args`
/// (`baylee-train/src/bin/eval4/options.rs`). A recorded command line reads
/// these as `true`; every other option is followed by its value.
pub(super) const EVAL4_SWITCHES: [&str; 34] = [
    "--legacy-v3",
    "--catalog-superset",
    "--catalog-drift",
    "--leave-out-identity",
    "--ablated-rule-table",
    "--tactics-shadow",
    "--one-deal-per-game",
    "--dev-free-temperature",
    "--menu-payable",
    "--grouped-decode",
    "--decision-trace",
    "--mirror-tactics",
    "--opponent-legacy-v3",
    "--numbers-only",
    "--raw-policy",
    "--strict-raw-policy",
    "--random-policy",
    "--held-out-cards",
    "--fair-scouting",
    "--seer-peeks",
    "--house-foresight",
    "--foresight-questions-all",
    "--no-baseline",
    "--house-as-seat",
    "--offline-deadline-seat",
    "--search-neural-opponent",
    "--search-combat-only",
    "--search-fair",
    "--search-until-game-over",
    "--search-payable-pair",
    "--search-macros",
    "--search-house-free",
    "--search-stall-guard",
    "--search-lockstep",
];

/// The options that only write files beside the evaluation: the records and
/// the decision trace in them. They change no outcome, so a traced run pairs
/// with an untraced one; the report names them.
const OUTCOME_NEUTRAL_OPTIONS: [&str; 2] = ["--decision-trace", "--record-out"];

/// A recorded eval4 command: where eval4 stands in it when a wrapper starts
/// it, and its options, a switch as `true`.
fn command_options(run: &Value) -> Result<(Option<usize>, BTreeMap<&str, Value>)> {
    let args = run["command"].as_array().context("missing command")?;
    // A supervised job may start eval4 through nice, taskset, env or a loader;
    // its options follow eval4 itself.
    let wrapped = args
        .iter()
        .position(|a| {
            a.as_str()
                .is_some_and(|s| Path::new(s).file_name().is_some_and(|f| f == "eval4"))
        })
        .filter(|&at| at > 0);
    let mut options = BTreeMap::new();
    let mut i = wrapped.map_or(1, |at| at + 1);
    while i < args.len() {
        let key = args[i].as_str().context("invalid command argument")?;
        i += 1;
        let v = if EVAL4_SWITCHES.contains(&key) {
            json!(true)
        } else {
            let v = args
                .get(i)
                .with_context(|| format!("missing command option value: {key}"))?
                .clone();
            i += 1;
            v
        };
        options.insert(key, v);
    }
    Ok((wrapped, options))
}

/// The outcome-neutral options a job's command recorded (`--decision-trace`,
/// `--record-out`): empty for a run that wrote neither.
///
/// # Errors
/// An unreadable job or command.
pub fn outcome_neutral_options(job: &Path) -> Result<Value> {
    let run = read_json(job)?;
    let (_, options) = command_options(&run)?;
    Ok(Value::Object(
        OUTCOME_NEUTRAL_OPTIONS
            .iter()
            .filter_map(|key| options.get(key).map(|v| ((*key).to_owned(), v.clone())))
            .collect(),
    ))
}

/// Bind a completed evaluation to its recorded executable and frozen inputs.
///
/// # Errors
/// Rejects incomplete jobs, missing provenance and mismatched model or paths.
pub fn read_verified(evaluation: &Path, job: &Path) -> Result<(Value, Value, String)> {
    let bytes = std::fs::read(evaluation)?;
    let value: Value = serde_json::from_slice(&bytes)?;
    let run = read_json(job)?;
    ensure!(
        run["status"] == "complete",
        "Only completed evaluation jobs can be compared"
    );
    let (wrapped, options) = command_options(&run)?;
    // A wrapped eval4's digest is that input's.
    let engine = match wrapped {
        Some(at) => run["inputs"][run["command"][at]
            .as_str()
            .context("invalid command argument")?]
        .clone(),
        None => run["executable_sha256"].clone(),
    };
    let out = options
        .get("--out")
        .and_then(Value::as_str)
        .context("missing --out")?;
    ensure!(
        Path::new(out).canonicalize()? == evaluation.canonicalize()?
            && options.get("--model") == value.get("model"),
        "Evaluation does not belong to the supplied job"
    );
    let manifest = value["decks_manifest"]
        .as_str()
        .filter(|s| !s.is_empty())
        .context("A frozen deck manifest is required for verified comparisons")?;
    ensure!(
        options.get("--decks-manifest").and_then(Value::as_str) == Some(manifest),
        "A frozen deck manifest is required for verified comparisons"
    );
    let integer = |key, default| -> Result<u64> {
        options.get(key).map_or(Ok(default), |v| {
            v.as_str()
                .context("invalid integer option")?
                .parse()
                .context("invalid integer option")
        })
    };
    ensure!(
        engine.is_string() && run["inputs"][manifest].is_string(),
        "missing frozen input digest"
    );
    // A fixed model opponent is part of the protocol: its frozen graph digest, where the job froze it.
    let opponent = value["opponent"]["model"]
        .as_str()
        .map_or(Value::Null, |m| {
            run["inputs"][format!("{m}/model.onnx.json")].clone()
        });
    let provenance = json!({"engine_sha256":engine,"deck_manifest_sha256":run["inputs"][manifest],
        "opponent_sha256":opponent,
        "max_decisions":integer("--max-decisions",5000)?,"fair_scouting":options.get("--fair-scouting").unwrap_or(&json!(true)),
        "holdout_tier":options.get("--holdout-tier").unwrap_or(&json!("")),"generated":integer("--generated",32)?});
    Ok((value, provenance, super::hex(&Sha256::digest(bytes))))
}

/// Compare every matched case, enforcing equal protocol and house baselines.
///
/// # Errors
/// Rejects incompatible protocols, incomplete cases and changed house outcomes.
pub fn compare(
    candidate: &Value,
    reference: &Value,
    cp: &Value,
    rp: &Value,
    resamples: usize,
    allow_thinking_difference: bool,
) -> Result<Value> {
    check_protocol(candidate, reference, cp, rp, allow_thinking_difference)?;
    let left = index(candidate)?;
    let right = index(reference)?;
    ensure!(
        left.keys().eq(right.keys()),
        "Comparisons require exactly the same deals; no silent intersection"
    );
    let mut counts = BTreeMap::from([
        ("better", 0usize),
        ("equal", 0),
        ("worse", 0),
        ("unresolved_cap", 0),
        ("both_lose", 0),
        ("both_win", 0),
    ]);
    if candidate["strict_raw_policy"] == true {
        counts.extend([
            ("strict_abort_candidate", 0),
            ("strict_abort_reference", 0),
            ("strict_abort_both", 0),
        ]);
    }
    let mut pairs = Vec::new();
    for (key, a) in &left {
        let b = &right[key];
        ensure!(
            a["base_utility"] == b["base_utility"] && a["base_capped"] == b["base_capped"],
            "Repeated house baseline differs on an identical deal"
        );
        // A strict raw seat that could not answer has no outcome: such a case is
        // counted on its own and leaves the outcome partition and the bootstrap.
        match (strict_abort(a)?, strict_abort(b)?) {
            (false, false) => {}
            (abort_a, abort_b) => {
                let side = match (abort_a, abort_b) {
                    (true, true) => "strict_abort_both",
                    (true, false) => "strict_abort_candidate",
                    _ => "strict_abort_reference",
                };
                *counts.entry(side).or_default() += 1;
                continue;
            }
        }
        let mut pair = a.clone();
        pair["base_utility"] = b["net_utility"].clone();
        pair["base_capped"] = b["net_capped"].clone();
        pairs.push(pair);
        if flag(a, "net_capped")? || flag(b, "net_capped")? {
            *counts.entry("unresolved_cap").or_default() += 1;
            continue;
        }
        let x = number(a, "net_utility")?;
        let y = number(b, "net_utility")?;
        *counts
            .entry(if x > y {
                "better"
            } else if x < y {
                "worse"
            } else {
                "equal"
            })
            .or_default() += 1;
        *counts.entry("both_lose").or_default() += usize::from(x == 0.0 && y == 0.0);
        // Utilities 0 and 1 are exact outcome labels, not approximate estimates.
        *counts.entry("both_win").or_default() +=
            usize::from(x.to_bits() == 1f64.to_bits() && y.to_bits() == 1f64.to_bits());
    }
    report(
        candidate,
        reference,
        cp,
        resamples,
        allow_thinking_difference,
        &counts,
        &pairs,
    )
}

fn check_protocol(
    candidate: &Value,
    reference: &Value,
    cp: &Value,
    rp: &Value,
    allow_thinking_difference: bool,
) -> Result<()> {
    ensure!(
        [
            "engine_sha256",
            "deck_manifest_sha256",
            "max_decisions",
            "fair_scouting",
            "holdout_tier",
            "generated"
        ]
        .iter()
        .all(|k| cp.get(k).is_some())
            && cp == rp,
        "Engine, deck content and evaluation limits must match"
    );
    for key in [
        "against",
        "baseline",
        "seats",
        "shape",
        "teams",
        "deck_split",
        "held_out_cards",
        "first_seed",
        "deal_offset",
        "deals",
        "policy_seed",
        "temperature",
        "thinking_steps",
        "policy_mode",
        "policy_contract",
    ] {
        if key == "thinking_steps" && allow_thinking_difference {
            ensure!(
                candidate.get(key).is_some() && reference.get(key).is_some(),
                "Evaluation protocol is missing: {key}"
            );
            continue;
        }
        if ["policy_mode", "policy_contract"].contains(&key)
            && candidate.get(key).is_none()
            && reference.get(key).is_none()
        {
            continue;
        }
        ensure!(
            candidate.get(key).is_some()
                && reference.get(key).is_some()
                && candidate[key] == reference[key],
            "Evaluation protocol differs or is missing: {key}"
        );
    }
    ensure!(
        candidate.get("strict_raw_policy") == reference.get("strict_raw_policy")
            && candidate.get("precision") == reference.get("precision"),
        "Evaluation protocol differs: strict raw policy or precision"
    );
    if candidate["strict_raw_policy"] == true {
        // A strict raw seat plays without house duplicates. Its audit is the
        // fixed opponent: the same frozen model on both sides of every deal.
        ensure!(
            candidate["opponent"] == reference["opponent"]
                && cp["opponent_sha256"].is_string()
                && cp["opponent_sha256"] == rp["opponent_sha256"],
            "Strict raw comparisons need the same frozen opponent model"
        );
    } else {
        ensure!(
            candidate["no_baseline"] != true && reference["no_baseline"] != true,
            "House duplicates are required to audit matching outcomes"
        );
    }
    Ok(())
}

/// Whether a strict raw game stopped without an outcome; any other missing
/// outcome stays an error.
fn strict_abort(game: &Value) -> Result<bool> {
    if !game["net_utility"].is_null() {
        return Ok(false);
    }
    ensure!(
        game.get("strict_abort")
            .is_some_and(|abort| !abort.is_null()),
        "missing numeric net_utility"
    );
    Ok(true)
}

/// The exact two-sided sign test over the deals that came out differently,
/// in log space so thousands of deals stay finite.
#[allow(clippy::cast_precision_loss)]
pub(super) fn sign_test(better: usize, worse: usize) -> Value {
    let n = better + worse;
    if n == 0 {
        return json!({"discordant":0,"better":better,"worse":worse,"two_sided_p":1.0});
    }
    let tail = better.min(worse);
    let mut log_term = -(n as f64) * std::f64::consts::LN_2;
    let mut mass = 0.0;
    for k in 0..=tail {
        mass += log_term.exp();
        log_term += ((n - k) as f64).ln() - ((k + 1) as f64).ln();
    }
    json!({"discordant":n,"better":better,"worse":worse,"better_share":better as f64 / n as f64,
        "two_sided_p":(2.0 * mass).min(1.0)})
}

fn report(
    candidate: &Value,
    reference: &Value,
    cp: &Value,
    resamples: usize,
    allow_thinking_difference: bool,
    counts: &BTreeMap<&str, usize>,
    pairs: &[Value],
) -> Result<Value> {
    let select = |v: &Value, keys: &[&str], nulls: bool| -> Value {
        Value::Object(
            keys.iter()
                .filter_map(|k| {
                    v.get(k)
                        .cloned()
                        .or_else(|| nulls.then_some(Value::Null))
                        .map(|x| (String::from(*k), x))
                })
                .collect(),
        )
    };
    Ok(
        json!({"candidate":candidate["model"],"reference":reference["model"],
        "thinking_steps":{"candidate":candidate["thinking_steps"],"reference":reference["thinking_steps"]},
        "different_thinking_budgets_allowed":allow_thinking_difference,
        "policy_execution":{"candidate":select(candidate,&["policy_mode","policy_contract","model_identity","search","catalog"],false),"reference":select(reference,&["policy_mode","policy_contract","model_identity","search","catalog"],false)},
        "provenance":cp,"outcomes":counts,"sign_test":sign_test(counts["better"],counts["worse"]),
        "execution_quality":{"candidate":select(candidate,&["model_family","house_fallbacks","fallback_rate","refused","stalls","net_answer_caps"],true),"reference":select(reference,&["model_family","house_fallbacks","fallback_rate","refused","stalls","net_answer_caps"],true)},
        "paired_uncertainty":summarize(&json!({"deal_details":pairs}),resamples)?,
        "scope":"Same start/decks/focal seat/opponents/engine; policy substitution against fixed opponents, not direct head-to-head",
        "luck":"Keep every deal. Both losing does not prove unavoidability; later draws may diverge after different actions.",
        "outcome_counts":"better/equal/worse/unresolved_cap partition all cases; both_lose and both_win are subsets of equal.",
        "strict_aborts":(candidate["strict_raw_policy"] == true).then_some("A strict raw game without an outcome is counted under strict_abort_* beside the partition, and leaves the bootstrap and the sign test."),
        "selection":"No automatic promotion; repeated selection on this suite needs an untouched final seed/deck holdout."}),
    )
}
/// A game: table, seed, decks and the key `games::game_rows` gives it.
type CaseKey = (u64, u64, Vec<String>, String);
/// An evaluation's games, every declared deal present: a case is a game, the
/// rows of one team game made one, never a row.
fn index(value: &Value) -> Result<BTreeMap<CaseKey, Value>> {
    let rows = value["deal_details"]
        .as_array()
        .context("missing deal_details")?;
    let mut seen = BTreeSet::new();
    for row in rows {
        ensure!(
            seen.insert(case_key(row, true)?),
            "Duplicate table/seed/decks/focal-seat case"
        );
    }
    ensure!(
        Some(rows.len() as u64) == value["deals"].as_u64(),
        "Evaluation is missing declared deals"
    );
    let mut result = BTreeMap::new();
    for game in game_rows(value)? {
        let (table, seed, decks, _) = case_key(&game, false)?;
        let name = game["game"]
            .as_str()
            .context("a game without its key")?
            .to_owned();
        ensure!(
            result.insert((table, seed, decks, name), game).is_none(),
            "Duplicate table/seed/decks/side game"
        );
    }
    Ok(result)
}
