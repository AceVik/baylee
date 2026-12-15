//! Runs the A2 re-census (`mana_census4`, v3 labels) over the sets of a job
//! spec, one census process per set, a few at a time, and can be killed and
//! started again: a set whose directory holds `DONE` is skipped, any other
//! one is cleared and run again from its first game. When a stage is whole it
//! writes `MANIFEST.sha256` (`sha256sum` format) over every file of the stage.
//!
//! ```text
//! mana_a2_run --spec A2-JOBS.json --stage a      # the gate sets first
//! mana_a2_run --spec A2-JOBS.json --stage h3     # then the harvest
//! mana_a2_run --spec A2-JOBS.json --stage a --dry-run
//! ```
//!
//! The spec, as JSON: `census` (the `mana_census4` binary), `net`, `out_root`,
//! `parallel` (census processes at once), `threads_per_job`, `census_args`
//! (after the fixed `--runs --threads --net --split-out --out`), `env`, and
//! `stages`: each `name`, `root` (the directory of the game sets) and `sets`
//! (names, or `"*"` for every set under `root`, sorted), `slice_games` (jobs of
//! this many games each, for a finer resume).
use std::collections::BTreeMap;
use std::fmt::Write as _;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::sync::atomic::{AtomicUsize, Ordering};

use anyhow::{Context as _, bail};
use clap::Parser;
use serde::Deserialize;
use sha2::{Digest as _, Sha256};

#[derive(Deserialize)]
struct Spec {
    census: PathBuf,
    net: PathBuf,
    out_root: PathBuf,
    parallel: usize,
    threads_per_job: usize,
    census_args: Vec<String>,
    #[serde(default)]
    env: BTreeMap<String, String>,
    stages: Vec<Stage>,
}

#[derive(Deserialize)]
struct Stage {
    name: String,
    root: PathBuf,
    sets: serde_json::Value,
    /// Cuts each set into jobs of this many games (resumable in smaller pieces).
    #[serde(default)]
    slice_games: Option<usize>,
}

#[derive(Parser)]
struct Args {
    #[arg(long)]
    spec: PathBuf,
    /// The stage to run (its `name`).
    #[arg(long)]
    stage: String,
    /// Lists the sets and what each would do, runs nothing.
    #[arg(long)]
    dry_run: bool,
}

fn sets_of(stage: &Stage) -> anyhow::Result<Vec<String>> {
    if let Some(list) = stage.sets.as_array() {
        return Ok(list
            .iter()
            .filter_map(|s| s.as_str().map(str::to_owned))
            .collect());
    }
    if stage.sets.as_str() != Some("*") {
        bail!("`sets` is a list of names or \"*\"");
    }
    let mut names = Vec::new();
    for child in std::fs::read_dir(&stage.root).with_context(|| stage.root.display().to_string())? {
        let path = child?.path();
        if path.join("games.jsonl").is_file()
            && let Some(name) = path.file_name()
        {
            names.push(name.to_string_lossy().into_owned());
        }
    }
    names.sort();
    Ok(names)
}

/// Every file under `dir`, relative, sorted.
fn files(dir: &Path) -> anyhow::Result<Vec<PathBuf>> {
    fn walk(root: &Path, at: &Path, into: &mut Vec<PathBuf>) -> anyhow::Result<()> {
        for child in std::fs::read_dir(at)? {
            let path = child?.path();
            if path.is_dir() {
                walk(root, &path, into)?;
            } else {
                into.push(path.strip_prefix(root)?.to_path_buf());
            }
        }
        Ok(())
    }
    let mut out = Vec::new();
    walk(dir, dir, &mut out)?;
    out.sort();
    Ok(out)
}

fn sha256(path: &Path) -> anyhow::Result<String> {
    let mut file = std::fs::File::open(path).with_context(|| path.display().to_string())?;
    let mut hash = Sha256::new();
    let mut buffer = vec![0_u8; 1 << 20];
    loop {
        let read = std::io::Read::read(&mut file, &mut buffer)?;
        if read == 0 {
            break;
        }
        hash.update(&buffer[..read]);
    }
    Ok(hash.finalize().iter().fold(String::new(), |mut s, b| {
        let _ = write!(s, "{b:02x}");
        s
    }))
}

/// One unit of work: a set, or a run of `slice_games` consecutive games of it.
struct Job {
    set: String,
    /// `(first game, games)`; none: the whole set.
    slice: Option<(usize, usize)>,
    name: String,
}

fn jobs_of(stage: &Stage, sets: &[String]) -> anyhow::Result<Vec<Job>> {
    let mut jobs = Vec::new();
    for set in sets {
        let Some(size) = stage.slice_games.filter(|&size| size > 0) else {
            jobs.push(Job {
                set: set.clone(),
                slice: None,
                name: set.clone(),
            });
            continue;
        };
        let text = std::fs::read_to_string(stage.root.join(set).join("games.jsonl"))?;
        let games = text.lines().filter(|line| !line.is_empty()).count();
        for (n, first) in (0..games).step_by(size).enumerate() {
            jobs.push(Job {
                set: set.clone(),
                slice: Some((first, size.min(games - first))),
                name: format!("{set}/s{n:03}"),
            });
        }
    }
    Ok(jobs)
}

/// The directory the census reads for `job`. A slice is a directory of its own
/// *named like the set* (the census names a run after its directory, and the
/// held-out decks are a hash of that name, so a slice splits as the whole set
/// would) with the slice's lines of `games.jsonl` and the set's `records`.
fn runs_dir(spec: &Spec, stage: &Stage, job: &Job) -> anyhow::Result<PathBuf> {
    let whole = stage.root.join(&job.set);
    let Some((first, games)) = job.slice else {
        return Ok(whole);
    };
    let dir = spec
        .out_root
        .join("_slices")
        .join(&stage.name)
        .join(&job.name)
        .join(&job.set);
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir)?;
    let text = std::fs::read_to_string(whole.join("games.jsonl"))?;
    let mut index = String::new();
    for line in text
        .lines()
        .filter(|line| !line.is_empty())
        .skip(first)
        .take(games)
    {
        index.push_str(line);
        index.push('\n');
    }
    std::fs::write(dir.join("games.jsonl"), index)?;
    std::os::unix::fs::symlink(
        std::fs::canonicalize(whole.join("records"))?,
        dir.join("records"),
    )?;
    Ok(dir)
}

/// One job: the census over its games into `out`, then `DONE`. The
/// slice index and its link live under `_slices/`, outside the output.
fn run_job(spec: &Spec, stage: &Stage, job: &Job, out: &Path) -> anyhow::Result<()> {
    let set = job.name.as_str();
    if out.join("DONE").is_file() {
        println!("{set}: done before, skipped");
        return Ok(());
    }
    if out.exists() {
        std::fs::remove_dir_all(out)?;
    }
    std::fs::create_dir_all(out)?;
    let runs = runs_dir(spec, stage, job)?;
    let log = std::fs::File::create(out.join("census.log"))?;
    println!("{set}: started");
    let status = Command::new(&spec.census)
        .arg("--runs")
        .arg(&runs)
        .args(["--threads", &spec.threads_per_job.to_string()])
        .arg("--net")
        .arg(&spec.net)
        .arg("--split-out")
        .arg(out.join("split"))
        .args(&spec.census_args)
        .arg("--out")
        .arg(out.join("report.json"))
        .envs(&spec.env)
        .stdout(Stdio::null())
        .stderr(log)
        .status()
        .context("the census does not start")?;
    if !status.success() {
        bail!("{set}: census exited with {status}");
    }
    let names = files(out)?;
    std::fs::write(out.join("DONE"), format!("{} files\n", names.len()))?;
    println!("{set}: done, {} files", names.len());
    Ok(())
}

fn main() -> anyhow::Result<()> {
    let args = Args::parse();
    let spec: Spec = serde_json::from_slice(&std::fs::read(&args.spec)?).context("the spec")?;
    let stage = spec
        .stages
        .iter()
        .find(|stage| stage.name == args.stage)
        .with_context(|| format!("no stage {}", args.stage))?;
    let sets = sets_of(stage)?;
    let jobs = jobs_of(stage, &sets)?;
    let stage_out = spec.out_root.join(&stage.name);
    if args.dry_run {
        for job in &jobs {
            let set = &job.name;
            let done = stage_out.join(set).join("DONE").is_file();
            println!("{set}: {}", if done { "done" } else { "to run" });
        }
        println!(
            "{} jobs of {} sets, {} at once, {} threads each",
            jobs.len(),
            sets.len(),
            spec.parallel,
            spec.threads_per_job
        );
        return Ok(());
    }
    let next = AtomicUsize::new(0);
    let failed = std::sync::Mutex::new(Vec::new());
    std::thread::scope(|scope| {
        for _ in 0..spec.parallel.max(1) {
            scope.spawn(|| {
                loop {
                    let at = next.fetch_add(1, Ordering::SeqCst);
                    let Some(job) = jobs.get(at) else {
                        return;
                    };
                    if let Err(error) = run_job(&spec, stage, job, &stage_out.join(&job.name)) {
                        eprintln!("{error:#}");
                        failed
                            .lock()
                            .unwrap_or_else(std::sync::PoisonError::into_inner)
                            .push(job.name.clone());
                    }
                }
            });
        }
    });
    let failed = failed
        .into_inner()
        .unwrap_or_else(std::sync::PoisonError::into_inner);
    if !failed.is_empty() {
        bail!(
            "{} jobs failed (run again to resume): {failed:?}",
            failed.len()
        );
    }
    let mut manifest = String::new();
    for name in files(&stage_out)? {
        if name.file_name().is_some_and(|n| n == "MANIFEST.sha256") {
            continue;
        }
        writeln!(
            manifest,
            "{}  {}",
            sha256(&stage_out.join(&name))?,
            name.display()
        )?;
    }
    std::fs::write(stage_out.join("MANIFEST.sha256"), manifest)?;
    println!(
        "stage {}: {} jobs, manifest written",
        stage.name,
        jobs.len()
    );
    Ok(())
}
