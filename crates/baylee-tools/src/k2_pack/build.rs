//! Records to packs: one `convert4`, two `train_critic5 --plan-out` (the folds
//! A and B), one `trajectory_cache4 pack-run` per pack.

use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::io::Write as _;
use std::os::unix::fs::FileExt as _;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::time::Instant;

use anyhow::{Context as _, Result, bail, ensure};
use serde_json::{Value, json};
use sha2::{Digest as _, Sha256};

use super::Options;
use super::split::{Rule, Split, deal_key, fold_of, split_of};
use super::units::{
    Block, Unit, blocked, blocks, gate_ranges, next_end, partition, read_ratios,
    shuffled, sizes, stratum, units,
};

/// The seed of the plan runs (`a100e` used 31431 and 31432); the plan covers
/// whole epochs, so the seed only names the order inside them.
const PLAN_SEED: u64 = 31_431;
/// Steps a plan covers: far more than a pack's histories need.
const PLAN_STEPS: &str = "100000";
/// The house levels the condition table knows (`critic5/condition.py`).
const HOUSE_LEVELS: [&str; 6] = ["expert", "steady", "sharp", "novice", "casual", "seher"];

pub fn run(o: &Options) -> Result<()> {
    ensure!(
        o.records.is_dir() && !o.out.as_os_str().is_empty(),
        "--records and --out"
    );
    let rule = Rule {
        hold: o.hold,
        calibration_share: o.calibration_share,
    };
    let blocks = blocks(&o.records, &o.only_blocks)?;
    ensure!(
        !blocks.is_empty(),
        "no block with records in {}",
        o.records.display()
    );
    let (all, skipped) = units(&blocks)?;
    let ranges = gate_ranges(&o.gate_seeds)?;
    if let Some(unit) = all.iter().find(|u| blocked(u.seed, &ranges).is_some()) {
        bail!(
            "deal seed {} of {} is a gate seed: not packed",
            unit.seed,
            blocks[unit.block].id
        );
    }
    eprintln!(
        "k2-pack: {} blocks, {} deals, {} games; left out before conversion: {:?}",
        blocks.len(),
        all.len(),
        all.iter().map(|u| u.lines.len()).sum::<usize>(),
        skipped.0
    );
    let ctx = Context { o, blocks, ranges };
    if o.calibrate {
        return calibrate(&ctx, &all);
    }
    let ratios = read_ratios(
        o.ratios
            .as_deref()
            .context("--ratios (build --calibrate writes them)")?,
    )?;
    let ordered = shuffled(all, &ctx.blocks, o.order_seed);
    let sizes = sizes(&ordered, &ctx.blocks, &ratios)?;
    let static_packs = partition(&sizes, o.target_bytes)?;
    let estimates: Vec<u64> = static_packs
        .iter()
        .map(|r| sizes[r.clone()].iter().sum())
        .collect();
    eprintln!(
        "k2-pack: about {} packs of {} MB (estimated {} .. {} MB, {} GB in all; a pack with a thin hold-out takes more deals)",
        static_packs.len(),
        o.target_bytes >> 20,
        estimates.iter().min().copied().unwrap_or(0) >> 20,
        estimates.iter().max().copied().unwrap_or(0) >> 20,
        estimates.iter().sum::<u64>() >> 30
    );
    if o.dry_run {
        return Ok(());
    }
    fs::create_dir_all(o.out.join("entries"))?;
    fs::write(
        o.out.join("left-out.json"),
        serde_json::to_string_pretty(
            &json!({"games_left_out_before_conversion": skipped.0, "why": "answer_cap and unfinished games carry no value target (B23b)"}),
        )?,
    )?;
    let (mut start, mut index) = (0, 0);
    while start < ordered.len() {
        index += 1;
        let name = format!("pack-{index:04}");
        let entry_path = o.out.join("entries").join(format!("{name}.json"));
        let mut end = next_end(&sizes, start, o.target_bytes);
        if entry_path.is_file() {
            // A pack built before entries said how many deals it took took the plain cut.
            let entry: Value = serde_json::from_slice(&fs::read(&entry_path)?)?;
            end = entry["units"].as_u64().map_or(end, |n| start + n as usize);
            eprintln!("k2-pack: {name} is done ({} deals)", end - start);
            start = end;
            continue;
        }
        if index < o.first || index > o.last {
            // Its size depends on what the earlier packs took: stop at the range's end.
            if index > o.last {
                break;
            }
            bail!(
                "{name} is below --first {} but not built: the packs before it must exist",
                o.first
            );
        }
        let started = Instant::now();
        let entry = loop {
            let members: Vec<&Unit> = ordered[start..end].iter().collect();
            match build_pack(&ctx, &name, index, &members, &o.out.join("packs"), rule) {
                Ok(entry) => break entry,
                Err(error)
                    if error.downcast_ref::<ThinHoldOut>().is_some() && end < ordered.len() =>
                {
                    // Take about a quarter of a pack more deals and build it again.
                    let more = next_end(&sizes, end, o.target_bytes / 4).max(end + 1);
                    eprintln!("k2-pack: {name}: {error}; {} more deals", more - end);
                    end = more;
                }
                Err(error) => return Err(error),
            }
        };
        eprintln!(
            "k2-pack: {name} done in {} s: {} deals, {} games, {} frames, {} MB",
            started.elapsed().as_secs(),
            end - start,
            entry["games"]["total"],
            entry["frames"]["total"],
            entry["bytes"]["pack_bin"].as_u64().unwrap_or(0) >> 20
        );
        start = end;
    }
    Ok(())
}

/// A pack whose games leave a cross-fit fold without one game of the gate:
/// the trainer cannot plan or measure it alone.
#[derive(Debug)]
struct ThinHoldOut(String);

impl std::fmt::Display for ThinHoldOut {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}", self.0)
    }
}

impl std::error::Error for ThinHoldOut {}

struct Context<'a> {
    o: &'a Options,
    blocks: Vec<Block>,
    ranges: Vec<(u64, u64)>,
}

/// Packs of the first deals of every stratum, to measure frame bytes per
/// record byte: `ratios.json` in `--out`.
fn calibrate(ctx: &Context, all: &[Unit]) -> Result<()> {
    const DEALS: usize = 100;
    let ordered = shuffled(all.to_vec(), &ctx.blocks, ctx.o.order_seed);
    let mut by_stratum: BTreeMap<String, Vec<&Unit>> = BTreeMap::new();
    for unit in &ordered {
        let list = by_stratum
            .entry(stratum(&ctx.blocks[unit.block]))
            .or_default();
        if list.len() < DEALS {
            list.push(unit);
        }
    }
    // A calibration pack holds few deals: hold one in two so each fold has a gate.
    let rule = Rule {
        hold: 2,
        calibration_share: 0,
    };
    let mut ratios = serde_json::Map::new();
    let mut detail = serde_json::Map::new();
    for (key, members) in &by_stratum {
        let name = format!("cal-{}", key.replace('/', "-"));
        let target = ctx.o.out.join("calibration");
        let entry = build_pack(ctx, &name, 0, members, &target, rule)?;
        let records: u64 = members.iter().map(|u| u.record_bytes).sum();
        let bytes = entry["bytes"]["pack_bin"].as_u64().context("pack_bin")?;
        #[allow(clippy::cast_precision_loss)]
        let ratio = bytes as f64 / records as f64;
        eprintln!(
            "k2-pack: {key}: {} games, {records} record bytes -> {bytes} pack bytes = {ratio:.4}",
            entry["games"]["total"]
        );
        ratios.insert(key.clone(), json!(ratio));
        detail.insert(
            key.clone(),
            json!({"deals": members.len(), "games": entry["games"]["total"],
            "record_bytes": records, "pack_bytes": bytes, "frames": entry["frames"]["total"]}),
        );
    }
    let out = ctx.o.out.join("ratios.json");
    fs::write(
        &out,
        serde_json::to_string_pretty(
            &json!({"ratios": ratios, "measured_on": detail, "unit": "pack.bin bytes per record byte"}),
        )?,
    )?;
    eprintln!("k2-pack: wrote {}", out.display());
    Ok(())
}

fn exec(ctx: &Context, label: &str, command: &mut Command, log: &Path) -> Result<()> {
    let out = fs::OpenOptions::new().create(true).append(true).open(log)?;
    let err = out.try_clone()?;
    let mut nice = Command::new("nice");
    nice.arg("-n")
        .arg(ctx.o.nice.to_string())
        .arg(command.get_program());
    nice.args(command.get_args());
    for (key, value) in command.get_envs() {
        if let Some(value) = value {
            nice.env(key, value);
        }
    }
    if let Some(dir) = command.get_current_dir() {
        nice.current_dir(dir);
    }
    let status = nice
        .stdin(Stdio::null())
        .stdout(Stdio::from(out))
        .stderr(Stdio::from(err))
        .status()
        .with_context(|| format!("starting {label}"))?;
    ensure!(
        status.success(),
        "{label} failed ({status}); see {}",
        log.display()
    );
    Ok(())
}

/// The run folders of one pack: per block a `games.jsonl` of the pack's
/// deals, the block's `run.json` and workers, and its shards by link.
fn subruns(ctx: &Context, members: &[&Unit], dir: &Path) -> Result<Vec<PathBuf>> {
    let mut per_block: BTreeMap<usize, Vec<(u64, u64)>> = BTreeMap::new();
    for unit in members {
        per_block
            .entry(unit.block)
            .or_default()
            .extend(unit.lines.iter().copied());
    }
    let mut runs = Vec::new();
    for (number, mut lines) in per_block {
        let block = &ctx.blocks[number];
        let run = dir.join(&block.id);
        fs::create_dir_all(&run)?;
        lines.sort_unstable();
        let source = fs::File::open(block.run.join("games.jsonl"))?;
        let mut games = std::io::BufWriter::new(fs::File::create(run.join("games.jsonl"))?);
        for (offset, len) in lines {
            let mut buffer = vec![0_u8; usize::try_from(len)?];
            source.read_exact_at(&mut buffer, offset)?;
            games.write_all(&buffer)?;
        }
        games.flush()?;
        for entry in fs::read_dir(&block.run)? {
            let path = entry?.path();
            let name = path
                .file_name()
                .and_then(|n| n.to_str())
                .unwrap_or_default()
                .to_owned();
            if name == "run.json" || (name.starts_with("worker-") && name.ends_with(".json")) {
                fs::copy(&path, run.join(&name))?;
            }
        }
        std::os::unix::fs::symlink(
            block.run.join("records").canonicalize()?,
            run.join("records"),
        )?;
        runs.push(run);
    }
    Ok(runs)
}

/// What the markers of a converted set say, after the condition fields went in.
struct Marked {
    /// Deal key to split.
    deals: BTreeMap<String, Split>,
    /// Games per `[format, split]`.
    formats: BTreeMap<String, BTreeMap<&'static str, u64>>,
    games: BTreeMap<&'static str, u64>,
    blocks: BTreeMap<String, u64>,
    opponents: BTreeMap<String, u64>,
    modes: BTreeMap<String, u64>,
    seats: BTreeMap<String, u64>,
    pilots: BTreeMap<String, u64>,
    seeds: BTreeSet<u64>,
}

/// Adds `pilot_levels` (the house level per seat) and `play_mode` to every
/// marker of `set`, which `convert4` does not write, and tells what the set holds.
fn mark(ctx: &Context, set: &Path, rule: Rule) -> Result<Marked> {
    let by_id: BTreeMap<&str, &Block> = ctx.blocks.iter().map(|b| (b.id.as_str(), b)).collect();
    let mut marked = Marked {
        deals: BTreeMap::new(),
        formats: BTreeMap::new(),
        games: BTreeMap::new(),
        blocks: BTreeMap::new(),
        opponents: BTreeMap::new(),
        modes: BTreeMap::new(),
        seats: BTreeMap::new(),
        pilots: BTreeMap::new(),
        seeds: BTreeSet::new(),
    };
    let mut files: Vec<PathBuf> = fs::read_dir(set.join("ready"))?
        .map(|e| e.map(|e| e.path()))
        .collect::<std::io::Result<_>>()?;
    files.sort();
    for path in files {
        let mut marker: Value = serde_json::from_slice(&fs::read(&path)?)?;
        let shard = marker["source_shard"]
            .as_str()
            .context("marker without source_shard")?
            .to_owned();
        let block = Path::new(&shard)
            .components()
            .filter_map(|c| c.as_os_str().to_str())
            .find_map(|c| by_id.get(c).copied())
            .with_context(|| format!("{}: no block in {shard}", path.display()))?;
        let seed = marker["deal"]["seed"]
            .as_u64()
            .context("marker without deal.seed")?;
        if let Some((lo, hi)) = blocked(seed, &ctx.ranges) {
            bail!(
                "{}: deal seed {seed} is in the gate range {lo}..{hi}",
                path.display()
            );
        }
        let decks: Vec<String> = marker["seated_decks"]
            .as_array()
            .context("marker without seated_decks")?
            .iter()
            .map(|d| d.as_str().map(str::to_owned).context("a deck key"))
            .collect::<Result<_>>()?;
        let pilots: Vec<String> = marker["seated_pilots"]
            .as_array()
            .context("marker without seated_pilots")?
            .iter()
            .map(|d| d.as_str().map(str::to_owned).context("a pilot"))
            .collect::<Result<_>>()?;
        // convert4 names the shape, not the format: a Highlander game reads "standard".
        // The learner's per-format cells read this field, so it gets the block's own.
        let written = marker["deal"]["format"].as_str().unwrap_or_default();
        ensure!(
            written == block.format || (block.format == "highlander" && written == "standard"),
            "{}: marker format {written:?} is not its block's {}",
            path.display(),
            block.format
        );
        marker["deal"]["format"] = json!(block.format);
        let level = HOUSE_LEVELS
            .contains(&block.opponent.as_str())
            .then_some(block.opponent.as_str());
        let levels: Vec<Value> = pilots
            .iter()
            .map(|p| {
                if p == "house" {
                    level.map_or(Value::Null, Value::from)
                } else {
                    Value::Null
                }
            })
            .collect();
        marker["pilot_levels"] = Value::Array(levels);
        marker["play_mode"] = json!(if block.mode == "argmax" {
            "argmax"
        } else {
            "sample"
        });
        fs::write(&path, serde_json::to_vec(&marker)?)?;

        let key = deal_key(seed, &decks);
        let split = split_of(&key, rule);
        if let Some(before) = marked.deals.insert(key.clone(), split) {
            ensure!(before == split, "deal {key} has two splits");
        }
        *marked.games.entry(split.name()).or_insert(0) += 1;
        *marked
            .formats
            .entry(block.format.clone())
            .or_default()
            .entry(split.name())
            .or_insert(0) += 1;
        *marked.blocks.entry(block.id.clone()).or_insert(0) += 1;
        *marked.opponents.entry(block.opponent.clone()).or_insert(0) += 1;
        *marked.modes.entry(block.mode.clone()).or_insert(0) += 1;
        *marked.seats.entry(block.seats.to_string()).or_insert(0) += 1;
        for pilot in &pilots {
            *marked.pilots.entry(pilot.clone()).or_insert(0) += 1;
        }
        marked.seeds.insert(seed);
    }
    Ok(marked)
}

fn read_rows(path: &Path) -> Result<Vec<u64>> {
    let bytes = fs::read(path).with_context(|| path.display().to_string())?;
    ensure!(bytes.len() % 8 == 0, "{}: not u64 rows", path.display());
    Ok(bytes
        .chunks_exact(8)
        .map(|c| u64::from_le_bytes(c.try_into().unwrap_or([0; 8])))
        .collect())
}

/// The plan of both folds as one: the union of their rows, so a run on either
/// fold finds its frames (a fold run reads half of them).
fn merge_plans(a: &Path, b: &Path, out: &Path) -> Result<Value> {
    let pa: Value = serde_json::from_slice(&fs::read(a)?)?;
    let pb: Value = serde_json::from_slice(&fs::read(b)?)?;
    let sets_a = pa["sets"].as_array().context("plan sets")?;
    let sets_b = pb["sets"].as_array().context("plan sets")?;
    ensure!(sets_a.len() == 1 && sets_b.len() == 1, "a pack is one set");
    let (sa, sb) = (&sets_a[0], &sets_b[0]);
    ensure!(
        sa["fingerprint"] == sb["fingerprint"] && sa["path"] == sb["path"],
        "the folds planned different sets"
    );
    let rows_of = |plan: &Path, set: &Value| {
        read_rows(&plan.with_file_name(set["rows"].as_str().unwrap_or_default()))
    };
    let mut rows = rows_of(a, sa)?;
    rows.extend(rows_of(b, sb)?);
    rows.sort_unstable();
    rows.dedup();
    let name = sa["name"].as_str().context("set name")?;
    let rows_name = format!("merged.{name}.rows");
    let mut bytes = Vec::with_capacity(rows.len() * 8);
    for row in &rows {
        bytes.extend_from_slice(&row.to_le_bytes());
    }
    fs::write(out.with_file_name(&rows_name), bytes)?;
    let mut set = sa.clone();
    set["rows"] = json!(rows_name);
    set["frames"] = json!(rows.len());
    set["bytes"] = json!(sa["bytes"].as_u64().unwrap_or(0) + sb["bytes"].as_u64().unwrap_or(0));
    let mut reads = serde_json::Map::new();
    for purpose in [
        "steps",
        "fit",
        "game_hold_out",
        "deck_hold_out",
        "calibration",
        "other_hold_outs",
        "lane_template",
    ] {
        let get =
            |plan: &Value, field: &str| plan["run"]["reads"][purpose][field].as_u64().unwrap_or(0);
        reads.insert(
            purpose.to_owned(),
            json!({"frames": get(&pa, "frames") + get(&pb, "frames"), "bytes": get(&pa, "bytes") + get(&pb, "bytes")}),
        );
    }
    set["reads"] = Value::Object(reads.clone());
    let mut cache = BTreeSet::new();
    for plan in [&pa, &pb] {
        for file in plan["cache"]
            .as_array()
            .into_iter()
            .flatten()
            .filter_map(Value::as_str)
        {
            if !file.contains("critic5-before") {
                cache.insert(file.to_owned());
            }
        }
    }
    let mut run = pa["run"].clone();
    run["fold"] = json!("A+B");
    run["reads"] = Value::Object(reads);
    run["frames"] = json!(rows.len());
    run["bytes"] = set["bytes"].clone();
    run["before_cache"] = Value::Null;
    run["before_cache_packed"] = json!(false);
    let merged = json!({"kind": pa["kind"], "sets": [set], "cache": cache, "run": run});
    fs::write(out, serde_json::to_string_pretty(&merged)?)?;
    Ok(merged)
}

fn sha256_file(path: &Path) -> Result<String> {
    use std::io::Read as _;
    let mut file = fs::File::open(path).with_context(|| path.display().to_string())?;
    let mut hasher = Sha256::new();
    let mut buffer = vec![0_u8; 1 << 20];
    loop {
        let n = file.read(&mut buffer)?;
        if n == 0 {
            break;
        }
        hasher.update(&buffer[..n]);
    }
    Ok(super::split::hex_of(&hasher.finalize()))
}

#[allow(clippy::too_many_lines, reason = "one linear pipeline")]
fn build_pack(
    ctx: &Context,
    name: &str,
    index: usize,
    members: &[&Unit],
    packs_dir: &Path,
    rule: Rule,
) -> Result<Value> {
    let o = ctx.o;
    let work = o.work.join(name);
    if work.exists() {
        fs::remove_dir_all(&work)?;
    }
    fs::create_dir_all(work.join("plans"))?;
    fs::create_dir_all(packs_dir)?;
    let log = work.join("log.txt");
    let runs = subruns(ctx, members, &work.join("runs"))?;
    let set = work.join(name);
    let mut convert = Command::new(&o.convert4);
    convert
        .arg("--runs")
        .arg(
            runs.iter()
                .map(|r| r.display().to_string())
                .collect::<Vec<_>>()
                .join(","),
        )
        .arg("--out")
        .arg(&set)
        .arg("--train-manifest")
        .arg(&o.train_manifest)
        .args([
            "--value-only",
            "--value-prefix-on-divergence",
            "--include-passive-obs",
        ])
        .args(["--encoder-version", "11", "--val-every", "0"])
        .args(["--threads", &o.threads.to_string()]);
    exec(ctx, "convert4", &mut convert, &log)?;
    let marked = mark(ctx, &set, rule)?;
    if rule.hold > 0 {
        // Each fold's histories must hold a gate game, or `--plan-out` of that fold refuses the pack.
        let mut gate = [0_u32; 2];
        for (key, split) in &marked.deals {
            if *split == Split::Gate {
                gate[usize::from(fold_of(key) == 'B')] += 1;
            }
        }
        if gate.contains(&0) {
            if !o.keep_work {
                fs::remove_dir_all(&work)?;
            }
            return Err(ThinHoldOut(format!(
                "{} deals, gate deals per fold {gate:?}",
                marked.deals.len()
            ))
            .into());
        }
    }

    let cache_dir = work.join("cache");
    let mut plans = Vec::new();
    for (fold, seed) in [("A", PLAN_SEED), ("B", PLAN_SEED + 1)] {
        let plan = work.join("plans").join(format!("{fold}.json"));
        let mut command = Command::new(&o.python);
        command
            .current_dir(&o.trainer)
            .env("BAYLEE_TRAIN_OPS", &o.train_ops)
            .env(
                "PATH",
                format!(
                    "{}:{}",
                    o.cache4.parent().unwrap_or(Path::new(".")).display(),
                    std::env::var("PATH").unwrap_or_default()
                ),
            )
            .args(["-u", "train_critic5.py", "--init"])
            .arg(&o.init)
            .arg("--data")
            .arg(format!("{}=1:{}:0:net", set.display(), rule.hold))
            .args([
                "--fold",
                fold,
                "--pilot-weight",
                "plan",
                "--deck-hold-out-every",
                "0",
                "--holdout-floor",
                "0",
            ])
            .args(["--calibration-share", &rule.calibration_share.to_string()])
            .args([
                "--epochs",
                "1",
                "--histories-per-step",
                "16",
                "--lanes",
                "8",
                "--unroll",
                "32",
            ])
            .args([
                "--seed",
                &seed.to_string(),
                "--max-steps",
                "0",
                "--plan-steps",
                PLAN_STEPS,
            ])
            .args(["--move-head", "off", "--condition", "on", "--device", "cpu"])
            .args(["--torch-threads", &o.torch_threads.to_string()])
            .arg("--before-cache")
            .arg(&cache_dir)
            .arg("--plan-out")
            .arg(&plan);
        exec(ctx, &format!("plan fold {fold}"), &mut command, &log)?;
        plans.push(plan);
    }
    let merged_path = work.join("plans").join("merged.json");
    let merged = merge_plans(&plans[0], &plans[1], &merged_path)?;

    let dest = packs_dir.join(name);
    if dest.exists() {
        fs::remove_dir_all(&dest)?;
    }
    exec(
        ctx,
        "pack-run",
        Command::new(&o.cache4)
            .arg("pack-run")
            .arg("--plan")
            .arg(&merged_path)
            .arg("--out")
            .arg(&dest),
        &log,
    )?;
    exec(
        ctx,
        "pack-verify",
        Command::new(&o.cache4)
            .arg("pack-verify")
            .arg("--dir")
            .arg(&dest),
        &log,
    )?;

    let manifest: Value = serde_json::from_slice(&fs::read(dest.join("pack.json"))?)?;
    let set_manifest = &manifest["sets"][0];
    let data = dest.join("sets").join(name);
    let (bin, idx, tar) = (
        data.join("pack.bin"),
        data.join("pack.idx"),
        dest.join("small.tar"),
    );
    let size = |p: &Path| -> Result<u64> { Ok(fs::metadata(p)?.len()) };
    let reads = &merged["run"]["reads"];
    let frames = |purposes: &[&str]| -> u64 {
        purposes
            .iter()
            .map(|p| reads[*p]["frames"].as_u64().unwrap_or(0))
            .sum()
    };
    let kept = set_manifest["kept"].as_u64().unwrap_or(0);
    let entry = json!({
        "name": name,
        "index": index,
        "set": name,
        "units": members.len(),
        "fingerprint": set_manifest["fingerprint"],
        "split": {"by": "deal", "hold": rule.hold, "gate_share": 1.0 / rule.hold as f64,
                  "calibration_share": rule.calibration_share, "folds": "A+B", "seats": "net",
                  "learner": format!("--calibration-share {} (the pack's plan fixes HOLD {})", rule.calibration_share, rule.hold)},
        "frames": {
            "total": kept,
            "train": frames(&["steps", "fit"]),
            "calibration": frames(&["calibration"]),
            "gate": frames(&["game_hold_out", "deck_hold_out"]),
            "other": frames(&["other_hold_outs", "lane_template"]),
            "records_in_set": set_manifest["records"],
        },
        "games": {
            "total": marked.games.values().sum::<u64>(),
            "train": marked.games.get("train").copied().unwrap_or(0),
            "calibration": marked.games.get("calibration").copied().unwrap_or(0),
            "gate": marked.games.get("gate").copied().unwrap_or(0),
        },
        "deals": marked.deals.len(),
        "formats": marked.formats,
        "blocks": marked.blocks,
        "opponents": marked.opponents,
        "modes": marked.modes,
        "seats": marked.seats,
        "pilots": marked.pilots,
        "seed_range": [marked.seeds.first(), marked.seeds.last()],
        "bytes": {"pack_bin": size(&bin)?, "pack_idx": size(&idx)?, "small_tar": size(&tar)?},
        "sha256": {"pack_bin": sha256_file(&bin)?, "pack_idx": sha256_file(&idx)?, "small_tar": sha256_file(&tar)?},
        "files": [format!("{name}/small.tar"), format!("{name}/sets/{name}/pack.bin"), format!("{name}/sets/{name}/pack.idx")],
    });
    // Only what a remote store keeps of a pack stays: small.tar holds the rest.
    for item in fs::read_dir(&dest)? {
        let path = item?.path();
        if path
            .file_name()
            .is_some_and(|n| n != "small.tar" && n != "sets")
        {
            if path.is_dir() {
                fs::remove_dir_all(&path)?;
            } else {
                fs::remove_file(&path)?;
            }
        }
    }
    for item in fs::read_dir(&data)? {
        let path = item?.path();
        if path
            .file_name()
            .is_some_and(|n| n != "pack.bin" && n != "pack.idx")
        {
            if path.is_dir() {
                fs::remove_dir_all(&path)?;
            } else {
                fs::remove_file(&path)?;
            }
        }
    }
    if index > 0 {
        let entries = o.out.join("entries");
        let deals: BTreeMap<&String, &str> =
            marked.deals.iter().map(|(k, v)| (k, v.name())).collect();
        fs::write(
            entries.join(format!("{name}.deals.json")),
            serde_json::to_vec(&json!({"seeds": marked.seeds, "deals": deals}))?,
        )?;
        let partial = entries.join(format!("{name}.json.part"));
        fs::write(&partial, serde_json::to_string_pretty(&entry)?)?;
        fs::rename(&partial, entries.join(format!("{name}.json")))?;
    }
    if !o.keep_work {
        fs::remove_dir_all(&work)?;
    }
    Ok(entry)
}
