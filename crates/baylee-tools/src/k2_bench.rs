//! `cargo tools k2-bench`: the collection-throughput sweep of Kritiker 2 (gate T0).
//!
//! Runs `eval4` once per cell, `FORMAT:THREADS:SERVERS:BATCH:DEALS`, and
//! records per cell what the gate reads: net answers per second, rows per
//! batch call, GPU load and CPU seconds per game. `--threads` is the number
//! of games in flight: every game owns a thread that blocks on the batch
//! server while the net answers, so it may exceed the cores.
//!
//! ```text
//! cargo tools k2-bench --eval4 bin/eval4 --model refs/terra11-main \
//!     --decks-dir live-decks --out sweep --opponent expert \
//!     --cell standard:47:1:32:150 --cell standard:128:2:64:400
//! ```
//!
//! Every cell is appended to `OUT/cells.jsonl` as it ends, and `OUT/sweep.json`
//! holds all of them; a cell already in `cells.jsonl` is skipped, so an
//! interrupted sweep resumes. The game-engine seconds are CPU seconds of the
//! whole machine over the cell (engine, house AI, batching), per game.

use std::collections::BTreeSet;
use std::fs;
use std::io::Write as _;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::{Duration, Instant};

use anyhow::{Context as _, Result, bail};
use serde_json::{Value, json};

#[derive(Debug, Clone, PartialEq, Eq)]
struct Cell {
    format: String,
    threads: usize,
    servers: usize,
    batch: usize,
    deals: usize,
}

impl Cell {
    fn parse(text: &str) -> Result<Self> {
        let parts: Vec<&str> = text.split(':').collect();
        let [format, threads, servers, batch, deals] = parts[..] else {
            bail!("a cell is FORMAT:THREADS:SERVERS:BATCH:DEALS, got {text:?}");
        };
        shape_of(format)?;
        let number = |name: &str, value: &str| -> Result<usize> {
            let n: usize = value.parse().with_context(|| format!("{name} of {text:?}"))?;
            if n == 0 {
                bail!("{name} of {text:?} is zero");
            }
            Ok(n)
        };
        Ok(Self {
            format: format.to_string(),
            threads: number("threads", threads)?,
            servers: number("servers", servers)?,
            batch: number("batch", batch)?,
            deals: number("deals", deals)?,
        })
    }

    fn id(&self) -> String {
        format!(
            "{}-t{}-s{}-b{}-d{}",
            self.format, self.threads, self.servers, self.batch, self.deals
        )
    }
}

/// The `--shape` of eval4 for a format name.
fn shape_of(format: &str) -> Result<&'static str> {
    match format {
        "standard" => Ok("constructed"),
        "highlander" => Ok("highlander"),
        "commander" => Ok("commander"),
        _ => bail!("format {format:?}: standard, highlander or commander"),
    }
}

struct Options {
    eval4: PathBuf,
    model: PathBuf,
    decks_dir: PathBuf,
    out: PathBuf,
    opponent: String,
    precision: String,
    first_seed: u64,
    cells: Vec<Cell>,
    extra: Vec<String>,
}

fn parse_options(args: &[String]) -> Result<Options> {
    let mut o = Options {
        eval4: PathBuf::new(),
        model: PathBuf::new(),
        decks_dir: PathBuf::new(),
        out: PathBuf::new(),
        opponent: "expert".into(),
        precision: "float16".into(),
        first_seed: 97_960_001,
        cells: Vec::new(),
        extra: Vec::new(),
    };
    let mut iter = args.iter();
    while let Some(flag) = iter.next() {
        let mut value = || iter.next().with_context(|| format!("{flag} needs a value"));
        match flag.as_str() {
            "--eval4" => o.eval4 = value()?.into(),
            "--model" => o.model = value()?.into(),
            "--decks-dir" => o.decks_dir = value()?.into(),
            "--out" => o.out = value()?.into(),
            "--opponent" => o.opponent = value()?.clone(),
            "--precision" => o.precision = value()?.clone(),
            "--first-seed" => o.first_seed = value()?.parse().context("--first-seed")?,
            "--cell" => o.cells.push(Cell::parse(value()?)?),
            "--extra" => o.extra.push(value()?.clone()),
            other => bail!("k2-bench: unknown flag {other}"),
        }
    }
    for (name, empty) in [
        ("--eval4", o.eval4.as_os_str().is_empty()),
        ("--model", o.model.as_os_str().is_empty()),
        ("--decks-dir", o.decks_dir.as_os_str().is_empty()),
        ("--out", o.out.as_os_str().is_empty()),
        ("--cell", o.cells.is_empty()),
    ] {
        if empty {
            bail!("k2-bench: {name} is required");
        }
    }
    Ok(o)
}

/// The eval4 command line of a cell; the deck pool is the test split of the
/// live decks, the seeds those of the play gate.
fn eval4_args(o: &Options, cell: &Cell, dir: &Path) -> Result<Vec<String>> {
    let manifest = o.decks_dir.join(&cell.format).join("manifest.colab.json");
    let mut a: Vec<String> = [
        "--model",
        &o.model.display().to_string(),
        "--against",
        &o.opponent,
        "--precision",
        &o.precision,
        "--raw-policy",
        "--numbers-only",
        "--no-baseline",
        "--temperature",
        "0",
        "--thinking-steps",
        "2",
        "--seats",
        "2",
        "--deals",
        &cell.deals.to_string(),
        "--generated",
        "0",
        "--shape",
        shape_of(&cell.format)?,
        "--decks-manifest",
        &manifest.display().to_string(),
        "--deck-split",
        "test",
        "--deck-schedule",
        "round-robin",
        "--first-seed",
        &o.first_seed.to_string(),
        "--policy-seed",
        "97960117",
        "--max-decisions",
        "5000",
        "--threads",
        &cell.threads.to_string(),
        "--inference-batch",
        &cell.batch.to_string(),
        "--inference-servers",
        &cell.servers.to_string(),
        "--record-out",
        &dir.join("records").display().to_string(),
        "--out",
        &dir.join("eval.json").display().to_string(),
    ]
    .iter()
    .map(|s| (*s).to_string())
    .collect();
    a.extend(o.extra.iter().cloned());
    Ok(a)
}

/// Busy and total jiffies of the first line of `/proc/stat`.
fn cpu_jiffies(stat: &str) -> Option<(u64, u64)> {
    let line = stat.lines().next()?;
    let fields: Vec<u64> = line
        .split_whitespace()
        .skip(1)
        .map(|f| f.parse().ok())
        .collect::<Option<_>>()?;
    if fields.len() < 8 {
        return None;
    }
    // user nice system idle iowait irq softirq steal
    let idle = fields[3] + fields[4];
    let total: u64 = fields[..8].iter().sum();
    Some((total - idle, total))
}

/// `utilization.gpu, memory.used` as `nvidia-smi --format=csv,noheader,nounits` prints them.
fn parse_smi(line: &str) -> Option<(f64, f64)> {
    let (util, mem) = line.split_once(',')?;
    Some((util.trim().parse().ok()?, mem.trim().parse().ok()?))
}

#[derive(Default)]
struct GpuSamples {
    util: Vec<f64>,
    mem_mib: Vec<f64>,
}

impl GpuSamples {
    fn summary(&self) -> Value {
        let mean = |v: &[f64]| (!v.is_empty()).then(|| v.iter().sum::<f64>() / v.len() as f64);
        let max = |v: &[f64]| v.iter().copied().fold(None, |m: Option<f64>, x| Some(m.map_or(x, |m| m.max(x))));
        json!({
            "samples": self.util.len(),
            "util_mean": mean(&self.util),
            "util_max": max(&self.util),
            "mem_mib_max": max(&self.mem_mib),
        })
    }
}

fn sample_gpu(stop: &AtomicBool) -> GpuSamples {
    let mut s = GpuSamples::default();
    while !stop.load(Ordering::Relaxed) {
        if let Ok(out) = Command::new("nvidia-smi")
            .args(["--query-gpu=utilization.gpu,memory.used", "--format=csv,noheader,nounits"])
            .output()
            && let Some((u, m)) = parse_smi(&String::from_utf8_lossy(&out.stdout))
        {
            s.util.push(u);
            s.mem_mib.push(m);
        }
        std::thread::sleep(Duration::from_millis(1000));
    }
    s
}

fn number(v: &Value, path: &[&str]) -> Option<f64> {
    path.iter().try_fold(v, |v, k| v.get(k))?.as_f64()
}

/// The numbers of one cell from eval.json, the wall time and the CPU delta.
fn metrics(eval: &Value, wall: f64, busy_jiffies: u64, hz: f64, cores: usize, gpu: &GpuSamples) -> Value {
    let elapsed = number(eval, &["elapsed_secs"]).unwrap_or(wall);
    let games = number(eval, &["games"]).unwrap_or(0.0);
    let answers = number(eval, &["net_answers"]).unwrap_or(0.0);
    let rows = number(eval, &["inference_batch", "rows"]).unwrap_or(0.0);
    let calls = number(eval, &["inference_batch", "calls"]).unwrap_or(0.0);
    let call_seconds = number(eval, &["inference_batch", "call_seconds"]).unwrap_or(0.0);
    let cpu_secs = busy_jiffies as f64 / hz;
    let per = |x: f64, d: f64| (d > 0.0).then(|| x / d);
    json!({
        "games": games,
        "elapsed_secs": elapsed,
        "wall_secs": wall,
        "net_answers": answers,
        "answers_per_s": per(answers, elapsed),
        "rows_per_s": per(rows, elapsed),
        "mean_batch_rows": per(rows, calls),
        "calls_per_s": per(calls, elapsed),
        "call_seconds_per_game": per(call_seconds, games),
        "games_per_h": per(games * 3600.0, elapsed),
        "answers_per_game": per(answers, games),
        "cpu_busy_pct": per(cpu_secs * 100.0, elapsed * cores as f64),
        "engine_cpu_secs_per_game": per(cpu_secs, games),
        "latency_ms": eval.get("latency_ms"),
        "gpu": gpu.summary(),
    })
}

fn run_cell(o: &Options, cell: &Cell) -> Result<Value> {
    let dir = o.out.join("cells").join(cell.id());
    let _ = fs::remove_dir_all(&dir);
    fs::create_dir_all(&dir)?;
    let log = fs::File::create(dir.join("log.txt"))?;
    let stop = Arc::new(AtomicBool::new(false));
    let sampler = {
        let stop = stop.clone();
        std::thread::spawn(move || sample_gpu(&stop))
    };
    let before = cpu_jiffies(&fs::read_to_string("/proc/stat")?).context("/proc/stat")?;
    let started = Instant::now();
    let status = Command::new(&o.eval4)
        .args(eval4_args(o, cell, &dir)?)
        .stdout(Stdio::from(log.try_clone()?))
        .stderr(Stdio::from(log))
        .status()
        .with_context(|| format!("starting {}", o.eval4.display()))?;
    let wall = started.elapsed().as_secs_f64();
    let after = cpu_jiffies(&fs::read_to_string("/proc/stat")?).context("/proc/stat")?;
    stop.store(true, Ordering::Relaxed);
    let gpu = sampler.join().unwrap_or_default();
    if !status.success() {
        let tail = fs::read_to_string(dir.join("log.txt")).unwrap_or_default();
        let tail: String = tail.chars().rev().take(600).collect::<Vec<_>>().into_iter().rev().collect();
        bail!("eval4 of cell {} exited {status}: {tail}", cell.id());
    }
    let eval: Value = serde_json::from_slice(&fs::read(dir.join("eval.json"))?)?;
    let cores = std::thread::available_parallelism().map_or(1, std::num::NonZeroUsize::get);
    let mut m = metrics(&eval, wall, after.0.saturating_sub(before.0), 100.0, cores, &gpu);
    m["cell"] = json!({"id": cell.id(), "format": cell.format, "threads": cell.threads,
        "servers": cell.servers, "batch": cell.batch, "deals": cell.deals, "opponent": o.opponent});
    m["cores"] = json!(cores);
    // The records are only needed to have played the games; keep disk free.
    let _ = fs::remove_dir_all(dir.join("records"));
    Ok(m)
}

fn done_cells(path: &Path) -> BTreeSet<String> {
    fs::read_to_string(path)
        .unwrap_or_default()
        .lines()
        .filter_map(|l| serde_json::from_str::<Value>(l).ok())
        .filter_map(|v| v["cell"]["id"].as_str().map(str::to_string))
        .collect()
}

pub fn run(_root: &Path, args: &[String]) -> Result<()> {
    let o = parse_options(args)?;
    fs::create_dir_all(&o.out)?;
    let jsonl = o.out.join("cells.jsonl");
    for cell in &o.cells {
        if done_cells(&jsonl).contains(&cell.id()) {
            eprintln!("k2-bench: {} is done, skipped", cell.id());
            continue;
        }
        eprintln!("k2-bench: {}", cell.id());
        let m = run_cell(&o, cell)?;
        eprintln!(
            "k2-bench:   {} answers/s, batch {}, gpu {}%",
            m["answers_per_s"], m["mean_batch_rows"], m["gpu"]["util_mean"]
        );
        let mut f = fs::OpenOptions::new().create(true).append(true).open(&jsonl)?;
        writeln!(f, "{}", serde_json::to_string(&m)?)?;
    }
    let all: Vec<Value> = fs::read_to_string(&jsonl)?
        .lines()
        .filter_map(|l| serde_json::from_str(l).ok())
        .collect();
    fs::write(o.out.join("sweep.json"), serde_json::to_string_pretty(&json!({ "cells": all }))?)?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_cell_is_five_numbers_and_a_format() {
        let c = Cell::parse("highlander:128:2:64:400").unwrap();
        assert_eq!((c.threads, c.servers, c.batch, c.deals), (128, 2, 64, 400));
        assert_eq!(c.id(), "highlander-t128-s2-b64-d400");
        assert!(Cell::parse("standard:0:1:32:10").is_err());
        assert!(Cell::parse("modern:1:1:32:10").is_err());
        assert!(Cell::parse("standard:1:1:32").is_err());
    }

    #[test]
    fn the_eval4_line_carries_games_in_flight_and_servers() {
        let o = parse_options(
            &["--eval4", "e", "--model", "m", "--decks-dir", "d", "--out", "o", "--cell", "standard:256:4:128:512"]
                .map(String::from),
        )
        .unwrap();
        let a = eval4_args(&o, &o.cells[0], Path::new("o/c")).unwrap();
        let at = |flag: &str| a[a.iter().position(|x| x == flag).unwrap() + 1].clone();
        assert_eq!(at("--threads"), "256");
        assert_eq!(at("--inference-servers"), "4");
        assert_eq!(at("--inference-batch"), "128");
        assert_eq!(at("--shape"), "constructed");
        assert_eq!(at("--decks-manifest"), "d/standard/manifest.colab.json");
    }

    #[test]
    fn proc_stat_and_smi_lines_parse() {
        assert_eq!(cpu_jiffies("cpu  100 0 50 800 50 0 0 0 0 0\ncpu0 1 1 1 1"), Some((150, 1000)));
        assert_eq!(parse_smi("37, 20480\n"), Some((37.0, 20480.0)));
        assert_eq!(parse_smi("n/a"), None);
    }

    #[test]
    fn metrics_come_from_eval_json() {
        let eval = json!({"elapsed_secs": 100.0, "games": 50, "net_answers": 5000,
            "inference_batch": {"rows": 12000, "calls": 2000, "call_seconds": 80.0}});
        let gpu = GpuSamples { util: vec![40.0, 60.0], mem_mib: vec![1000.0, 3000.0] };
        let m = metrics(&eval, 101.0, 4800, 100.0, 4, &gpu);
        assert_eq!(m["answers_per_s"], 50.0);
        assert_eq!(m["mean_batch_rows"], 6.0);
        assert_eq!(m["engine_cpu_secs_per_game"], 0.96);
        assert_eq!(m["cpu_busy_pct"], 12.0);
        assert_eq!(m["gpu"]["util_mean"], 50.0);
        assert_eq!(m["gpu"]["mem_mib_max"], 3000.0);
    }

    #[test]
    fn a_finished_cell_is_not_run_again() {
        let dir = tempfile::tempdir().unwrap();
        let p = dir.path().join("cells.jsonl");
        fs::write(&p, "{\"cell\":{\"id\":\"standard-t1-s1-b32-d4\"}}\n").unwrap();
        assert!(done_cells(&p).contains("standard-t1-s1-b32-d4"));
        assert!(done_cells(&dir.path().join("none")).is_empty());
    }
}
