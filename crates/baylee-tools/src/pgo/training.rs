//! `cargo tools pgo baylee-train`: the trained AI's training binaries, `eval4`
//! and `convert4`, built from a profile of the work an on-policy iteration
//! gives them (`baylee_pgo::TrainingPlan`, `docs/trained-ai.md` §"A
//! profile-guided build"). Not the client's scenes ([`super::train`]).
//!
//! The workload is fixed and needs no GPU. Two collections as `league4 plan`
//! writes them, one in self-play and one against `sharp`: two seats, raw FP32
//! policy, two thinking steps, temperature 0.7, the constructed decks of the
//! repository manifest's train split, no baseline game, the net on the CPU
//! (`BAYLEE_EP=cpu`). Then one `convert4` over both, as the iteration's
//! conversion. The model is the caller's: no test model is in the repository.
//!
//! The proof plays the first deals of the same collections with the plain and
//! the profiled `eval4`, one thread each, and has both `convert4` convert the
//! plain records. Every file the two write must be byte-equal, but for what is
//! a measurement of time ([`TIMED`]). One thread, because more workers write
//! `games.jsonl` in the order their games end. When the two differ, the plain
//! binary plays again, and the failure says whether it repeats itself.

use std::{
    collections::BTreeSet,
    ffi::{OsStr, OsString},
    fs,
    path::{Path, PathBuf},
    process::Command,
    time::{Duration, Instant},
};

use anyhow::{Context as _, Result, bail, ensure};
use baylee_pgo::{Instrumented, TrainingBinary, TrainingBuild};
use serde_json::{Value, json};
use sha2::{Digest as _, Sha256};

/// The decks, as the repository holds them; their train split.
const MANIFEST: &str = "data/decks/manifest.v4.json";

/// What `--record-out` and `--out` of one collection are, under its directory.
const RECORDS: &str = "records";
const SUMMARY: &str = "eval.json";

/// The record beside the profiled binaries of a finished build.
pub(super) const RECORD: &str = "pgo-training.json";

/// One collection of the workload: its opponent and its seeds, distinct per
/// collection as `league4` requires of an iteration's runs.
struct Collection {
    name: &'static str,
    opponent: [&'static str; 2],
    first_seed: u64,
    policy_seed: u64,
}

const COLLECTIONS: [Collection; 2] = [
    Collection {
        name: "self-play",
        opponent: ["--opponent-role", "self-play"],
        first_seed: 10_000,
        policy_seed: 31_431,
    },
    Collection {
        name: "sharp",
        opponent: ["--against", "sharp"],
        first_seed: 20_000,
        policy_seed: 31_432,
    },
];

/// How much of the workload a run plays, and on how many threads.
#[derive(Clone, Copy, Debug)]
struct Size {
    /// Deals of each collection.
    deals: u64,
    /// `--threads` of both programs; `0` is every core.
    threads: usize,
}

/// The training: every core, enough games for every kind of question.
const TRAINING: Size = Size {
    deals: 12,
    threads: 0,
};

/// The proof: one thread, so that the files come out in one order.
const PROOF: Size = Size {
    deals: 2,
    threads: 1,
};

/// What a run writes that measures time, by file name, as JSON pointers: left
/// out when the two builds' outputs are held to each other.
const TIMED: [(&str, &[&str]); 3] = [
    ("eval.json", &["/elapsed_secs", "/latency_ms"]),
    ("meta.json", &["/elapsed_secs"]),
    // The SHA-256 of `meta.json`, whose time is above.
    ("collection.json", &["/dataset_files/meta.json"]),
];

/// What `cargo tools pgo baylee-train` is asked.
#[derive(Debug, PartialEq, Eq)]
pub(super) struct Args<'a> {
    /// The export the collections play (`MODEL/model.onnx.json`).
    pub model: &'a str,
    /// `--catalog-superset` or `--catalog-drift`, passed on to `eval4`.
    pub catalog: Option<&'a str>,
}

pub(super) fn args<'a>(args: &[&'a str]) -> Result<Args<'a>> {
    let mut model = None;
    let mut catalog = None;
    let mut args = args.iter().copied();
    while let Some(arg) = args.next() {
        match arg {
            "--model" if model.is_none() => {
                model = Some(args.next().context("--model names a model directory")?);
            }
            "--catalog-superset" | "--catalog-drift" if catalog.is_none() => catalog = Some(arg),
            other => bail!("cargo tools pgo baylee-train: unexpected {other:?}"),
        }
    }
    Ok(Args {
        model: model.context("cargo tools pgo baylee-train --model <export directory>")?,
        catalog,
    })
}

/// The export the workload plays, read before anything is built.
#[derive(Debug)]
struct Model {
    dir: PathBuf,
    /// `convert4 --encoder-version`: the learner's encoder.
    encoder_version: u64,
    metadata_sha256: String,
}

/// The files of `names` that `dir` lacks, each by its path, or `None`.
fn missing<'a>(dir: &Path, names: impl IntoIterator<Item = &'a str>) -> Option<String> {
    let missing: Vec<String> = names
        .into_iter()
        .map(|name| dir.join(name))
        .filter(|path| !path.is_file())
        .map(|path| path.display().to_string())
        .collect();
    (!missing.is_empty()).then(|| missing.join(", "))
}

/// The files `eval4` opens beside `model.onnx.json` whatever its graphs:
/// the default graph, and the card catalog the export was trained on, which
/// models 3 and 5 bind (every model of Encoders 7 to 10).
const MODEL_FILES: [&str; 2] = ["model.onnx", "card_structure.json"];

/// Reads the export and refuses one `eval4` could not open: `eval4` opens
/// `model.onnx.json`, the [`MODEL_FILES`] and every depth graph the metadata
/// lists.
fn model(dir: &Path) -> Result<Model> {
    let dir = fs::canonicalize(dir).with_context(|| format!("the model {}", dir.display()))?;
    let path = dir.join("model.onnx.json");
    if !path.is_file() {
        let missing = missing(&dir, std::iter::once("model.onnx.json").chain(MODEL_FILES))
            .unwrap_or_default();
        bail!(
            "eval4 opens the model's metadata, its graph, its card structure and every depth \
             graph the metadata lists, and these are missing: {missing}"
        );
    }
    let bytes = fs::read(&path).with_context(|| format!("reading {}", path.display()))?;
    let meta: Value =
        serde_json::from_slice(&bytes).with_context(|| format!("reading {}", path.display()))?;
    let encoder_version = meta["encoder_version"]
        .as_u64()
        .with_context(|| format!("{} names no encoder_version", path.display()))?;
    ensure!(
        (7..=10).contains(&encoder_version),
        "convert4 converts Encoders 7 to 10, and {} reads Encoder {encoder_version}",
        dir.display()
    );
    let checkpoint = meta["source_checkpoint_sha256"].as_str().unwrap_or("");
    ensure!(
        checkpoint.len() == 64
            && checkpoint
                .bytes()
                .all(|byte| byte.is_ascii_digit() || (b'a'..=b'f').contains(&byte)),
        "an on-policy collection names the checkpoint its model was exported from, and {} has \
         no source_checkpoint_sha256",
        path.display()
    );
    let graphs = meta["graphs"]
        .as_object()
        .filter(|graphs| !graphs.is_empty())
        .with_context(|| format!("{} lists no depth graphs (\"graphs\")", path.display()))?;
    ensure!(
        graphs.contains_key("0") && graphs.contains_key("2"),
        "the collections observe on depth 0 and think two steps, and {} lists depths {:?}",
        path.display(),
        graphs.keys().collect::<Vec<_>>()
    );
    let mut needed = MODEL_FILES.to_vec();
    for (depth, name) in graphs {
        let name = name
            .as_str()
            .filter(|name| Path::new(name).file_name() == Some(OsStr::new(name)))
            .with_context(|| {
                format!(
                    "{} names the depth {depth} graph {name}, which is not a file beside it",
                    path.display()
                )
            })?;
        needed.push(name);
    }
    if let Some(missing) = missing(&dir, needed) {
        bail!(
            "eval4 opens model.onnx, card_structure.json and every depth graph {} lists, and \
             these are missing: {missing}",
            path.display()
        );
    }
    Ok(Model {
        dir,
        encoder_version,
        metadata_sha256: sha256(&bytes),
    })
}

/// The fixed workload and its proof.
pub(super) struct Workload {
    root: PathBuf,
    manifest: PathBuf,
    model: Model,
    catalog: Option<String>,
}

/// How long the proof's runs took, plain and profiled: one thread, the same
/// games, read for what the profile gains, not held to anything.
#[derive(Debug)]
pub(super) struct Proof {
    eval4: [Duration; 2],
    convert4: [Duration; 2],
}

impl Workload {
    /// Reads the model and finds the decks, so that neither stops the run
    /// after the first long build.
    pub(super) fn new(root: &Path, args: &Args<'_>) -> Result<Self> {
        let root = fs::canonicalize(root).with_context(|| format!("{}", root.display()))?;
        let manifest = root.join(MANIFEST);
        ensure!(
            manifest.is_file(),
            "{} is missing: the workload's decks",
            manifest.display()
        );
        Ok(Self {
            model: model(Path::new(args.model))?,
            catalog: args.catalog.map(str::to_owned),
            manifest,
            root,
        })
    }

    /// One collection, as `league4 plan` writes it, into `dir`.
    fn eval4_args(&self, collection: &Collection, size: Size, dir: &Path) -> Vec<OsString> {
        let mut args: Vec<OsString> = vec!["--model".into(), self.model.dir.clone().into()];
        args.extend(
            [
                "--collection-purpose",
                "on-policy-training",
                "--raw-policy",
                "--temperature",
                "0.7",
                "--thinking-steps",
                "2",
                "--precision",
                "float32",
                "--seats",
                "2",
                "--shape",
                "constructed",
                "--generated",
                "0",
            ]
            .map(OsString::from),
        );
        args.extend(["--decks-manifest".into(), self.manifest.clone().into()]);
        args.extend(["--deck-split", "train", "--no-baseline"].map(OsString::from));
        args.extend(collection.opponent.map(OsString::from));
        args.extend(self.catalog.iter().map(OsString::from));
        args.extend(
            [
                "--deals".to_owned(),
                size.deals.to_string(),
                "--threads".to_owned(),
                size.threads.to_string(),
                "--inference-batch".to_owned(),
                "0".to_owned(),
                "--first-seed".to_owned(),
                collection.first_seed.to_string(),
                "--policy-seed".to_owned(),
                collection.policy_seed.to_string(),
            ]
            .map(OsString::from),
        );
        args.extend([
            "--record-out".into(),
            dir.join(RECORDS).into(),
            "--out".into(),
            dir.join(SUMMARY).into(),
        ]);
        args
    }

    /// The iteration's conversion of `runs` into `out`, as `league4 plan`
    /// writes it.
    fn convert4_args(&self, runs: &[PathBuf], size: Size, out: &Path) -> Vec<OsString> {
        let runs: Vec<String> = runs.iter().map(|run| run.display().to_string()).collect();
        vec![
            "--encoder-version".into(),
            self.model.encoder_version.to_string().into(),
            "--runs".into(),
            runs.join(",").into(),
            "--train-manifest".into(),
            self.manifest.clone().into(),
            "--out".into(),
            out.into(),
            "--include-passive-obs".into(),
            "--val-every".into(),
            "0".into(),
            "--threads".into(),
            size.threads.to_string().into(),
        ]
    }

    /// Runs one program in the checkout, the net on the CPU, its counts where
    /// `counts` says, and answers how long it took.
    fn run(&self, program: &Path, args: &[OsString], counts: Option<&Path>) -> Result<Duration> {
        let mut command = Command::new(program);
        command
            .args(args)
            .current_dir(&self.root)
            .env("BAYLEE_EP", "cpu");
        match counts {
            Some(counts) => command.env("LLVM_PROFILE_FILE", counts),
            None => command.env_remove("LLVM_PROFILE_FILE"),
        };
        let started = Instant::now();
        let status = command
            .status()
            .with_context(|| format!("starting {}", program.display()))?;
        ensure!(status.success(), "{} exited {status}", program.display());
        Ok(started.elapsed())
    }

    /// Plays every collection with `eval4` into `dir/<collection>`, and
    /// answers their record directories and the time it took.
    fn play(
        &self,
        eval4: &Path,
        dir: &Path,
        size: Size,
        counts: Option<&Path>,
    ) -> Result<(Vec<PathBuf>, Duration)> {
        let mut runs = Vec::new();
        let mut took = Duration::ZERO;
        for collection in &COLLECTIONS {
            let out = dir.join(collection.name);
            fresh(&out)?;
            fs::create_dir_all(&out)?;
            took += self.run(eval4, &self.eval4_args(collection, size, &out), counts)?;
            runs.push(out.join(RECORDS));
        }
        Ok((runs, took))
    }

    /// Converts `runs` with `convert4` into `out`, which it makes itself.
    fn convert(
        &self,
        convert4: &Path,
        runs: &[PathBuf],
        out: &Path,
        size: Size,
        counts: Option<&Path>,
    ) -> Result<Duration> {
        fresh(out)?;
        self.run(convert4, &self.convert4_args(runs, size, out), counts)
    }

    /// The training: the workload on the instrumented binaries, under `dir`.
    pub(super) fn train(&self, instrumented: &Instrumented<'_>, dir: &Path) -> Result<()> {
        let eval4 = TrainingBinary::Eval4;
        let convert4 = TrainingBinary::Convert4;
        let (runs, _) = self.play(
            &instrumented.binary(eval4),
            dir,
            TRAINING,
            Some(&instrumented.counts(eval4)),
        )?;
        self.convert(
            &instrumented.binary(convert4),
            &runs,
            &dir.join("dataset"),
            TRAINING,
            Some(&instrumented.counts(convert4)),
        )?;
        Ok(())
    }

    /// Holds the profiled binaries in `profiled` to the plain ones in `plain`,
    /// their runs under `dir`.
    pub(super) fn prove(&self, plain: &Path, profiled: &Path, dir: &Path) -> Result<Proof> {
        let eval4 = |binaries: &Path| binaries.join(binary_name(TrainingBinary::Eval4));
        let convert4 = |binaries: &Path| binaries.join(binary_name(TrainingBinary::Convert4));
        let (plain_dir, profiled_dir) = (dir.join("plain"), dir.join("profiled"));

        let (runs, plain_eval4) = self.play(&eval4(plain), &plain_dir, PROOF, None)?;
        let (_, profiled_eval4) = self.play(&eval4(profiled), &profiled_dir, PROOF, None)?;
        for collection in &COLLECTIONS {
            let games = plain_dir
                .join(collection.name)
                .join(RECORDS)
                .join("games.jsonl");
            require_games(&games, PROOF.deals)?;
            let held = same_tree(
                &plain_dir.join(collection.name),
                &profiled_dir.join(collection.name),
            );
            if let Err(why) = held {
                let again = dir.join("plain-again");
                self.play(&eval4(plain), &again, PROOF, None)?;
                let repeats = same_tree(
                    &plain_dir.join(collection.name),
                    &again.join(collection.name),
                );
                return Err(refusal("eval4", &why, repeats.err().as_ref()));
            }
        }

        // Both convert the same records: the plain eval4's.
        let plain_dataset = plain_dir.join("dataset");
        let plain_convert4 = self.convert(&convert4(plain), &runs, &plain_dataset, PROOF, None)?;
        let profiled_convert4 = self.convert(
            &convert4(profiled),
            &runs,
            &profiled_dir.join("dataset"),
            PROOF,
            None,
        )?;
        require_converted(
            &plain_dataset,
            PROOF.deals * u64::try_from(COLLECTIONS.len())?,
        )?;
        if let Err(why) = same_tree(&plain_dataset, &profiled_dir.join("dataset")) {
            let again = dir.join("plain-again/dataset");
            self.convert(&convert4(plain), &runs, &again, PROOF, None)?;
            let repeats = same_tree(&plain_dataset, &again);
            return Err(refusal("convert4", &why, repeats.err().as_ref()));
        }
        Ok(Proof {
            eval4: [plain_eval4, profiled_eval4],
            convert4: [plain_convert4, profiled_convert4],
        })
    }
}

/// Why the proof refused, with what the plain binary's second run showed.
fn refusal(binary: &str, why: &anyhow::Error, repeats: Option<&anyhow::Error>) -> anyhow::Error {
    match repeats {
        None => anyhow::anyhow!(
            "the profiled {binary} does not do what the plain one does, which repeats itself: \
             {why:#}"
        ),
        Some(again) => anyhow::anyhow!(
            "the plain {binary} does not repeat itself ({again:#}), so this workload proves \
             nothing about the profiled one: {why:#}"
        ),
    }
}

fn binary_name(binary: TrainingBinary) -> String {
    format!("{}{}", binary.name(), std::env::consts::EXE_SUFFIX)
}

/// Removes what an earlier run left at `path`: both programs refuse an
/// output directory with something in it.
fn fresh(path: &Path) -> Result<()> {
    match fs::remove_dir_all(path) {
        Ok(()) => Ok(()),
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => Ok(()),
        Err(error) => Err(error).with_context(|| format!("clearing {}", path.display())),
    }
}

/// Two runs that played nothing are equal too: the proof requires every game.
fn require_games(games: &Path, deals: u64) -> Result<()> {
    let text = fs::read_to_string(games).with_context(|| format!("{}", games.display()))?;
    let played = text.lines().filter(|line| !line.trim().is_empty()).count();
    ensure!(
        u64::try_from(played) == Ok(deals),
        "{} holds {played} games of the {deals} planned",
        games.display()
    );
    Ok(())
}

/// Likewise for a conversion.
fn require_converted(dataset: &Path, games: u64) -> Result<()> {
    let path = dataset.join("meta.json");
    let meta: Value = serde_json::from_slice(&fs::read(&path)?)
        .with_context(|| format!("reading {}", path.display()))?;
    let converted = meta["games_converted"].as_u64().unwrap_or(0);
    ensure!(
        converted == games,
        "{} converted {converted} games of the {games} played",
        dataset.display()
    );
    Ok(())
}

/// Every file under `root`, relative to it.
fn files(root: &Path) -> Result<BTreeSet<PathBuf>> {
    let mut found = BTreeSet::new();
    let mut pending = vec![root.to_owned()];
    while let Some(dir) = pending.pop() {
        for entry in fs::read_dir(&dir).with_context(|| format!("reading {}", dir.display()))? {
            let entry = entry?;
            let path = entry.path();
            if entry.file_type()?.is_dir() {
                pending.push(path);
            } else {
                found.insert(path.strip_prefix(root)?.to_owned());
            }
        }
    }
    Ok(found)
}

/// Requires the files under `left` and `right` to be the same files with the
/// same bytes, but for what [`TIMED`] names.
fn same_tree(left: &Path, right: &Path) -> Result<()> {
    let (on_left, on_right) = (files(left)?, files(right)?);
    if let Some(alone) = on_left.symmetric_difference(&on_right).next() {
        bail!(
            "{} is written by one build and not the other",
            alone.display()
        );
    }
    ensure!(!on_left.is_empty(), "{} holds nothing", left.display());
    for file in &on_left {
        same_file(
            file,
            &fs::read(left.join(file))?,
            &fs::read(right.join(file))?,
        )?;
    }
    Ok(())
}

fn same_file(file: &Path, left: &[u8], right: &[u8]) -> Result<()> {
    if left == right {
        return Ok(());
    }
    let name = file
        .file_name()
        .and_then(|name| name.to_str())
        .unwrap_or("");
    let timed = TIMED.iter().find(|(timed, _)| *timed == name);
    let (left, right) = match timed {
        Some((_, pointers)) => {
            let untimed = |bytes: &[u8]| -> Result<Vec<u8>> {
                let mut value: Value = serde_json::from_slice(bytes)
                    .with_context(|| format!("reading {}", file.display()))?;
                for pointer in *pointers {
                    remove(&mut value, pointer);
                }
                Ok(serde_json::to_vec_pretty(&value)?)
            };
            (untimed(left)?, untimed(right)?)
        }
        None => (left.to_vec(), right.to_vec()),
    };
    if left == right {
        return Ok(());
    }
    bail!(
        "{} differs, from {}",
        file.display(),
        first_difference(&left, &right)
    )
}

/// Takes what a JSON pointer names out of `value`.
fn remove(value: &mut Value, pointer: &str) {
    let Some((parent, key)) = pointer.rsplit_once('/') else {
        return;
    };
    if let Some(object) = value.pointer_mut(parent).and_then(Value::as_object_mut) {
        object.remove(key);
    }
}

/// Where two contents part: a line of text, a byte of anything else.
fn first_difference(left: &[u8], right: &[u8]) -> String {
    if let (Ok(left), Ok(right)) = (std::str::from_utf8(left), std::str::from_utf8(right)) {
        let at = left
            .lines()
            .zip(right.lines())
            .position(|(a, b)| a != b)
            .unwrap_or_else(|| left.lines().count().min(right.lines().count()));
        return format!("line {}", at + 1);
    }
    let at = left
        .iter()
        .zip(right)
        .position(|(a, b)| a != b)
        .unwrap_or_else(|| left.len().min(right.len()));
    format!("byte {at}")
}

fn sha256(bytes: &[u8]) -> String {
    use std::fmt::Write as _;
    Sha256::digest(bytes)
        .iter()
        .fold(String::with_capacity(64), |mut hex, byte| {
            let _ = write!(hex, "{byte:02x}");
            hex
        })
}

/// The commit the tree is: `SOURCE-COMMIT` where a tree without history
/// carries one, else git's word, else `unknown`. Nothing here needs git.
fn source_commit(root: &Path) -> String {
    if let Ok(text) = fs::read_to_string(root.join("SOURCE-COMMIT"))
        && !text.trim().is_empty()
    {
        return text.trim().to_owned();
    }
    Command::new("git")
        .args(["rev-parse", "HEAD"])
        .current_dir(root)
        .output()
        .ok()
        .filter(|output| output.status.success())
        .map(|output| String::from_utf8_lossy(&output.stdout).trim().to_owned())
        .filter(|commit| !commit.is_empty())
        .unwrap_or_else(|| "unknown".to_owned())
}

/// Prints the compiler's figures and the proof's times.
pub(super) fn report(built: &TrainingBuild, proof: &Proof) {
    for figures in &built.coverage {
        println!(
            "{}: {} functions recorded, {} without counts in its profiled build",
            figures.binary.name(),
            figures.functions,
            figures.unmatched
        );
    }
    for (binary, [plain, profiled]) in [("eval4", proof.eval4), ("convert4", proof.convert4)] {
        println!(
            "{binary}, the proof's games on one thread: plain {:.1} s, profiled {:.1} s",
            plain.as_secs_f64(),
            profiled.as_secs_f64()
        );
    }
}

/// Writes [`RECORD`] beside the profiled binaries: what they were built from
/// and on, and what the proof measured. Only a build that passed has one.
pub(super) fn record(
    workload: &Workload,
    built: &TrainingBuild,
    proof: &Proof,
    rustc: &str,
) -> Result<()> {
    let profile =
        fs::read(&built.profile).with_context(|| format!("reading {}", built.profile.display()))?;
    let binaries: serde_json::Map<String, Value> = built
        .coverage
        .iter()
        .map(|figures| {
            (
                figures.binary.name().to_owned(),
                json!({
                    "selection": figures.binary.cargo_args(),
                    "functions": figures.functions,
                    "unmatched": figures.unmatched,
                }),
            )
        })
        .collect();
    let seconds = |[plain, profiled]: [Duration; 2]| json!({"plain": plain.as_secs_f64(), "profiled": profiled.as_secs_f64()});
    let record = json!({
        "source_commit": source_commit(&workload.root),
        "rustc": rustc,
        "profile": built.profile,
        "profile_sha256": sha256(&profile),
        "binaries": binaries,
        "workload": {
            "model": workload.model.dir,
            "model_metadata_sha256": workload.model.metadata_sha256,
            "encoder_version": workload.model.encoder_version,
            "catalog": workload.catalog,
            "manifest": MANIFEST,
            "collections": COLLECTIONS.iter().map(|collection| json!({
                "name": collection.name,
                "opponent": collection.opponent,
                "first_seed": collection.first_seed,
                "policy_seed": collection.policy_seed,
            })).collect::<Vec<_>>(),
            "training_deals": TRAINING.deals,
            "proof_deals": PROOF.deals,
        },
        "proof_seconds": {"eval4": seconds(proof.eval4), "convert4": seconds(proof.convert4)},
    });
    let path = built.binaries.join(RECORD);
    fs::write(&path, serde_json::to_vec_pretty(&record)?)
        .with_context(|| format!("writing {}", path.display()))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn workload(root: &Path) -> Workload {
        Workload {
            root: root.to_owned(),
            manifest: root.join(MANIFEST),
            model: Model {
                dir: PathBuf::from("/models/r7"),
                encoder_version: 10,
                metadata_sha256: "m".repeat(64),
            },
            catalog: None,
        }
    }

    fn strings(args: &[OsString]) -> Vec<String> {
        args.iter()
            .map(|arg| arg.to_string_lossy().into_owned())
            .collect()
    }

    fn after<'a>(args: &'a [String], flag: &str) -> Option<&'a str> {
        let at = args.iter().position(|arg| arg == flag)?;
        args.get(at + 1).map(String::as_str)
    }

    #[test]
    fn the_command_names_a_model_and_at_most_one_catalog_rule() {
        let parsed = |args: &[&'static str]| super::args(args).map_err(|why| why.to_string());
        assert_eq!(
            parsed(&["--model", "/m"]),
            Ok(Args {
                model: "/m",
                catalog: None
            })
        );
        assert_eq!(
            parsed(&["--catalog-drift", "--model", "/m"]),
            Ok(Args {
                model: "/m",
                catalog: Some("--catalog-drift")
            })
        );
        for wrong in [
            &[][..],
            &["--model"],
            &["--model", "/a", "--model", "/b"],
            &["--model", "/m", "--catalog-superset", "--catalog-drift"],
            &["--model", "/m", "--threads", "4"],
        ] {
            assert!(parsed(wrong).is_err(), "{wrong:?}");
        }
    }

    /// The collections are `league4`'s, on the constructed train decks, and
    /// differ only in their opponent and seeds.
    #[test]
    fn every_collection_is_an_on_policy_one_on_constructed_train_decks() {
        let root = Path::new("/tree");
        let chosen = workload(root);
        let mut seeds = BTreeSet::new();
        for collection in &COLLECTIONS {
            let args = strings(&chosen.eval4_args(collection, PROOF, Path::new("/runs/c")));
            for (flag, value) in [
                ("--model", "/models/r7"),
                ("--collection-purpose", "on-policy-training"),
                ("--temperature", "0.7"),
                ("--thinking-steps", "2"),
                ("--precision", "float32"),
                ("--seats", "2"),
                ("--shape", "constructed"),
                ("--generated", "0"),
                ("--decks-manifest", "/tree/data/decks/manifest.v4.json"),
                ("--deck-split", "train"),
                ("--deals", "2"),
                ("--threads", "1"),
                ("--inference-batch", "0"),
                ("--record-out", "/runs/c/records"),
                ("--out", "/runs/c/eval.json"),
            ] {
                assert_eq!(after(&args, flag), Some(value), "{flag}: {args:?}");
            }
            for switch in ["--raw-policy", "--no-baseline"] {
                assert!(args.iter().any(|arg| arg == switch), "{switch}");
            }
            assert!(!args.iter().any(|arg| arg.starts_with("--catalog")));
            assert!(seeds.insert(collection.first_seed));
            assert!(seeds.insert(collection.policy_seed));
        }
        let opponents: Vec<_> = COLLECTIONS
            .iter()
            .map(|collection| collection.opponent)
            .collect();
        assert_eq!(
            opponents,
            [["--opponent-role", "self-play"], ["--against", "sharp"]]
        );
        let training = strings(&chosen.eval4_args(&COLLECTIONS[0], TRAINING, Path::new("/r")));
        assert_eq!(after(&training, "--threads"), Some("0"));
        assert_eq!(after(&training, "--deals"), Some("12"));
    }

    #[test]
    fn a_catalog_rule_reaches_every_collection() {
        let mut chosen = workload(Path::new("/tree"));
        chosen.catalog = Some("--catalog-superset".to_owned());
        for collection in &COLLECTIONS {
            let args = strings(&chosen.eval4_args(collection, TRAINING, Path::new("/r")));
            assert!(args.iter().any(|arg| arg == "--catalog-superset"));
        }
    }

    #[test]
    fn the_conversion_reads_every_collection_with_the_learners_encoder() {
        let chosen = workload(Path::new("/tree"));
        let runs = [
            PathBuf::from("/w/self-play/records"),
            PathBuf::from("/w/sharp/records"),
        ];
        let args = strings(&chosen.convert4_args(&runs, PROOF, Path::new("/w/dataset")));
        assert_eq!(after(&args, "--encoder-version"), Some("10"));
        assert_eq!(
            after(&args, "--runs"),
            Some("/w/self-play/records,/w/sharp/records")
        );
        assert_eq!(
            after(&args, "--train-manifest"),
            Some("/tree/data/decks/manifest.v4.json")
        );
        assert_eq!(after(&args, "--out"), Some("/w/dataset"));
        assert_eq!(after(&args, "--val-every"), Some("0"));
        assert_eq!(after(&args, "--threads"), Some("1"));
        assert!(args.iter().any(|arg| arg == "--include-passive-obs"));
    }

    /// The graphs an export of `export_onnx4.py` writes beside `model.onnx`.
    const GRAPHS: [&str; 5] = [
        "model.k0.onnx",
        "model.k1.onnx",
        "model.k2.onnx",
        "model.k4.onnx",
        "model.k8.onnx",
    ];

    fn graphs() -> Value {
        json!({"0": "model.k0.onnx", "1": "model.k1.onnx", "2": "model.k2.onnx",
            "4": "model.k4.onnx", "8": "model.k8.onnx"})
    }

    /// Every file an export of `export_onnx4.py` writes beside its metadata.
    fn every() -> Vec<&'static str> {
        MODEL_FILES.into_iter().chain(GRAPHS).collect()
    }

    /// An export of `files` beside its metadata, `meta` when there is one.
    fn export(dir: &Path, meta: Option<&Value>, files: &[&str]) {
        fs::create_dir_all(dir).unwrap();
        if let Some(meta) = meta {
            fs::write(dir.join("model.onnx.json"), meta.to_string()).unwrap();
        }
        for name in files {
            fs::write(dir.join(name), b"graph").unwrap();
        }
    }

    /// What would stop the collections or the conversion stops the command
    /// before it builds anything.
    #[test]
    fn a_model_is_read_before_anything_is_built() {
        let dir = tempfile::tempdir().unwrap();
        let complete = every();
        let good = json!({"encoder_version": 10, "source_checkpoint_sha256": "a".repeat(64),
            "graphs": graphs()});
        export(&dir.path().join("good"), Some(&good), &complete);
        let read = model(&dir.path().join("good")).unwrap();
        assert_eq!(read.encoder_version, 10);
        assert_eq!(read.metadata_sha256.len(), 64);

        let refused = |name: &str, meta: Option<&Value>, files: &[&str]| {
            let at = dir.path().join(name);
            export(&at, meta, files);
            model(&at).unwrap_err().to_string()
        };
        let old = json!({"encoder_version": 6, "source_checkpoint_sha256": "a".repeat(64),
            "graphs": graphs()});
        assert!(refused("old", Some(&old), &complete).contains("Encoders 7 to 10"));
        let orphan = json!({"encoder_version": 7, "graphs": graphs()});
        assert!(refused("orphan", Some(&orphan), &complete).contains("source_checkpoint_sha256"));
        let upper = json!({"encoder_version": 7, "source_checkpoint_sha256": "A".repeat(64),
            "graphs": graphs()});
        assert!(refused("upper", Some(&upper), &complete).contains("source_checkpoint_sha256"));
        assert!(model(&dir.path().join("absent")).is_err());
    }

    /// `eval4` opens the metadata, `model.onnx`, `card_structure.json` and
    /// every depth graph the metadata lists; the refusal names each file
    /// that is missing.
    #[test]
    fn a_model_without_every_file_eval4_opens_is_refused_by_name() {
        let dir = tempfile::tempdir().unwrap();
        let meta = json!({"encoder_version": 10, "source_checkpoint_sha256": "a".repeat(64),
            "graphs": graphs()});
        let refused = |name: &str, meta: Option<&Value>, files: &[&str]| {
            let at = dir.path().join(name);
            export(&at, meta, files);
            model(&at).unwrap_err().to_string()
        };
        // The paths a refusal names as missing: exactly those of `files`.
        let lacking = |name: &str, meta: Option<&Value>, files: &[&str], absent: &[&str]| {
            let why = refused(name, meta, files);
            let at = fs::canonicalize(dir.path().join(name)).unwrap();
            let named: BTreeSet<&str> = why
                .split_once("these are missing: ")
                .unwrap_or_else(|| panic!("{why}"))
                .1
                .split(", ")
                .collect();
            let absent: Vec<String> = absent
                .iter()
                .map(|file| at.join(file).display().to_string())
                .collect();
            assert_eq!(
                named,
                absent.iter().map(String::as_str).collect::<BTreeSet<_>>(),
                "{why}"
            );
        };

        // The Colab run: the K2 graph alone.
        lacking(
            "k2-only",
            Some(&meta),
            &["model.k2.onnx"],
            &[
                "model.onnx",
                "card_structure.json",
                "model.k0.onnx",
                "model.k1.onnx",
                "model.k4.onnx",
                "model.k8.onnx",
            ],
        );
        // Every depth graph and the card structure, but no model.onnx.
        let all_but = |name: &str| -> Vec<&'static str> {
            every().into_iter().filter(|file| *file != name).collect()
        };
        lacking(
            "no-default",
            Some(&meta),
            &all_but("model.onnx"),
            &["model.onnx"],
        );
        // Every graph, but no card structure for the rule catalog.
        lacking(
            "no-structure",
            Some(&meta),
            &all_but("card_structure.json"),
            &["card_structure.json"],
        );
        // No metadata: it, and model.onnx and card_structure.json if they
        // are missing too. The graphs it would list are unknown.
        lacking(
            "no-metadata",
            None,
            &[],
            &["model.onnx.json", "model.onnx", "card_structure.json"],
        );
        lacking(
            "metadata-only-missing",
            None,
            &every(),
            &["model.onnx.json"],
        );

        // A manifest that lists no graphs, or not those the workload plays.
        let complete = every();
        let unlisted = json!({"encoder_version": 10, "source_checkpoint_sha256": "a".repeat(64)});
        let why = refused("unlisted", Some(&unlisted), &complete);
        assert!(why.contains("lists no depth graphs"), "{why}");
        let mut shallow = meta.clone();
        shallow["graphs"] = json!({"0": "model.k0.onnx", "1": "model.k1.onnx"});
        let why = refused("shallow", Some(&shallow), &complete);
        assert!(why.contains("think two steps"), "{why}");
        let mut outside = meta.clone();
        outside["graphs"]["4"] = json!("../model.k4.onnx");
        let why = refused("outside", Some(&outside), &complete);
        assert!(why.contains("depth 4 graph"), "{why}");
    }

    fn tree(root: &Path, files: &[(&str, &[u8])]) {
        for (name, bytes) in files {
            let path = root.join(name);
            fs::create_dir_all(path.parent().unwrap()).unwrap();
            fs::write(path, bytes).unwrap();
        }
    }

    fn summary(net_wins: u64, elapsed: f64, p50: f64) -> Vec<u8> {
        serde_json::to_vec_pretty(&json!({
            "deals": 2, "net_wins": net_wins, "elapsed_secs": elapsed,
            "latency_ms": {"mean": p50, "p50": p50}, "model": "/models/r7",
        }))
        .unwrap()
    }

    /// The proof: every file byte for byte, timings aside, and a failure
    /// names the file and where it parts.
    #[test]
    fn outputs_are_held_byte_for_byte_but_for_timings() {
        let dir = tempfile::tempdir().unwrap();
        let (left, right) = (dir.path().join("plain"), dir.path().join("profiled"));
        let games: &[u8] = b"{\"game\":\"eval4-00000\"}\n{\"game\":\"eval4-00001\"}\n";
        let shard: &[u8] = &[0x1f, 0x8b, 8, 0, 1, 2, 3];
        let collection = |meta_sha: &str| {
            serde_json::to_vec(&json!({"dataset_files": {
                "meta.json": meta_sha, "train/p0.bin": "same"}}))
            .unwrap()
        };
        tree(
            &left,
            &[
                ("records/games.jsonl", games),
                ("records/w00-0000.jsonl.gz", shard),
                ("eval.json", &summary(1, 12.5, 3.0)),
                (
                    "dataset/meta.json",
                    br#"{"games_converted":4,"elapsed_secs":1.5}"#,
                ),
                ("dataset/collection.json", &collection("aaa")),
            ],
        );
        tree(
            &right,
            &[
                ("records/games.jsonl", games),
                ("records/w00-0000.jsonl.gz", shard),
                ("eval.json", &summary(1, 9.25, 2.0)),
                (
                    "dataset/meta.json",
                    br#"{"games_converted":4,"elapsed_secs":1.0}"#,
                ),
                ("dataset/collection.json", &collection("bbb")),
            ],
        );
        same_tree(&left, &right).unwrap();

        let differs = |name: &str, bytes: &[u8]| {
            tree(&right, &[(name, bytes)]);
            let why = same_tree(&left, &right).unwrap_err().to_string();
            tree(
                &right,
                &[(name, &fs::read(left.join(name)).unwrap() as &[u8])],
            );
            why
        };
        let why = differs("eval.json", &summary(2, 12.5, 3.0));
        assert!(why.contains("eval.json differs"), "{why}");
        let why = differs(
            "records/games.jsonl",
            b"{\"game\":\"eval4-00000\"}\n{\"game\":\"eval4-00002\"}\n",
        );
        assert!(why.contains("games.jsonl differs, from line 2"), "{why}");
        let why = differs("records/w00-0000.jsonl.gz", &[0x1f, 0x8b, 8, 0, 1, 9, 3]);
        assert!(why.contains("from byte 5"), "{why}");
        let why = differs(
            "dataset/meta.json",
            br#"{"games_converted":3,"elapsed_secs":1.5}"#,
        );
        assert!(why.contains("meta.json differs"), "{why}");
        let other = serde_json::to_vec(&json!({"dataset_files": {
            "meta.json": "aaa", "train/p0.bin": "other"}}))
        .unwrap();
        let why = differs("dataset/collection.json", &other);
        assert!(why.contains("collection.json differs"), "{why}");

        tree(&right, &[("records/w01-0000.jsonl.gz", shard)]);
        let why = same_tree(&left, &right).unwrap_err().to_string();
        assert!(
            why.contains("w01-0000.jsonl.gz is written by one build"),
            "{why}"
        );
    }

    #[test]
    fn two_runs_that_wrote_nothing_prove_nothing() {
        let dir = tempfile::tempdir().unwrap();
        let (left, right) = (dir.path().join("a"), dir.path().join("b"));
        fs::create_dir_all(&left).unwrap();
        fs::create_dir_all(&right).unwrap();
        assert!(same_tree(&left, &right).is_err());

        let games = dir.path().join("games.jsonl");
        fs::write(&games, "{}\n").unwrap();
        assert!(require_games(&games, 2).is_err());
        fs::write(&games, "{}\n{}\n").unwrap();
        require_games(&games, 2).unwrap();

        fs::write(left.join("meta.json"), r#"{"games_converted":3}"#).unwrap();
        assert!(require_converted(&left, 4).is_err());
        fs::write(left.join("meta.json"), r#"{"games_converted":4}"#).unwrap();
        require_converted(&left, 4).unwrap();
    }

    #[test]
    fn a_refusal_says_whether_the_plain_binary_repeats_itself() {
        let why = anyhow::anyhow!("games.jsonl differs, from line 2");
        let profiled = refusal("eval4", &why, None).to_string();
        assert!(
            profiled.contains("the profiled eval4 does not"),
            "{profiled}"
        );
        let again = anyhow::anyhow!("games.jsonl differs, from line 1");
        let plain = refusal("eval4", &why, Some(&again)).to_string();
        assert!(
            plain.contains("the plain eval4 does not repeat itself"),
            "{plain}"
        );
    }

    /// A tree without history carries its commit in `SOURCE-COMMIT`.
    #[test]
    fn a_tree_without_history_names_its_commit() {
        let dir = tempfile::tempdir().unwrap();
        fs::write(dir.path().join("SOURCE-COMMIT"), "15a44f0a92\n").unwrap();
        assert_eq!(source_commit(dir.path()), "15a44f0a92");
    }
}
