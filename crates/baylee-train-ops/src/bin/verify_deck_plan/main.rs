//! Read back one offline `deck_lab` trace. This checks file and report integrity.
//! Independent replay is still needed to verify the policy inputs themselves.
use anyhow::{Context, Result, ensure};
use baylee_train_ops::files::{hex, read_json};
use clap::Parser;
use serde::Deserialize;
use serde_json::{Value, json};
use sha2::{Digest, Sha256};
use std::fs::File;
use std::io::{BufRead, BufReader};
use std::path::{Path, PathBuf};

mod by_table;
mod casts;
mod catalog;
mod frames;
#[cfg(test)]
mod tests;

#[derive(Parser)]
struct Args {
    /// Completed --plan-probe=trace or --plan-probe=replay trial directory.
    trial: PathBuf,
    /// Same trial with --plan-probe, before enabling full trace output.
    #[arg(long)]
    baseline: Option<PathBuf>,
    /// Require exact engine and E11 input replay receipts for every game.
    #[arg(long)]
    require_replay: bool,
    /// Require replay and a binding for each accepted neural input in every game.
    #[arg(long)]
    require_frames: bool,
    /// Additionally check hand-cast and partner counts for all E11 games.
    #[arg(long)]
    require_casts: bool,
    #[command(flatten)]
    casts: CastRequirements,
    /// Additionally match all frame receipts to a frozen net.pt and graphs/ directory.
    #[arg(long, requires = "current_catalog")]
    frozen_root: Option<PathBuf>,
    /// Independently generated `card_structure4 --out` file for the current build.
    #[arg(long, requires = "frozen_root")]
    current_catalog: Option<PathBuf>,
}

#[derive(clap::Args)]
struct CastRequirements {
    /// Require cast coverage including mana-value triggers in every game.
    #[arg(long)]
    require_mana_casts: bool,
    /// Require counts for mana-value matches and known alternatives in the same menu.
    #[arg(long)]
    require_mana_menus: bool,
    /// Require subtype and mana-value menu counts. Optionally report each list and table.
    #[arg(long="require-subtype-menus", value_enum, num_args=0..=1, require_equals=true, default_missing_value="summary")]
    subtype_report: Option<SubtypeReport>,
    #[command(flatten)]
    sources: SourceRequirements,
}

#[derive(clap::Args)]
struct SourceRequirements {
    /// Require subtype menu counts and source coverage, including menus without a cast.
    #[arg(long)]
    require_subtype_sources: bool,
    /// Also require hand, legal and aligned candidate counts for subtype sources.
    #[arg(long)]
    require_subtype_hand: bool,
}

#[derive(Clone, Copy, clap::ValueEnum)]
enum SubtypeReport {
    Summary,
    ByTable,
}

impl Args {
    fn requires_subtype_sources(&self) -> bool {
        self.casts.sources.require_subtype_sources || self.casts.sources.require_subtype_hand
    }

    fn requires_subtype_menus(&self) -> bool {
        self.requires_subtype_sources() || self.casts.subtype_report.is_some()
    }

    fn requires_casts(&self) -> bool {
        self.require_casts
            || self.casts.require_mana_casts
            || self.casts.require_mana_menus
            || self.requires_subtype_menus()
    }
}

fn fingerprint(value: &Value) -> Result<String> {
    Ok(hex(&Sha256::digest(serde_json::to_vec(value)?)))
}

fn is_digest(s: &str) -> bool {
    s.len() == 64
        && s.bytes()
            .all(|c| c.is_ascii_digit() || matches!(c, b'a'..=b'f'))
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct TraceRow {
    ordinal: u32,
    decision_seq: u64,
    pending_sha256: String,
    encoded_state_sha256: String,
    candidates_sha256: String,
    frame: Frame,
}

#[derive(Deserialize, serde::Serialize)]
#[serde(deny_unknown_fields)]
struct Frame {
    turn: u32,
    entities: Vec<Option<[f64; 4]>>,
}

fn check_file(
    mut reader: impl BufRead,
    header: &Value,
    game: &Value,
    registered: &[[f64; 4]],
) -> Result<u32> {
    let probe = &game["plan_probe"];
    let receipt = &probe["trace"];
    let mut bindings = frames::Bindings::read(receipt, header)?;
    let decisions = game["decisions"].as_u64().context("missing game length")?;
    let last_turn = game["turn"].as_u64().context("missing turn count")?;
    let mut digest = Sha256::new();
    let mut line = Vec::new();
    reader.read_until(b'\n', &mut line)?;
    ensure!(
        line.ends_with(b"\n") && serde_json::from_slice::<Value>(&line)? == *header,
        "wrong game header"
    );
    digest.update(&line);
    let mut rows = 0u32;
    let mut matched = 0u32;
    let mut last_seq = None;
    loop {
        line.clear();
        if reader.read_until(b'\n', &mut line)? == 0 {
            break;
        }
        ensure!(line.ends_with(b"\n"), "torn trace row");
        digest.update(&line);
        let row: TraceRow = serde_json::from_slice(&line)?;
        if let Some(bindings) = &mut bindings {
            bindings.check(&row, &line[..line.len() - 1])?;
        }
        ensure!(
            row.ordinal == rows
                && last_seq.is_none_or(|n| n < row.decision_seq)
                && row.decision_seq < decisions,
            "invalid decision order at row {rows}"
        );
        ensure!(
            [
                &row.pending_sha256,
                &row.encoded_state_sha256,
                &row.candidates_sha256
            ]
            .iter()
            .all(|s| is_digest(s)),
            "invalid policy digest"
        );
        ensure!(
            u64::from(row.frame.turn) <= last_turn && !row.frame.entities.is_empty(),
            "invalid entity frame"
        );
        let mut known = false;
        for vector in row.frame.entities.iter().flatten() {
            ensure!(
                registered.contains(vector),
                "signal outside registered plan"
            );
            known = true;
        }
        if known {
            if matched == 0 {
                ensure!(
                    probe["first_entity_match"] == serde_json::to_value(&row.frame)?,
                    "first eligible frame differs"
                );
            }
            matched += 1;
        }
        last_seq = Some(row.decision_seq);
        rows = rows.checked_add(1).context("too many rows")?;
    }
    ensure!(
        receipt["rows"] == rows
            && probe["neural_decisions"] == rows
            && probe["with_entity_input"] == matched
            && probe["first_entity_match"].is_null() == (matched == 0),
        "coverage differs"
    );
    ensure!(
        receipt["sha256"] == hex(&digest.finalize()),
        "trace SHA-256 differs"
    );
    if let Some(bindings) = bindings {
        bindings.finish(rows)?;
    }
    Ok(rows)
}

#[derive(Default, Deserialize, PartialEq, Eq)]
#[serde(deny_unknown_fields)]
struct Counts {
    converted: u64,
    trigger_orders: u64,
    single_groups: u64,
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Mode {
    Trace,
    Exact,
    Replay,
    Frames,
}

#[derive(Default)]
struct Evidence {
    mode: Option<Mode>,
    totals: Counts,
    casts: Option<casts::Totals>,
    spread: casts::Spread,
    subtype_spread: casts::Spread,
    pairs: Vec<Value>,
}

impl Evidence {
    fn check_casts(&self, args: &Args) -> Result<()> {
        ensure!(
            !args.requires_casts() || self.casts.is_some(),
            "missing E11 cast coverage"
        );
        ensure!(
            !args.casts.require_mana_casts
                || self
                    .casts
                    .as_ref()
                    .is_some_and(casts::Totals::has_mana_cast),
            "missing E11 mana-cast coverage"
        );
        ensure!(
            !(args.casts.require_mana_menus || args.requires_subtype_menus())
                || self.casts.as_ref().is_some_and(casts::Totals::has_menus),
            "missing E11 mana-cast menu coverage"
        );
        ensure!(
            !args.requires_subtype_menus()
                || self
                    .casts
                    .as_ref()
                    .is_some_and(casts::Totals::has_subtype_menus),
            "missing E11 subtype bonus menu coverage"
        );
        ensure!(
            !args.requires_subtype_sources()
                || self
                    .casts
                    .as_ref()
                    .is_some_and(casts::Totals::has_subtype_sources),
            "missing E11 subtype source coverage"
        );
        ensure!(
            !args.casts.sources.require_subtype_hand
                || self
                    .casts
                    .as_ref()
                    .is_some_and(casts::Totals::has_subtype_hand),
            "missing E11 subtype hand coverage"
        );
        Ok(())
    }

    fn add(
        &mut self,
        receipt: &Value,
        rows: u32,
        encoder: &Value,
        require: bool,
    ) -> Result<(Option<casts::ManaCast>, Option<casts::SubtypeBonus>)> {
        let mut game = (None, None);
        let exact = receipt.get("exact_record_sha256");
        let replay = receipt.get("replayed_e11_rows");
        let bound = receipt.get("e11_bindings").is_some();
        let mode = match (exact.is_some(), replay.is_some(), bound) {
            (false, false, false) => Mode::Trace,
            (true, false, false) => Mode::Exact,
            (true, true, false) => Mode::Replay,
            (true, true, true) => Mode::Frames,
            _ => anyhow::bail!("incomplete replay evidence"),
        };
        ensure!(self.mode.is_none_or(|m| m == mode), "mixed replay evidence");
        let coverage = receipt.get("e11_cast_coverage");
        ensure!(
            self.mode.is_none() || self.casts.is_some() == coverage.is_some(),
            "mixed cast coverage"
        );
        ensure!(
            coverage.is_none() || mode == Mode::Frames,
            "cast coverage requires frames"
        );
        ensure!(!require || replay.is_some(), "missing E11 replay receipt");
        if let Some(hash) = exact {
            ensure!(
                hash.as_str().is_some_and(is_digest),
                "invalid engine record digest"
            );
        }
        if let Some(value) = replay {
            ensure!(*encoder == 11 && rows > 0, "invalid E11 replay context");
            let counts: Counts = serde_json::from_value(value.clone())?;
            let sum = counts
                .converted
                .checked_add(counts.trigger_orders)
                .and_then(|n| n.checked_add(counts.single_groups));
            ensure!(sum == Some(u64::from(rows)), "E11 replay count differs");
            if let Some(value) = coverage {
                if let Some(prior) = &self.casts {
                    ensure!(
                        prior.has_mana_cast() == value.get("mana_cast").is_some(),
                        "mixed mana-cast coverage"
                    );
                    ensure!(
                        prior.has_subtype_menus() == value.get("subtype_bonus").is_some(),
                        "mixed subtype bonus coverage"
                    );
                }
                game = self
                    .casts
                    .get_or_insert_with(Default::default)
                    .add(value, rows)?;
            }
            self.totals.converted += counts.converted;
            self.totals.trigger_orders += counts.trigger_orders;
            self.totals.single_groups += counts.single_groups;
        }
        self.mode = Some(mode);
        Ok(game)
    }
}

fn check_trial(trial: &Value) -> Result<()> {
    let plans = &trial["plan_probe"];
    let cmp = &trial["comparison"];
    ensure!(
        trial["schema"] == "deck_lab_v1"
            && plans["trace_requested"] == true
            && plans["affects_policy"] == false
            && trial.get("confirmation").is_none()
            && cmp["pilot"] == "strict_raw_k2"
            && cmp["unclean_games"] == 0,
        "expected clean neural diagnostic"
    );
    Ok(())
}

fn verify_rows(dir: &Path, trial: &Value, require: bool) -> Result<(usize, u64, Evidence)> {
    let plans = &trial["plan_probe"];
    let cmp = &trial["comparison"];
    let export = fingerprint(&json!([
        cmp["pilot"],
        cmp["model"]["identity"],
        cmp["model"]["catalog"]
    ]))?;
    let mut games = 0;
    let mut decisions = 0;
    let mut evidence = Evidence::default();
    let tables = cmp["tables"].as_array().context("missing tables")?;
    ensure!(!tables.is_empty(), "empty comparison");
    for (arm, list, deck) in [
        ("base", &trial["base"], &cmp["base_digest"]),
        ("challenger", &trial["proposal"], &cmp["challenger_digest"]),
        (
            "control",
            &trial["control"]["list"],
            &cmp["control"]["digest"],
        ),
    ] {
        let plan = &plans[arm];
        let pair_key = format!("{arm}_by_seat");
        if arm == "control" && plan.is_null() {
            ensure!(
                cmp.get("control").is_none()
                    && list.is_null()
                    && tables.iter().all(|t| t.get(&pair_key).is_none()),
                "unbound control"
            );
            continue;
        }
        ensure!(
            plan["schema"] == "own_deck_plan_v1"
                && plan["axes"]
                    == json!([
                        "mean_learned",
                        "mean_role",
                        "mean_mechanical",
                        "package_loss_one_copy"
                    ])
                && plan["deck_hash"].is_string()
                && plan["deck_hash"] == list["deck_hash"],
            "wrong registered deck"
        );
        let digest: [u8; 32] = serde_json::from_value(deck.clone())?;
        let plan_hash = fingerprint(plan)?;
        let registered = plan["spells"]
            .as_array()
            .context("missing spells")?
            .iter()
            .map(|s| serde_json::from_value(s["features"].clone()))
            .collect::<Result<Vec<[f64; 4]>, _>>()?;
        for (table, entry) in tables.iter().enumerate() {
            let pair = entry[&pair_key].as_array().context("missing seat pair")?;
            ensure!(pair.len() == 2, "incomplete seat pair");
            for (seat, game) in pair.iter().enumerate() {
                ensure!(
                    matches!(game["outcome"].as_str(), Some("win" | "loss" | "draw")),
                    "unclean game"
                );
                let file = format!("plan-{table}-{arm}-{seat}.jsonl");
                ensure!(
                    game["plan_probe"]["trace"]["file"] == file,
                    "wrong receipt path"
                );
                let header = json!({"schema":"deck_plan_trace_v1", "game":{
                    "arm":arm, "table":table, "seat":seat, "format":cmp["format"],
                    "rules_revision":cmp["rules_revision"], "deck_digest":digest,
                    "plan_sha256":plan_hash, "export_sha256":export,
                }});
                let input = BufReader::new(File::open(dir.join(&file))?);
                let count =
                    check_file(input, &header, game, &registered).with_context(|| file.clone())?;
                let (mana, subtype) = evidence
                    .add(
                        &game["plan_probe"]["trace"],
                        count,
                        &cmp["model"]["identity"]["encoder_version"],
                        require,
                    )
                    .with_context(|| file)?;
                if let Some(mana) = mana {
                    evidence.spread.note(table, mana);
                }
                if let Some(subtype) = subtype {
                    evidence.subtype_spread.note_subtype(table, subtype);
                }
                games += 1;
                decisions += u64::from(count);
            }
        }
    }
    ensure!(decisions > 0, "no neural decisions");
    Ok((games, decisions, evidence))
}

fn verify(args: &Args) -> Result<(usize, u64, Evidence)> {
    let mut trial = read_json(&args.trial.join("result.json"))?;
    check_trial(&trial)?;
    let require = args.require_replay
        || args.require_frames
        || args.requires_casts()
        || args.frozen_root.is_some();
    let (games, decisions, mut evidence) = verify_rows(&args.trial, &trial, require)?;
    evidence.check_casts(args)?;
    if args.require_frames || args.frozen_root.is_some() {
        ensure!(
            evidence.mode == Some(Mode::Frames),
            "missing E11 frame bindings"
        );
    }
    if let (Some(root), Some(current)) = (&args.frozen_root, &args.current_catalog) {
        catalog::check_files(&trial["comparison"]["model"], root, current)?;
    }
    // Baseline normalization removes traces. Hold the summaries back until
    // the whole comparison, including the optional baseline, has passed.
    if matches!(args.casts.subtype_report, Some(SubtypeReport::ByTable)) {
        evidence.pairs = by_table::summarize(&trial, games)?;
    }
    if let Some(path) = &args.baseline {
        check_baseline(&mut trial, path)?;
    }
    Ok((games, decisions, evidence))
}

fn check_baseline(trial: &mut Value, path: &Path) -> Result<()> {
    let mut original = read_json(&path.join("result.json"))?;
    ensure!(
        original["schema"] == "deck_lab_v1" && original["plan_probe"]["trace_requested"] != true,
        "expected a summary-only baseline"
    );
    normalize(trial)?;
    normalize(&mut original)?;
    ensure!(
        original["comparison"] == trial["comparison"]
            && original["plan_probe"] == trial["plan_probe"],
        "baseline differs"
    );
    Ok(())
}

// Exclude only the instrumentation, receipts and compiler build string.
fn normalize(trial: &mut Value) -> Result<()> {
    trial["plan_probe"]
        .as_object_mut()
        .context("missing plans")?
        .remove("trace_requested");
    let cmp = trial["comparison"]
        .as_object_mut()
        .context("missing comparison")?;
    cmp.remove("build");
    for table in cmp["tables"].as_array_mut().context("missing tables")? {
        for key in ["base_by_seat", "challenger_by_seat", "control_by_seat"] {
            if let Some(pair) = table.get_mut(key).and_then(Value::as_array_mut) {
                for game in pair {
                    game["plan_probe"]
                        .as_object_mut()
                        .context("missing probe")?
                        .remove("trace");
                }
            }
        }
    }
    Ok(())
}

fn main() -> Result<()> {
    let args = Args::parse();
    let (games, decisions, evidence) = verify(&args)?;
    let bound = evidence.mode == Some(Mode::Frames);
    println!("Verified {games} games and {decisions} neural decision rows.");
    if matches!(evidence.mode, Some(Mode::Replay | Mode::Frames)) {
        let counts = evidence.totals;
        println!(
            "Replay receipts report {} converted frames, {} trigger orders and {} single groups.",
            counts.converted, counts.trigger_orders, counts.single_groups
        );
    }
    if bound {
        println!("Verified the trace and record bindings for all {decisions} rows.");
    }
    if let Some(casts) = evidence.casts {
        println!(
            "Reported E11 cast opportunities {}",
            serde_json::to_string(&casts)?
        );
        if casts.has_mana_cast() {
            evidence.spread.report(&casts);
        }
        if casts.has_subtype_menus() {
            evidence.subtype_spread.report_subtype();
            for pair in evidence.pairs {
                println!("Subtype pair {pair}");
            }
        }
    }
    if args.frozen_root.is_some() {
        println!("Verified the frozen checkpoint, FP32 K2 export and exact catalog.");
    }
    Ok(())
}
