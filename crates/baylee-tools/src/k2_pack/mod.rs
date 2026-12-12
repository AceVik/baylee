//! `cargo tools k2-pack`: round-0 records into critic5 packs (Kritiker 2, W6).
//!
//! ```text
//! k2-pack build --records R --out O --work W ...      # records -> packs, one convert/plan/pack per pack
//! k2-pack build --calibrate ...                       # measure bytes per record byte, write ratios.json
//! k2-pack upload --from HOST:O --staging S --remote R # packs -> Drive, then the manifest
//! k2-pack check --entries O/entries --gate-seeds F    # gate seeds and splits across all packs
//! ```
//!
//! A pack is one converted set (several blocks and deals mixed, so every pack
//! holds every format and opponent class) with the frames the critic trainer
//! reads of it: all histories of the net seats of both cross-fit folds, whatever
//! their split, because the trainer re-derives train / calibration / gate from
//! each game's deal (`split.rs`). Deals are never cut: a deal's games (both
//! focal seats) go to one pack. The converter is `convert4`, the plan is
//! `train_critic5 --plan-out` and the packer `trajectory_cache4 pack-run`; this
//! program orders and sizes the work, adds the condition fields the converter
//! does not write (`pilot_levels`, `play_mode`) to the markers, and never lets a
//! gate seed into a pack.

mod build;
mod check;
mod split;
mod units;
mod upload;

use std::path::{Path, PathBuf};

use anyhow::{Context as _, Result, bail};

/// Packs hold about this many bytes of frames (`pack.bin`).
pub const TARGET_BYTES: u64 = 256 << 20;
/// The seeds the plan keeps out of every training pack (`k2/gate-seeds.json`).
pub const GATE_SEEDS: &str = "/home/ace/baylee-training/k2/gate-seeds.json";

#[derive(Debug, Default)]
pub struct Options {
    pub records: PathBuf,
    pub out: PathBuf,
    pub work: PathBuf,
    pub convert4: PathBuf,
    pub cache4: PathBuf,
    pub python: PathBuf,
    pub trainer: PathBuf,
    pub train_ops: PathBuf,
    pub init: PathBuf,
    pub train_manifest: PathBuf,
    pub gate_seeds: PathBuf,
    pub ratios: Option<PathBuf>,
    pub calibrate: bool,
    pub dry_run: bool,
    pub target_bytes: u64,
    pub hold: u64,
    pub calibration_share: u64,
    pub order_seed: u64,
    pub threads: usize,
    pub torch_threads: usize,
    pub nice: i32,
    pub first: usize,
    pub last: usize,
    pub keep_work: bool,
    pub prune_source: bool,
    pub follow: bool,
    pub shard: Option<(u64, u64)>,
    pub from: String,
    pub staging: PathBuf,
    pub remote: String,
    pub entries: PathBuf,
    pub only_blocks: Vec<String>,
}

fn parse(args: &[String]) -> Result<Options> {
    let mut o = Options {
        gate_seeds: GATE_SEEDS.into(),
        target_bytes: TARGET_BYTES,
        hold: 8,
        calibration_share: 10,
        order_seed: 1,
        threads: 0,
        torch_threads: 4,
        nice: 10,
        first: 1,
        last: usize::MAX,
        ..Options::default()
    };
    let mut it = args.iter();
    while let Some(flag) = it.next() {
        let mut value = || it.next().with_context(|| format!("{flag} needs a value"));
        match flag.as_str() {
            "--records" => o.records = value()?.into(),
            "--out" => o.out = value()?.into(),
            "--work" => o.work = value()?.into(),
            "--convert4" => o.convert4 = value()?.into(),
            "--cache4" => o.cache4 = value()?.into(),
            "--python" => o.python = value()?.into(),
            "--trainer" => o.trainer = value()?.into(),
            "--train-ops" => o.train_ops = value()?.into(),
            "--init" => o.init = value()?.into(),
            "--train-manifest" => o.train_manifest = value()?.into(),
            "--gate-seeds" => o.gate_seeds = value()?.into(),
            "--ratios" => o.ratios = Some(value()?.into()),
            "--target-bytes" => o.target_bytes = value()?.parse().context(flag.clone())?,
            "--hold" => o.hold = value()?.parse().context(flag.clone())?,
            "--calibration-share" => {
                o.calibration_share = value()?.parse().context(flag.clone())?
            }
            "--order-seed" => o.order_seed = value()?.parse().context(flag.clone())?,
            "--threads" => o.threads = value()?.parse().context(flag.clone())?,
            "--torch-threads" => o.torch_threads = value()?.parse().context(flag.clone())?,
            "--nice" => o.nice = value()?.parse().context(flag.clone())?,
            "--first" => o.first = value()?.parse().context(flag.clone())?,
            "--last" => o.last = value()?.parse().context(flag.clone())?,
            "--only" => o.only_blocks.push(value()?.clone()),
            "--from" => o.from.clone_from(value()?),
            "--staging" => o.staging = value()?.into(),
            "--remote" => o.remote.clone_from(value()?),
            "--entries" => o.entries = value()?.into(),
            "--calibrate" => o.calibrate = true,
            "--dry-run" => o.dry_run = true,
            "--keep-work" => o.keep_work = true,
            "--prune-source" => o.prune_source = true,
            "--follow" => o.follow = true,
            "--shard" => {
                let text = value()?;
                let (i, n) = text.split_once('/').context("--shard I/N")?;
                o.shard = Some((
                    i.parse().context("--shard I")?,
                    n.parse().context("--shard N")?,
                ));
            }
            other => bail!("k2-pack: unknown flag {other}"),
        }
    }
    Ok(o)
}

/// Entry point of the subcommand.
///
/// # Errors
/// Any failed step; a rerun continues where the packs stopped.
pub fn run(_root: &Path, args: &[String]) -> Result<()> {
    let Some((command, rest)) = args.split_first() else {
        bail!("k2-pack: build | upload | check");
    };
    let o = parse(rest)?;
    match command.as_str() {
        "build" => build::run(&o),
        "upload" => upload::run(&o),
        "check" => check::run(&o),
        other => bail!("k2-pack: unknown command {other} (build | upload | check)"),
    }
}
