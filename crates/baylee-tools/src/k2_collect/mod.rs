//! `cargo tools k2-collect`: the collection control of Kritiker 2 (package W2).
//!
//! Plays a block plan (`plan.rs`) as one `eval4` invocation per block with the
//! records kept, counts each block (`count.rs`), and files it on Drive as
//! `REMOTE/ROUND/records/BLOCK/` (`drive.rs`). Decks come from a pool that
//! leaves out every test, val and gate deck and everything near them
//! (`pool.rs`); the seeds of the play gates are blocked.
//!
//! ```text
//! cargo tools k2-collect --dry-run                        # round 0: plan, pools, blocklist checks
//! cargo tools k2-collect --dry-run --check-remote         # and which blocks are already on Drive
//! cargo tools k2-collect --out work --eval4 pgo/eval4 --net refs/terra11-main
//! cargo tools k2-collect --smoke 8 --remote none ...      # 8 games per format, kept on this machine
//! ```
//!
//! A block is done when its manifest and the files it lists are on the remote;
//! a rerun skips done blocks, uploads blocks that were played but not filed,
//! and replays a block whose eval4 run was cut (eval4 cannot resume inside a
//! block, so the block's own folder is cleared first). `--remote none` stages
//! only: a block is then done when it is played and counted.

// Reads decks by card name, so this program holds the pool (`baylee-cards-pool`).
use baylee_cards_pool as _;

mod count;
mod drive;
mod plan;
mod pool;
mod report;

use std::collections::BTreeMap;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::time::Instant;

use anyhow::{Context as _, Result, bail, ensure};
use serde_json::{Value, json};

use count::{Counts, MAX_ANSWER_CAP};
use drive::{DirRemote, Rclone, Remote, remote_done, upload_block};
use plan::{
    Block, DefaultPlan, FORMATS, G1_SEED_BASE, Plan, PoolFiles, Profile, R0_SEED_BASE,
    SMOKE_SEED_BASE, Settings, eval4_args, shape_of,
};
use pool::{Blocklist, BlocklistSpec, Pool, PoolSpec, build_pool};

/// Where the live decks and the census sit on the training machines.
const LIVE_DECKS: &str = "/home/ace/baylee-training/live-decks-20261205";
const CENSUS: &str = "/home/ace/baylee-training/h1/census.json";
const GATE_EVALS: &str = "/home/ace/baylee-training/k2/gate-evals";
const GEN_DECKS: &str = "/home/ace/baylee-training/k2/gen-decks";
/// Games of RL generation 1 (Selbstlernen-Plan 3.3); 16,000 if the critic fails K1.
const G1_GAMES: u64 = 8_000;
const REMOTE: &str = "gdrive:Baylee/AI/k2";

#[derive(Debug)]
#[allow(clippy::struct_excessive_bools, reason = "command line switches")]
struct Options {
    plan: Option<PathBuf>,
    write_plan: Option<PathBuf>,
    smoke: Option<u64>,
    games: u64,
    block_games: u64,
    round: Option<String>,
    census: PathBuf,
    live_decks: PathBuf,
    repo_root: Option<PathBuf>,
    gate_evals: Vec<PathBuf>,
    gate_evals_dir: PathBuf,
    live_weight: u64,
    gen_dir: PathBuf,
    gen_ratio_pct: u64,
    block_gate_decks: bool,
    make_decks: Option<PathBuf>,
    gen_count: usize,
    gen_seed: u64,
    generated: usize,
    out: PathBuf,
    eval4: Option<PathBuf>,
    net: Option<PathBuf>,
    opponent_net: Option<PathBuf>,
    g1: bool,
    remote: String,
    precision: String,
    threads: usize,
    batch: usize,
    servers: usize,
    max_decisions: u64,
    max_answer_cap: f64,
    nice: Option<i32>,
    env: Vec<(String, String)>,
    extra: Vec<String>,
    only: Vec<String>,
    dry_run: bool,
    check_remote: bool,
    count_report: Option<PathBuf>,
    keep_going: bool,
    keep_local: bool,
    retry_failed: bool,
}

#[allow(clippy::too_many_lines, reason = "one arm per flag")]
fn parse_options(args: &[String]) -> Result<Options> {
    let mut o = Options {
        plan: None,
        write_plan: None,
        smoke: None,
        games: 30_000,
        block_games: 1_000,
        round: None,
        census: CENSUS.into(),
        live_decks: LIVE_DECKS.into(),
        repo_root: None,
        gate_evals: Vec::new(),
        gate_evals_dir: GATE_EVALS.into(),
        live_weight: 3,
        gen_dir: GEN_DECKS.into(),
        gen_ratio_pct: 100,
        block_gate_decks: false,
        make_decks: None,
        gen_count: 1000,
        gen_seed: pool::GEN_DECK_SEED,
        generated: 0,
        out: PathBuf::new(),
        eval4: None,
        net: None,
        opponent_net: None,
        g1: false,
        remote: REMOTE.into(),
        precision: "float16".into(),
        threads: 512,
        batch: 128,
        servers: 1,
        max_decisions: 5000,
        max_answer_cap: MAX_ANSWER_CAP,
        nice: None,
        env: Vec::new(),
        extra: Vec::new(),
        only: Vec::new(),
        dry_run: false,
        check_remote: false,
        count_report: None,
        keep_going: false,
        keep_local: false,
        retry_failed: false,
    };
    let mut games_set = false;
    let mut iter = args.iter();
    while let Some(flag) = iter.next() {
        let mut value = || iter.next().with_context(|| format!("{flag} needs a value"));
        let number =
            |v: &String| -> Result<u64> { v.parse().with_context(|| format!("{flag} {v}")) };
        match flag.as_str() {
            "--plan" => o.plan = Some(value()?.into()),
            "--write-plan" => o.write_plan = Some(value()?.into()),
            "--smoke" => o.smoke = Some(number(value()?)?),
            "--games" => {
                o.games = number(value()?)?;
                games_set = true;
            }
            "--block-games" => o.block_games = number(value()?)?,
            "--round" => o.round = Some(value()?.clone()),
            "--census" => o.census = value()?.into(),
            "--live-decks" => o.live_decks = value()?.into(),
            "--repo-root" => o.repo_root = Some(value()?.into()),
            "--gate-eval" => o.gate_evals.push(value()?.into()),
            "--gate-evals-dir" => o.gate_evals_dir = value()?.into(),
            "--live-weight" => o.live_weight = number(value()?)?,
            "--gen-dir" => o.gen_dir = value()?.into(),
            "--block-gate-decks" => o.block_gate_decks = true,
            "--gen-ratio" => o.gen_ratio_pct = number(value()?)?,
            "--make-decks" => o.make_decks = Some(value()?.into()),
            "--gen-count" => o.gen_count = usize::try_from(number(value()?)?)?,
            "--gen-seed" => o.gen_seed = number(value()?)?,
            "--generated" => o.generated = usize::try_from(number(value()?)?)?,
            "--out" => o.out = value()?.into(),
            "--eval4" => o.eval4 = Some(value()?.into()),
            "--net" => o.net = Some(value()?.into()),
            "--opponent-net" => o.opponent_net = Some(value()?.into()),
            "--g1" => o.g1 = true,
            "--remote" => o.remote.clone_from(value()?),
            "--precision" => o.precision.clone_from(value()?),
            "--threads" => o.threads = usize::try_from(number(value()?)?)?,
            "--batch" => o.batch = usize::try_from(number(value()?)?)?,
            "--servers" => o.servers = usize::try_from(number(value()?)?)?,
            "--max-decisions" => o.max_decisions = number(value()?)?,
            "--max-answer-cap" => {
                o.max_answer_cap = value()?.parse().context("--max-answer-cap")?;
            }
            "--nice" => o.nice = Some(value()?.parse().context("--nice")?),
            "--env" => {
                let kv = value()?;
                let (k, v) = kv
                    .split_once('=')
                    .with_context(|| format!("--env {kv}: KEY=VALUE"))?;
                o.env.push((k.to_owned(), v.to_owned()));
            }
            "--extra" => o.extra.push(value()?.clone()),
            "--only" => o.only.push(value()?.clone()),
            "--dry-run" => o.dry_run = true,
            "--check-remote" => o.check_remote = true,
            "--count-report" => o.count_report = Some(value()?.into()),
            "--keep-going" => o.keep_going = true,
            "--keep-local" => o.keep_local = true,
            "--retry-failed" => o.retry_failed = true,
            other => bail!("k2-collect: unknown flag {other}"),
        }
    }
    if o.out.as_os_str().is_empty() {
        o.out = "k2-collect".into();
    }
    ensure!(
        o.threads > 0 && o.batch > 0 && o.servers > 0,
        "--threads, --batch and --servers are positive"
    );
    if o.g1 && !games_set {
        o.games = G1_GAMES;
    }
    ensure!(
        !o.g1 || o.smoke.is_some() || o.plan.is_some() || o.precision == "float32",
        "--g1 collects on-policy games: --precision float32 (eval4 refuses the on-policy purpose otherwise)"
    );
    ensure!(
        o.plan.is_none() || o.smoke.is_none(),
        "--plan and --smoke exclude each other"
    );
    if !o.dry_run
        && o.write_plan.is_none()
        && o.make_decks.is_none()
        && o.count_report.is_none()
    {
        ensure!(
            o.eval4.is_some() && o.net.is_some(),
            "k2-collect: --eval4 and --net are required (or --dry-run)"
        );
    }
    Ok(o)
}

/// `manifest.playable-*.represented.json` of a live-decks folder, else `manifest.playable-*.json`.
fn live_manifest(dir: &Path) -> Result<PathBuf> {
    let mut plain = Vec::new();
    let mut represented = Vec::new();
    for e in fs::read_dir(dir).with_context(|| format!("reading {}", dir.display()))? {
        let name = e?.file_name().to_string_lossy().into_owned();
        if name.starts_with("manifest.playable-") && name.ends_with(".represented.json") {
            represented.push(name);
        } else if name.starts_with("manifest.playable-")
            && Path::new(&name).extension().is_some_and(|x| x == "json")
        {
            plain.push(name);
        }
    }
    let mut pick = if represented.is_empty() {
        plain
    } else {
        represented
    };
    pick.sort();
    pick.pop()
        .map(|n| dir.join(n))
        .with_context(|| format!("no manifest.playable-*.json in {}", dir.display()))
}

#[allow(
    clippy::too_many_lines,
    reason = "smoke and round-0 plans side by side"
)]
fn default_plan_of(o: &Options, root: &Path) -> Result<Plan> {
    let repo = o.repo_root.clone().unwrap_or_else(|| root.to_owned());
    let mut pools = BTreeMap::new();
    for (format, _) in FORMATS {
        let live = live_manifest(&o.live_decks.join(format))?;
        pools.insert(
            format.to_owned(),
            vec![
                PoolSpec {
                    manifest: live,
                    root: o.live_decks.join(format),
                    role: "live".into(),
                },
                PoolSpec {
                    manifest: repo.join("data/decks/manifest.v4.json"),
                    root: repo.clone(),
                    role: "repo".into(),
                },
            ],
        );
    }
    for (format, shape) in FORMATS {
        let manifest = o.gen_dir.join(format!("{shape}.manifest.json"));
        if manifest.is_file()
            && let Some(specs) = pools.get_mut(format)
        {
            specs.push(PoolSpec {
                manifest,
                root: o.gen_dir.clone(),
                role: "generated".into(),
            });
        }
    }
    let mut gate_evals = o.gate_evals.clone();
    if gate_evals.is_empty()
        && let Ok(dir) = fs::read_dir(&o.gate_evals_dir)
    {
        gate_evals = dir
            .filter_map(|e| e.ok().map(|e| e.path()))
            .filter(|p| p.extension().is_some_and(|x| x == "json"))
            .collect();
        gate_evals.sort();
    }
    let census = fs::read(&o.census)
        .ok()
        .and_then(|b| serde_json::from_slice(&b).ok());
    let plan = if let Some(n) = o.smoke {
        // One block of N games per format: Expert, T 0.7, two seats.
        let mut p = plan::default_plan(&DefaultPlan {
            games: 3,
            block_games: 1,
            prefix: "smoke-".into(),
            round: o.round.clone().unwrap_or_else(|| "r0-smoke".into()),
            seed_base: SMOKE_SEED_BASE,
            census: None,
            seat_floor: 0.0,
            pools,
            live_weight: o.live_weight,
            gen_ratio_pct: o.gen_ratio_pct,
            block_gate_decks: o.block_gate_decks,
            blocklist: BlocklistSpec {
                gate_evals,
                ..BlocklistSpec::default()
            },
            generated: o.generated,
            profile: Profile::R0,
        })?;
        p.blocks.clear();
        for (i, (format, _)) in FORMATS.iter().enumerate() {
            p.blocks.push(Block {
                id: format!("smoke-{}-expert-t07-s2-000", &format[..3]),
                format: (*format).to_owned(),
                opponent: "expert".into(),
                seats: 2,
                mode: plan::Mode::T07,
                deals: n,
                first_seed: SMOKE_SEED_BASE + i as u64 * plan::SEED_STRIDE,
                deal_offset: 0,
                generated: o.generated,
            });
        }
        p.notes = vec![
            format!("smoke: {n} games per format, Expert, T 0.7, two seats; not round-0 data"),
            "block ids start with smoke-: W6 must not read this round folder".into(),
        ];
        p
    } else {
        let g1 = o.g1;
        plan::default_plan(&DefaultPlan {
            games: o.games,
            block_games: o.block_games,
            prefix: String::new(),
            round: o
                .round
                .clone()
                .unwrap_or_else(|| if g1 { "g1" } else { "r0" }.into()),
            seed_base: if g1 { G1_SEED_BASE } else { R0_SEED_BASE },
            census,
            seat_floor: 0.02,
            pools,
            live_weight: o.live_weight,
            gen_ratio_pct: o.gen_ratio_pct,
            block_gate_decks: o.block_gate_decks,
            blocklist: BlocklistSpec {
                gate_evals,
                // a later generation never plays round 0's seeds
                seed_ranges: if g1 { vec![(R0_SEED_BASE, plan::R0_SEED_END)] } else { Vec::new() },
                ..BlocklistSpec::default()
            },
            generated: o.generated,
            profile: if g1 { Profile::G1 } else { Profile::R0 },
        })?
    };
    Ok(plan)
}

fn load_plan(o: &Options, root: &Path) -> Result<Plan> {
    match &o.plan {
        Some(path) => {
            let mut plan: Plan = serde_json::from_slice(
                &fs::read(path).with_context(|| format!("reading {}", path.display()))?,
            )
            .with_context(|| format!("parsing {}", path.display()))?;
            if let Some(round) = &o.round {
                plan.round.clone_from(round);
            }
            Ok(plan)
        }
        None => default_plan_of(o, root),
    }
}

/// Every manifest of every format, once.
fn all_specs(plan: &Plan) -> Vec<PoolSpec> {
    let mut out: Vec<PoolSpec> = Vec::new();
    for spec in plan.pools.values().flatten() {
        if !out.contains(spec) {
            out.push(spec.clone());
        }
    }
    out
}

/// What a block needs of the machine it runs on.
trait Runner {
    /// Plays the block: eval4 with `args`, output below `dir`.
    fn play(&self, block: &Block, args: &[String], dir: &Path) -> Result<()>;
}

struct Eval4 {
    bin: PathBuf,
    nice: Option<i32>,
    env: Vec<(String, String)>,
}

impl Runner for Eval4 {
    fn play(&self, block: &Block, args: &[String], dir: &Path) -> Result<()> {
        let log = fs::File::create(dir.join("log.txt"))?;
        let mut cmd = match self.nice {
            Some(n) => {
                let mut c = Command::new("nice");
                c.arg("-n").arg(n.to_string()).arg(&self.bin);
                c
            }
            None => Command::new(&self.bin),
        };
        cmd.args(args)
            .envs(self.env.iter().map(|(k, v)| (k, v)))
            .stdout(Stdio::from(log.try_clone()?))
            .stderr(Stdio::from(log));
        let status = cmd
            .status()
            .with_context(|| format!("starting {}", self.bin.display()))?;
        if !status.success() {
            let tail = fs::read_to_string(dir.join("log.txt")).unwrap_or_default();
            let tail: String = tail
                .chars()
                .rev()
                .take(800)
                .collect::<Vec<_>>()
                .into_iter()
                .rev()
                .collect();
            bail!("eval4 of block {} exited {status}: {tail}", block.id);
        }
        Ok(())
    }
}

/// How one block stands.
#[derive(Debug, PartialEq, Eq)]
enum State {
    /// Filed (or, without a remote, played and counted).
    Done,
    /// Played and counted here, not yet filed.
    Staged,
    /// Played and failed its counts; stays out until `--retry-failed`.
    Failed,
    /// To play.
    Todo,
}

struct Ctx<'a> {
    out: &'a Path,
    remote: Option<&'a dyn Remote>,
    runner: &'a dyn Runner,
    settings: &'a Settings,
    blocklist: &'a Blocklist,
    pools: &'a BTreeMap<String, (PoolFiles, &'a Pool)>,
    eval4: &'a Path,
    eval4_sha: String,
    max_cap: f64,
    keep_local: bool,
    retry_failed: bool,
    keep_going: bool,
    round: &'a str,
    only: &'a [String],
}

fn block_dir(out: &Path, id: &str) -> PathBuf {
    out.join("blocks").join(id)
}

fn state_of(c: &Ctx, b: &Block) -> Result<State> {
    let dir = block_dir(c.out, &b.id);
    if let Some(remote) = c.remote
        && remote_done(remote, &b.id)?.is_some()
    {
        return Ok(State::Done);
    }
    if dir.join("failed.json").is_file() && !c.retry_failed {
        return Ok(State::Failed);
    }
    // Filed blocks drop their records locally; a manifest without them cannot be filed again, so the block is played again.
    let staged =
        dir.join("manifest.json").is_file() && (c.remote.is_none() || dir.join("records").is_dir());
    Ok(match (staged, c.remote.is_some()) {
        (true, false) => State::Done,
        (true, true) => State::Staged,
        (false, _) => State::Todo,
    })
}

fn utc_now() -> String {
    time::OffsetDateTime::now_utc()
        .format(&time::format_description::well_known::Rfc3339)
        .unwrap_or_default()
}

fn sha256_file(path: &Path) -> Result<String> {
    use sha2::{Digest as _, Sha256};
    use std::io::Read as _;
    let mut f = fs::File::open(path).with_context(|| format!("reading {}", path.display()))?;
    let mut h = Sha256::new();
    let mut buf = vec![0_u8; 1 << 20];
    loop {
        let n = f.read(&mut buf)?;
        if n == 0 {
            break;
        }
        h.update(&buf[..n]);
    }
    Ok(pool::hex(&h.finalize()))
}

fn local_files(dir: &Path) -> Result<Vec<Value>> {
    fn walk(dir: &Path, prefix: &str, out: &mut Vec<Value>) -> Result<()> {
        let mut entries: Vec<_> = fs::read_dir(dir)?.collect::<std::io::Result<_>>()?;
        entries.sort_by_key(fs::DirEntry::file_name);
        for e in entries {
            let name = format!("{prefix}{}", e.file_name().to_string_lossy());
            if e.file_type()?.is_dir() {
                walk(&e.path(), &format!("{name}/"), out)?;
            } else {
                out.push(json!({"path": name, "size": e.metadata()?.len()}));
            }
        }
        Ok(())
    }
    let mut out = Vec::new();
    walk(&dir.join("records"), "records/", &mut out)?;
    out.push(json!({"path": "eval.json", "size": fs::metadata(dir.join("eval.json"))?.len()}));
    Ok(out)
}

/// Plays one block and writes its manifest; on failed counts writes `failed.json` and errors.
#[allow(
    clippy::too_many_lines,
    reason = "one block: play, count, audit, manifest"
)]
fn play_block(c: &Ctx, b: &Block) -> Result<()> {
    let dir = block_dir(c.out, &b.id);
    let _ = fs::remove_dir_all(&dir);
    fs::create_dir_all(&dir)?;
    let (files, pool) = c
        .pools
        .get(&b.format)
        .with_context(|| format!("no pool for {}", b.format))?;
    let args = eval4_args(c.settings, b, files, &dir)?;
    let started = utc_now();
    let t0 = Instant::now();
    c.runner.play(b, &args, &dir)?;
    let wall = t0.elapsed().as_secs_f64();
    let fail = |why: &anyhow::Error, counts: Option<&Counts>| {
        let _ = fs::write(
            dir.join("failed.json"),
            serde_json::to_string_pretty(
                &json!({"block": b.id, "why": why.to_string(), "counts": counts}),
            )
            .unwrap_or_default(),
        );
    };
    let verdict = (|| -> Result<(Counts, Value, usize)> {
        // eval4 writes eval.json when the run ends; it names the deals it completed.
        let eval: Value = serde_json::from_slice(
            &fs::read(dir.join("eval.json")).context("eval4 left no eval.json")?,
        )?;
        ensure!(
            eval["deals"].as_u64() == Some(b.deals),
            "eval4 completed {} of {} deals",
            eval["deals"],
            b.deals
        );
        let games = fs::read_to_string(dir.join("records/games.jsonl"))?;
        let counts = Counts::read(&games, b.seats)?;
        ensure!(
            counts.games == b.deals,
            "{} games recorded of {} planned",
            counts.games,
            b.deals
        );
        let run: Value = serde_json::from_slice(&fs::read(dir.join("records/run.json"))?)?;
        let audited = c.blocklist.audit_run(&run)?;
        counts.check_cap(c.max_cap)?;
        Ok((counts, eval, audited))
    })();
    let (counts, eval, audited) = match verdict {
        Ok(v) => v,
        Err(e) => {
            let counts = Counts::read(
                &fs::read_to_string(dir.join("records/games.jsonl")).unwrap_or_default(),
                b.seats,
            )
            .ok();
            fail(&e, counts.as_ref());
            return Err(e.context(format!("block {}", b.id)));
        }
    };
    let net_meta = c.settings.net.join("model.onnx.json");
    let manifest = json!({
        "schema": "k2-block/1",
        "id": b.id, "round": c.round, "smoke": b.id.starts_with("smoke-"),
        "block": b, "command": args, "started_utc": started, "finished_utc": utc_now(), "wall_secs": wall,
        "host": fs::read_to_string("/etc/hostname").unwrap_or_default().trim(),
        "eval4": {"path": c.eval4, "sha256": c.eval4_sha},
        "net": {"path": c.settings.net, "metadata_sha256": sha256_file(&net_meta).ok(),
                "source_checkpoint_sha256": eval["collection_contract"]["learner_model_identity"]["source_checkpoint_sha256"],
                "precision": c.settings.precision},
        "purpose": eval["collection_contract"]["purpose"],
        "pool": {"manifest_sha256": pool.sha256, "decks": pool.decks, "report": pool.report},
        "seeds": {"first": b.first_seed, "deal_offset": b.deal_offset, "last_deal_seed": b.first_seed + b.deal_offset + b.deals, "policy": plan::policy_seed(b)},
        "counts": counts, "answer_cap_rate": counts.cap_rate(), "audited_run_decks": audited,
        "eval": {"elapsed_secs": eval["elapsed_secs"], "net_answers": eval["net_answers"], "latency_ms": eval["latency_ms"],
                 "generated_deck_count": eval["generated_deck_count"], "accepted_deck_count": eval["accepted_deck_count"]},
        "files": local_files(&dir)?,
    });
    // The manifest is the last file written: its presence is "played and counted".
    let tmp = dir.join("manifest.json.part");
    fs::write(&tmp, serde_json::to_string_pretty(&manifest)?)?;
    fs::rename(tmp, dir.join("manifest.json"))?;
    Ok(())
}

/// What a collection did.
#[derive(Debug, Default, PartialEq, Eq)]
struct Summary {
    skipped: Vec<String>,
    played: Vec<String>,
    uploaded: Vec<String>,
    failed: Vec<String>,
}

fn collect(c: &Ctx, plan: &Plan) -> Result<Summary> {
    let mut s = Summary::default();
    for b in plan
        .blocks
        .iter()
        .filter(|b| c.only.is_empty() || c.only.iter().any(|p| b.id.starts_with(p.as_str())))
    {
        let mut state = state_of(c, b)?;
        match state {
            State::Done => {
                eprintln!("k2-collect: {} is done, skipped", b.id);
                s.skipped.push(b.id.clone());
                continue;
            }
            State::Failed => {
                eprintln!(
                    "k2-collect: {} failed before (failed.json); --retry-failed plays it again",
                    b.id
                );
                s.failed.push(b.id.clone());
                if c.keep_going {
                    continue;
                }
                bail!("block {} failed before; stopping", b.id);
            }
            State::Todo => {
                eprintln!(
                    "k2-collect: playing {} ({} games, {} seats vs {})",
                    b.id, b.deals, b.seats, b.opponent
                );
                if let Err(e) = play_block(c, b) {
                    s.failed.push(b.id.clone());
                    eprintln!("k2-collect: FAILED {}: {e:#}", b.id);
                    if c.keep_going && block_dir(c.out, &b.id).join("failed.json").is_file() {
                        continue;
                    }
                    return Err(e);
                }
                s.played.push(b.id.clone());
                state = if c.remote.is_some() {
                    State::Staged
                } else {
                    State::Done
                };
            }
            State::Staged => {}
        }
        if state == State::Staged
            && let Some(remote) = c.remote
        {
            let dir = block_dir(c.out, &b.id);
            eprintln!("k2-collect: uploading {}", b.id);
            upload_block(remote, &b.id, &dir)?;
            s.uploaded.push(b.id.clone());
            if !c.keep_local {
                let _ = fs::remove_dir_all(dir.join("records"));
            }
        }
    }
    Ok(s)
}

/// Prints the plan and the blocklist checks.
fn print_dry_run(
    o: &Options,
    plan: &Plan,
    bl: &Blocklist,
    pools: &BTreeMap<String, Pool>,
    c: Option<&Ctx>,
) {
    println!(
        "k2-collect dry run: round {} on remote {}",
        plan.round, o.remote
    );
    for n in &plan.notes {
        println!("  note: {n}");
    }
    println!(
        "blocks: {}, games: {}",
        plan.blocks.len(),
        plan.blocks.iter().map(|b| b.deals).sum::<u64>()
    );
    for (cell, games) in plan.totals() {
        println!("  {games:>6}  {cell}");
    }
    println!(
        "seeds: {}..{} (blocked gate ranges: {})",
        plan.blocks.iter().map(|b| b.first_seed).min().unwrap_or(0),
        plan.blocks
            .iter()
            .map(|b| b.first_seed + b.deal_offset + b.deals)
            .max()
            .unwrap_or(0),
        bl.report["seed_ranges"]
    );
    println!("blocklist: {} decks; {}", bl.len(), bl.report);
    for (format, pool) in pools {
        println!(
            "pool {format}: {} decks, sha256 {}\n  {}",
            pool.decks,
            &pool.sha256[..12],
            pool.report
        );
    }
    println!("checks:");
    println!(
        "  every block's seeds are disjoint from each other and from the gate ranges: ok (validated)"
    );
    if plan.block_gate_decks {
        println!(
            "  every pool deck is a train deck, none identical to or >= 0.8 shared with a gate deck: ok (built so)"
        );
    } else {
        println!(
            "  decks shared with the gate by design (--block-gate-decks refuses them): every pool deck is a train deck; held out = deals and seeds"
        );
    }
    println!(
        "  eval4 line has no --numbers-only, deck split train, gate seeds absent: ok (unit-tested)"
    );
    println!(
        "  answer_cap limit per block: {:.1} %",
        100.0 * o.max_answer_cap
    );
    println!(
        "{:<34} {:>6} {:>5} {:<8} {:<7} {:>10}  state",
        "block", "games", "seats", "opp", "mode", "first seed"
    );
    for b in &plan.blocks {
        let state = match c.filter(|_| o.check_remote || o.remote == "none") {
            Some(c) => {
                state_of(c, b).map_or_else(|e| format!("unknown ({e:#})"), |s| format!("{s:?}"))
            }
            None => "-".into(),
        };
        println!(
            "{:<34} {:>6} {:>5} {:<8} {:<7} {:>10}  {state}",
            b.id,
            b.deals,
            b.seats,
            b.opponent,
            format!("{:?}", b.mode),
            b.first_seed
        );
    }
}

#[allow(clippy::too_many_lines, reason = "one linear setup")]
pub fn run(root: &Path, args: &[String]) -> Result<()> {
    let o = parse_options(args)?;
    if let Some(dir) = &o.make_decks {
        let repo = o.repo_root.clone().unwrap_or_else(|| root.to_owned());
        for (n, (_, shape)) in FORMATS.iter().enumerate() {
            let seed = o.gen_seed + n as u64;
            let manifest = pool::generate_decks(&repo, dir, shape, o.gen_count, seed)?;
            eprintln!(
                "k2-collect: {} {shape} decks (deck seed {seed}) in {}",
                o.gen_count,
                manifest.display()
            );
        }
        return Ok(());
    }
    let plan = load_plan(&o, root)?;
    if let Some(path) = &o.write_plan {
        fs::write(path, serde_json::to_string_pretty(&plan)?)?;
        eprintln!(
            "k2-collect: plan of {} blocks written to {}",
            plan.blocks.len(),
            path.display()
        );
        if !o.dry_run && o.eval4.is_none() {
            return Ok(());
        }
    }
    let mut blocklist = Blocklist::build(&all_specs(&plan), &plan.blocklist)?;
    if !plan.block_gate_decks {
        blocklist = blocklist.decks_shared_by_design();
    }
    plan.validate(&blocklist)?;
    let pool_dir = o.out.join("pool");
    let mut pools: BTreeMap<String, Pool> = BTreeMap::new();
    let used: std::collections::BTreeSet<&str> =
        plan.blocks.iter().map(|b| b.format.as_str()).collect();
    for (format, specs) in &plan.pools {
        if used.contains(format.as_str()) {
            pools.insert(
                format.clone(),
                build_pool(
                    shape_of(format)?,
                    specs,
                    plan.live_weight,
                    plan.gen_ratio_pct,
                    &blocklist,
                    &pool_dir,
                )?,
            );
        }
    }
    let remote: Option<Box<dyn Remote>> = match o.remote.as_str() {
        "none" => None,
        r if r.contains(':') => Some(Box::new(Rclone::new(&format!(
            "{}/{}/records",
            r.trim_end_matches('/'),
            plan.round
        )))),
        r => Some(Box::new(DirRemote::new(
            &Path::new(r).join(&plan.round).join("records"),
        ))),
    };
    if let Some(path) = &o.count_report {
        let remote = remote.as_deref().context("--count-report needs a remote")?;
        fs::write(path, report::count_report(remote, &plan, o.max_answer_cap)?)?;
        eprintln!("k2-collect: count report written to {}", path.display());
        return Ok(());
    }
    let settings = Settings {
        net: o.net.clone().unwrap_or_default(),
        precision: o.precision.clone(),
        threads: o.threads,
        batch: o.batch,
        servers: o.servers,
        max_decisions: o.max_decisions,
        extra: o.extra.clone(),
        opponent_net: o.opponent_net.clone(),
    };
    let runner = Eval4 {
        bin: o.eval4.clone().unwrap_or_default(),
        nice: o.nice,
        env: o.env.clone(),
    };
    let pool_files: BTreeMap<String, (PoolFiles, &Pool)> = pools
        .iter()
        .map(|(f, p)| {
            (
                f.clone(),
                (
                    PoolFiles {
                        manifest: p.manifest.clone(),
                        weights: p.weights.clone(),
                    },
                    p,
                ),
            )
        })
        .collect();
    let eval4_sha = if o.dry_run {
        String::new()
    } else {
        sha256_file(o.eval4.as_deref().context("--eval4")?)?
    };
    let ctx = Ctx {
        out: &o.out,
        remote: remote.as_deref(),
        runner: &runner,
        settings: &settings,
        blocklist: &blocklist,
        pools: &pool_files,
        eval4: o.eval4.as_deref().unwrap_or(Path::new("")),
        eval4_sha,
        max_cap: o.max_answer_cap,
        keep_local: o.keep_local,
        retry_failed: o.retry_failed,
        keep_going: o.keep_going,
        round: &plan.round,
        only: &o.only,
    };
    if o.dry_run {
        print_dry_run(&o, &plan, &blocklist, &pools, Some(&ctx));
        return Ok(());
    }
    let summary = collect(&ctx, &plan)?;
    eprintln!(
        "k2-collect: {} played, {} uploaded, {} skipped, {} failed",
        summary.played.len(),
        summary.uploaded.len(),
        summary.skipped.len(),
        summary.failed.len()
    );
    ensure!(
        summary.failed.is_empty(),
        "failed blocks: {}",
        summary.failed.join(", ")
    );
    Ok(())
}

#[cfg(test)]
pub(crate) mod tests_support {
    use super::pool::Blocklist;

    /// A blocklist with the built-in seed ranges and one dummy deck.
    pub(crate) fn empty_blocklist() -> Blocklist {
        Blocklist::for_tests(vec![vec![u32::MAX]])
    }
}

#[cfg(test)]
mod tests;
