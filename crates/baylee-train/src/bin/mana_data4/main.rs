//! The Mana-AI's data and nets, handled outside the trainer (`MANA-AI-PLAN`):
//!
//! - `layout` prints the row layout the trainer reads;
//! - `check` verifies shards against their headers and counts what they hold;
//! - `eval` judges a `BMN1` net on shards: how often the payment it picks is
//!   a dominated one, beside the planner and the plain cheapest-first rule;
//! - `parity` compares a net's scores with the ones the trainer computed for
//!   the same rows, bit for bit;
//! - `harvest` plays house self-play, labels it and copies the shards away;
//! - `relay` carries shards on to a remote while a harvest runs.
//!
//! ```text
//! mana_data4 harvest --root ~/mana/data --batch b-hl2:highlander:2:50000:201 \
//!     --remote gdrive:Baylee/AI/mana/data
//! mana_data4 eval --net mana-net.bmn --shards ~/mana/data/shards/test-gate
//! ```
// The nets and the planner look cards up, so this program holds the pool.
use baylee_cards_pool as _;

use std::fmt::Write as _;
use std::path::{Path, PathBuf};
use std::process::Command;

mod leakage;
mod overlap;
mod v2;

use anyhow::{Context as _, bail, ensure};
use baylee_mana_net::Net;
use baylee_mana_net::shape::{
    CANDIDATE_BYTES, CANDIDATES, CLASSES, FLAG_DOMINATED, FLAG_FRONT, FLAG_PLANNER, FLAG_PRESENT,
    LABEL_FLAGS, LABEL_PRICED, LABEL_TAPS, OFFSETS, ROW_BYTES,
};
use baylee_train::mana4;
use clap::{Parser, Subcommand};
use rayon::prelude::*;
use serde_json::{Value, json};
use sha2::{Digest as _, Sha256};

#[derive(Parser)]
#[command(about = "Shards and nets of the Mana-AI: layout, check, eval, parity, harvest")]
struct Args {
    #[command(subcommand)]
    command: Do,
}

#[derive(Subcommand)]
enum Do {
    /// Print the row layout as JSON.
    Layout {
        /// The layout of `mana4-shard-v2` (the labeler's now) instead of v1's.
        #[arg(long)]
        v2: bool,
    },
    /// Verify `mana4-shard-v2` shards (header, SHA-256, every row's labels against its
    /// own walk fields) and, with a `BMN2` net, judge it (G1) and time it.
    Check2 {
        /// A `BMN2` weights file.
        #[arg(long)]
        net: Option<PathBuf>,
        /// Rows the net is timed on, one pick at a time.
        #[arg(long, default_value_t = 20_000)]
        latency: usize,
        /// Directories of shards.
        #[arg(required = true)]
        shards: Vec<PathBuf>,
    },
    /// Verify shards against their headers and count what they hold.
    Check {
        /// Directories of shards, searched to any depth.
        #[arg(required = true)]
        shards: Vec<PathBuf>,
    },
    /// Judge a net on shards, each directory on its own.
    Eval {
        /// A `BMN1` weights file; without it only the planner and the plain
        /// rule are judged.
        #[arg(long)]
        net: Option<PathBuf>,
        /// Directories of shards.
        #[arg(long, required = true, num_args = 1..)]
        shards: Vec<PathBuf>,
    },
    /// Judge a net on a run's catalogue: the situations where the planner's
    /// own payment is dominated, by what the better payment keeps.
    Catalogue {
        /// A `BMN1` weights file.
        #[arg(long)]
        net: PathBuf,
        /// One run's directory: its shards and its `catalogue.jsonl`.
        #[arg(long)]
        shards: PathBuf,
        /// Cases the net gets wrong that are listed in words.
        #[arg(long, default_value_t = 20)]
        list: usize,
    },
    /// Compare a net's scores with the trainer's for the same rows.
    Parity {
        #[arg(long)]
        net: PathBuf,
        /// Rows, as in a shard.
        #[arg(long)]
        rows: PathBuf,
        /// The trainer's scores: one little-endian `i32` per candidate slot.
        #[arg(long)]
        scores: PathBuf,
    },
    /// Carry shards and reports on to a remote, again and again: from
    /// another machine's harvest root by rsync, where one is named, and
    /// from the local roots to an rclone remote. Files still being written
    /// (younger than two minutes) wait for the next pass.
    Relay {
        /// An rsync source of a harvest root, e.g. `host:mana/data`; its
        /// `shards/` and `reports/` are pulled into the first `--root`.
        #[arg(long)]
        from: Option<String>,
        /// Local directories that hold `shards/` and `reports/`.
        #[arg(long, required = true, num_args = 1..)]
        root: Vec<PathBuf>,
        /// The rclone remote directory they are copied under.
        #[arg(long)]
        remote: String,
        /// A program run before every copy, e.g. one that renews the
        /// remote's token.
        #[arg(long)]
        refresh: Option<PathBuf>,
        /// Seconds between passes.
        #[arg(long, default_value_t = 900)]
        every: u64,
        /// Passes before it ends.
        #[arg(long, default_value_t = 200)]
        passes: u64,
        /// After each pass, run `finish` for the sets with these prefixes.
        #[arg(long, num_args = 1..)]
        finish: Vec<String>,
        /// The rclone remote of the Mana tree (`.../mana`) whose
        /// `data.sha256` `finish` extends; needed with `--finish`.
        #[arg(long)]
        sums_remote: Option<String>,
    },
    /// Check finished sets against the remote and append their files to its
    /// `data.sha256` (existing lines are never changed; running it again
    /// adds nothing).
    Finish {
        /// Local harvest root (`shards/`, `reports/`).
        #[arg(long)]
        root: PathBuf,
        /// The rclone remote directory of the Mana tree, e.g.
        /// `gdrive:Baylee/AI/mana`; the sets live under `data/` there.
        #[arg(long)]
        remote: String,
        /// Set-name prefixes, e.g. `d-` `e-`.
        #[arg(long, required = true, num_args = 1..)]
        prefix: Vec<String>,
        /// Also bring the sets of these prefixes that are only on the remote
        /// (written there by another machine) into the root first.
        #[arg(long, num_args = 0..)]
        pull: Vec<String>,
    },
    /// Play, label and copy away one batch after the other.
    Harvest {
        /// Where `games/`, `shards/` and `reports/` are kept.
        #[arg(long)]
        root: PathBuf,
        /// `name:shape:seats:games:deck-seed`, e.g. `b-cmd4:commander:4:3000:204`.
        #[arg(long, required = true, num_args = 1..)]
        batch: Vec<String>,
        /// The round to begin with (set names and deck seeds carry the round),
        /// so two machines can share one family of sets.
        #[arg(long, default_value_t = 0)]
        first_round: u64,
        /// Times the batches are played, each round with deck seeds of its
        /// own (`deck-seed + 1000 · round`) and `-rNN` after the name. Small
        /// batches in many rounds lose little when a self-play run aborts.
        #[arg(long, default_value_t = 1)]
        rounds: u64,
        /// Decks generated for a batch.
        #[arg(long, default_value_t = 600)]
        decks: usize,
        /// Worker threads of both tools.
        #[arg(long, default_value_t = 8)]
        threads: usize,
        /// Play only the held-out decks, for a test set.
        #[arg(long)]
        held_out_decks: bool,
        /// An rclone remote directory the shards and reports are copied
        /// under; none without it.
        #[arg(long)]
        remote: Option<String>,
        /// Remove a batch's games once its shards are written.
        #[arg(long)]
        drop_games: bool,
        /// A deck manifest whose `--deck-split` decks are played besides the
        /// generated ones (`data/decks/manifest.v4.json`).
        #[arg(long)]
        manifest: Option<PathBuf>,
        /// The manifest's split to play; never `all`.
        #[arg(long, default_value = "train")]
        deck_split: String,
        /// Directories of runs (each a `run.json`) whose decks are never
        /// seated: no deck of them, identical or near, is played. Checked
        /// before play by `selfplay` and again from the games written.
        #[arg(long, num_args = 1.., required = true)]
        exclude_decks_of: Vec<PathBuf>,
        /// Skip batches already done (a report and shards) and clear the
        /// remains of one that was cut off.
        #[arg(long)]
        resume: bool,
        /// Start no batch that would end after this Unix time (estimated
        /// from the longest batch of its name so far).
        #[arg(long)]
        stop_at: Option<u64>,
        /// End a running tool at this Unix time; its batch is lost.
        #[arg(long)]
        kill_at: Option<u64>,
        /// Seconds assumed for a batch not yet timed.
        #[arg(long, default_value_t = 1800)]
        assume_secs: u64,
        /// Use the cores nobody else is using at the start of each batch
        /// (`--threads` is the most), by a three-second look at `/proc/stat`.
        #[arg(long)]
        auto_threads: bool,
        /// Leave this many cores alone with `--auto-threads`.
        #[arg(long, default_value_t = 0)]
        spare: usize,
    },
    /// Whether two shard directories hold the same rows, whatever their
    /// order (threads decide it): what a build change must not change.
    SameRows { a: PathBuf, b: PathBuf },
    /// How much of validation/gate games seat a deck that a training set
    /// also seated (identical, or `NEAR` of the distinct cards): read-only.
    Leak {
        /// Run directories (`run.json` and `games.jsonl`) of the sets judged.
        #[arg(long, required = true, num_args = 1..)]
        val: Vec<PathBuf>,
        /// Run directories (`run.json`) of the training sets; decks flagged
        /// `held_out` in them were never played and are left out.
        #[arg(long, required = true, num_args = 1..)]
        train: Vec<PathBuf>,
    },
    /// Which decks of `--train` runs sit in the `--gate` or `--val` runs
    /// (identical, or `NEAR` of the distinct cards), with an exclusion list.
    /// Read-only on shards. Runs with a `games.jsonl` are judged by what
    /// they seated; others by every deck a training run may seat.
    Leakage {
        /// Runs whose decks are the reference (gate: `run.json` each).
        #[arg(long, required = true, num_args = 1..)]
        gate: Vec<PathBuf>,
        /// A second reference group (held-out sets).
        #[arg(long, required = true, num_args = 1..)]
        val: Vec<PathBuf>,
        /// Runs judged.
        #[arg(long, required = true, num_args = 1..)]
        train: Vec<PathBuf>,
        /// `<set>/catalogue.jsonl` is read from here, where it exists.
        #[arg(long)]
        shards: Option<PathBuf>,
        #[arg(long)]
        out_json: PathBuf,
        #[arg(long)]
        out_exclude: PathBuf,
    },
    /// P6: whether decks of the held-out half of judged sets (`name=run dir:first games`) also
    /// sit in the training half of harvest 3 (its `reports/*.decks.json`). Read-only.
    Overlap {
        #[arg(long, required = true, num_args = 1..)]
        val: Vec<String>,
        #[arg(long)]
        reports: PathBuf,
        #[arg(long, default_value_t = 15)]
        val_percent: u64,
        #[arg(long)]
        out: PathBuf,
    },
    /// Tally the decks of harvested sets from their `<set>.decks.json`.
    Decks {
        /// The `reports/` directory.
        #[arg(long)]
        reports: PathBuf,
        /// Only sets whose name starts with this, e.g. `d-`.
        #[arg(long, default_value = "")]
        prefix: String,
    },
}

/// Every `shard-*.bin` under `directory`, in order.
fn shard_files(directory: &Path) -> anyhow::Result<Vec<PathBuf>> {
    let mut found = Vec::new();
    let mut open = vec![directory.to_path_buf()];
    while let Some(next) = open.pop() {
        for entry in std::fs::read_dir(&next).with_context(|| next.display().to_string())? {
            let path = entry?.path();
            if path.is_dir() {
                open.push(path);
            } else if path.extension().is_some_and(|ext| ext == "bin")
                && path
                    .file_name()
                    .is_some_and(|name| name.to_string_lossy().starts_with("shard-"))
            {
                found.push(path);
            }
        }
    }
    found.sort();
    ensure!(!found.is_empty(), "{}: no shards", directory.display());
    Ok(found)
}

/// A shard's rows, checked against its header.
fn rows_of(shard: &Path) -> anyhow::Result<Vec<u8>> {
    let bytes = std::fs::read(shard)?;
    let header: Value = serde_json::from_slice(&std::fs::read(shard.with_extension("json"))?)?;
    ensure!(
        header["layout"]["format"] == mana4::v1::FORMAT
            && header["layout"]["row_bytes"] == ROW_BYTES,
        "{}: not {} rows",
        shard.display(),
        mana4::v1::FORMAT
    );
    ensure!(
        header["rows"].as_u64() == Some((bytes.len() / ROW_BYTES) as u64)
            && bytes.len().is_multiple_of(ROW_BYTES),
        "{}: not the rows its header names",
        shard.display()
    );
    let mut sha = String::with_capacity(64);
    for byte in Sha256::digest(&bytes) {
        write!(sha, "{byte:02x}").expect("write to String");
    }
    ensure!(
        header["sha256"] == sha.as_str(),
        "{}: SHA-256 differs from its header",
        shard.display()
    );
    Ok(bytes)
}

/// What one directory's rows hold, and how a net picks among them.
#[derive(Default)]
struct Tally {
    rows: u64,
    /// Rows with a dominated payment among their candidates: the ones a pick
    /// can get wrong.
    open: u64,
    candidates: u64,
    full: u64,
    /// Rows none of whose candidates is on the front: a broken label.
    frontless: u64,
    planner_dominated: u64,
    cheapest_dominated: u64,
    /// The same two counts when a tie for the pick is broken the worst way:
    /// what the slot order, which puts the front first, cannot have helped.
    cheapest_dominated_worst_tie: u64,
    net_dominated_worst_tie: u64,
    net_dominated: u64,
    net_is_planner: u64,
}

impl Tally {
    fn add(&mut self, other: &Self) {
        self.rows += other.rows;
        self.open += other.open;
        self.candidates += other.candidates;
        self.full += other.full;
        self.frontless += other.frontless;
        self.planner_dominated += other.planner_dominated;
        self.cheapest_dominated += other.cheapest_dominated;
        self.cheapest_dominated_worst_tie += other.cheapest_dominated_worst_tie;
        self.net_dominated_worst_tie += other.net_dominated_worst_tie;
        self.net_dominated += other.net_dominated;
        self.net_is_planner += other.net_is_planner;
    }

    fn row(&mut self, row: &[u8], net: Option<&Net>) {
        let slots: Vec<&[u8]> = row[OFFSETS[3]..]
            .as_chunks::<CANDIDATE_BYTES>()
            .0
            .iter()
            .map(|bytes| &bytes[CLASSES..])
            .collect();
        let flags = |slot: usize| slots[slot][LABEL_FLAGS];
        let present: Vec<usize> = (0..CANDIDATES)
            .filter(|&slot| flags(slot) & FLAG_PRESENT != 0)
            .collect();
        self.rows += 1;
        self.candidates += present.len() as u64;
        self.full += u64::from(present.len() == CANDIDATES);
        self.frontless += u64::from(!present.iter().any(|&slot| flags(slot) & FLAG_FRONT != 0));
        if !present
            .iter()
            .any(|&slot| flags(slot) & FLAG_DOMINATED != 0)
        {
            return;
        }
        self.open += 1;
        let dominated = |slot: usize| u64::from(flags(slot) & FLAG_DOMINATED != 0);
        if let Some(&planner) = present
            .iter()
            .find(|&&slot| flags(slot) & FLAG_PLANNER != 0)
        {
            self.planner_dominated += dominated(planner);
        }
        // The plain rule: fewest priced taps, then fewest taps, the first of
        // equals.
        if let Some(&cheapest) = present
            .iter()
            .min_by_key(|&&slot| (slots[slot][LABEL_PRICED], slots[slot][LABEL_TAPS]))
        {
            self.cheapest_dominated += dominated(cheapest);
            let price = |slot: usize| (slots[slot][LABEL_PRICED], slots[slot][LABEL_TAPS]);
            self.cheapest_dominated_worst_tie += u64::from(
                present
                    .iter()
                    .any(|&slot| price(slot) == price(cheapest) && dominated(slot) == 1),
            );
        }
        if let Some((slot, wrong)) = net.and_then(|net| pick(net, row)) {
            self.net_dominated += u64::from(wrong);
            let scores = net.and_then(|net| net.row_scores(row)).unwrap_or_default();
            self.net_dominated_worst_tie += u64::from(
                present
                    .iter()
                    .any(|&at| scores[at] == scores[slot] && dominated(at) == 1),
            );
            self.net_is_planner += u64::from(flags(slot) & FLAG_PLANNER != 0);
        }
    }

    #[allow(clippy::cast_precision_loss, reason = "counts far below 2^52")]
    fn report(&self, with_net: bool) -> Value {
        let share = |count: u64| count as f64 / self.open.max(1) as f64;
        let mut out = json!({
            "rows": self.rows,
            "rows_with_a_dominated_payment": self.open,
            "candidates_per_row": self.candidates as f64 / self.rows.max(1) as f64,
            "rows_with_every_slot_taken": self.full,
            "rows_without_a_front": self.frontless,
            "planner_dominated": share(self.planner_dominated),
            "cheapest_dominated": share(self.cheapest_dominated),
            "cheapest_dominated_worst_tie": share(self.cheapest_dominated_worst_tie),
        });
        if with_net {
            out["net_dominated"] = json!(share(self.net_dominated));
            out["net_dominated_worst_tie"] = json!(share(self.net_dominated_worst_tie));
            out["net_picks_the_planners"] = json!(share(self.net_is_planner));
        }
        out
    }
}

fn tally(directory: &Path, net: Option<&Net>) -> anyhow::Result<Tally> {
    let mut total = Tally::default();
    for shard in shard_files(directory)? {
        let bytes = rows_of(&shard)?;
        let parts: Vec<Tally> = bytes
            .par_chunks(ROW_BYTES * 512)
            .map(|rows| {
                let mut part = Tally::default();
                for row in rows.as_chunks::<ROW_BYTES>().0 {
                    part.row(row, net);
                }
                part
            })
            .collect();
        for part in &parts {
            total.add(part);
        }
    }
    Ok(total)
}

fn read_net(path: &Path) -> anyhow::Result<Net> {
    Net::from_bytes(&std::fs::read(path)?)
        .map_err(|error| anyhow::anyhow!("{}: {error:?}", path.display()))
}

fn parity(net: &Path, rows: &Path, scores: &Path) -> anyhow::Result<()> {
    let net = read_net(net)?;
    let rows = std::fs::read(rows)?;
    let scores: Vec<i32> = std::fs::read(scores)?
        .as_chunks::<4>()
        .0
        .iter()
        .map(|&bytes| i32::from_le_bytes(bytes))
        .collect();
    ensure!(
        rows.len().is_multiple_of(ROW_BYTES) && scores.len() == rows.len() / ROW_BYTES * CANDIDATES,
        "rows and scores do not fit each other"
    );
    let mut compared = 0_u64;
    for (at, (row, theirs)) in rows
        .as_chunks::<ROW_BYTES>()
        .0
        .iter()
        .zip(scores.as_chunks::<CANDIDATES>().0)
        .enumerate()
    {
        let ours = net.row_scores(row).context("a row of another size")?;
        for (slot, (ours, theirs)) in ours.iter().zip(theirs).enumerate() {
            // The trainer scores empty slots too; only real candidates count.
            if let Some(ours) = ours {
                ensure!(
                    ours == theirs,
                    "row {at} candidate {slot}: {ours} here, {theirs} in the trainer"
                );
                compared += 1;
            }
        }
    }
    println!(
        "{}",
        json!({"rows": rows.len() / ROW_BYTES, "scores_equal": compared})
    );
    Ok(())
}

/// The slot a net picks in `row`, and whether that payment is dominated.
fn pick(net: &Net, row: &[u8]) -> Option<(usize, bool)> {
    let scores = net.row_scores(row)?;
    let (slot, _) = scores
        .iter()
        .enumerate()
        .filter_map(|(slot, score)| score.map(|score| (slot, score)))
        .reduce(|best, next| if next.1 > best.1 { next } else { best })?;
    let flags = row[OFFSETS[3] + slot * CANDIDATE_BYTES + CLASSES + LABEL_FLAGS];
    Some((slot, flags & FLAG_DOMINATED != 0))
}

fn catalogue(net: &Net, directory: &Path, list: usize) -> anyhow::Result<()> {
    let mut rows = Vec::new();
    for shard in shard_files(directory)? {
        rows.extend(rows_of(&shard)?);
    }
    let rows = rows.as_chunks::<ROW_BYTES>().0;
    let text = std::fs::read_to_string(directory.join("catalogue.jsonl"))?;
    let mut parts: std::collections::BTreeMap<String, (u64, u64)> =
        std::collections::BTreeMap::new();
    let (mut cases, mut wrong, mut unwritten) = (0_u64, 0_u64, 0_u64);
    let mut listed = Vec::new();
    for line in text.lines() {
        let case: Value = serde_json::from_str(line)?;
        let Some(row) = case["row"]
            .as_u64()
            .and_then(|row| rows.get(usize::try_from(row).ok()?))
        else {
            unwritten += 1;
            continue;
        };
        let (_, dominated) = pick(net, row).context("a row without candidates")?;
        cases += 1;
        wrong += u64::from(dominated);
        for part in case["parts"].as_array().into_iter().flatten() {
            let tally = parts
                .entry(part.as_str().unwrap_or("?").to_owned())
                .or_default();
            tally.0 += 1;
            tally.1 += u64::from(dominated);
        }
        if dominated && listed.len() < list {
            listed.push(case);
        }
    }
    let parts: serde_json::Map<String, Value> = parts
        .into_iter()
        .map(|(part, (cases, wrong))| (part, json!({"cases": cases, "net_dominated": wrong})))
        .collect();
    println!(
        "{}",
        serde_json::to_string_pretty(&json!({
            "cases": cases, "net_dominated": wrong, "cases_without_a_row": unwritten,
            "by_what_the_better_payment_keeps": parts, "net_dominated_cases": listed,
        }))?
    );
    Ok(())
}

/// Runs `program` to its end; an error when it fails.
fn run(program: &Path, arguments: &[String]) -> anyhow::Result<()> {
    eprintln!("[harvest] {} {}", program.display(), arguments.join(" "));
    let status = Command::new(program)
        .args(arguments)
        .stdout(std::process::Stdio::null())
        .status()
        .with_context(|| program.display().to_string())?;
    ensure!(
        status.success(),
        "{} ended with {status}",
        program.display()
    );
    Ok(())
}

fn relay(
    from: Option<&str>,
    roots: &[PathBuf],
    remote: &str,
    refresh: Option<&Path>,
) -> anyhow::Result<()> {
    let text = |path: &Path| path.display().to_string();
    if let Some(from) = from {
        for part in ["shards", "reports"] {
            std::fs::create_dir_all(roots[0].join(part))?;
            run(
                Path::new("rsync"),
                &[
                    "-a".into(),
                    format!("{from}/{part}/"),
                    format!("{}/", text(&roots[0].join(part))),
                ],
            )?;
        }
    }
    if let Some(refresh) = refresh {
        run(refresh, &[])?;
    }
    for root in roots {
        for part in ["shards", "reports"] {
            if root.join(part).is_dir() {
                run(
                    Path::new("rclone"),
                    &[
                        "copy".into(),
                        "--min-age".into(),
                        "2m".into(),
                        text(&root.join(part)),
                        format!("{remote}/{part}"),
                    ],
                )?;
            }
        }
    }
    Ok(())
}

/// What a harvest takes beyond the plain batches.
struct Extras {
    manifest: Option<PathBuf>,
    deck_split: String,
    exclude_decks_of: Vec<PathBuf>,
    resume: bool,
    stop_at: Option<u64>,
    kill_at: Option<u64>,
    assume_secs: u64,
    auto_threads: bool,
    spare: usize,
}

fn unix_now() -> u64 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map_or(0, |d| d.as_secs())
}

/// Like [`run`], but the program is ended at the Unix time `kill_at`.
fn run_until(program: &Path, arguments: &[String], kill_at: Option<u64>) -> anyhow::Result<()> {
    eprintln!("[harvest] {} {}", program.display(), arguments.join(" "));
    let mut child = Command::new(program)
        .args(arguments)
        .stdout(std::process::Stdio::null())
        .spawn()
        .with_context(|| program.display().to_string())?;
    loop {
        if let Some(status) = child.try_wait()? {
            ensure!(
                status.success(),
                "{} ended with {status}",
                program.display()
            );
            return Ok(());
        }
        if kill_at.is_some_and(|at| unix_now() >= at) {
            child.kill()?;
            child.wait()?;
            bail!("{} ended at the deadline", program.display());
        }
        std::thread::sleep(std::time::Duration::from_secs(2));
    }
}

/// Busy and total jiffies of `/proc/stat`.
fn cpu_jiffies() -> anyhow::Result<(u64, u64)> {
    let text = std::fs::read_to_string("/proc/stat")?;
    let line = text.lines().next().context("empty /proc/stat")?;
    let fields: Vec<u64> = line
        .split_whitespace()
        .skip(1)
        .filter_map(|f| f.parse().ok())
        .collect();
    ensure!(fields.len() >= 5, "short /proc/stat");
    let idle = fields[3] + fields[4];
    Ok((fields.iter().sum::<u64>() - idle, fields.iter().sum()))
}

/// The cores nobody is using now, at least two, at most `most`.
fn free_threads(most: usize, spare: usize) -> usize {
    let cores = std::thread::available_parallelism().map_or(1, std::num::NonZeroUsize::get);
    let busy = (|| -> anyhow::Result<f64> {
        let (b0, t0) = cpu_jiffies()?;
        std::thread::sleep(std::time::Duration::from_secs(3));
        let (b1, t1) = cpu_jiffies()?;
        #[allow(clippy::cast_precision_loss, reason = "jiffy counts")]
        Ok((b1 - b0) as f64 / (t1 - t0).max(1) as f64 * cores as f64)
    })()
    .unwrap_or(0.0);
    #[allow(
        clippy::cast_possible_truncation,
        clippy::cast_sign_loss,
        reason = "a core count"
    )]
    let free = (cores as f64 - busy).round().max(0.0) as usize;
    free.saturating_sub(spare).clamp(2, most.max(2))
}

/// Played decks of one batch, read from its `run.json` and `games.jsonl`:
/// key, card list and whether it is generated.
fn played_decks(games_at: &Path) -> anyhow::Result<Vec<(String, Vec<u32>, bool)>> {
    let run: Value = serde_json::from_slice(&std::fs::read(games_at.join("run.json"))?)?;
    let mut known = std::collections::BTreeMap::new();
    for deck in run["decks"].as_array().into_iter().flatten() {
        let (Some(key), Some(cards)) = (deck["key"].as_str(), deck["cards"].as_array()) else {
            continue;
        };
        let mut cards: Vec<u32> = cards
            .iter()
            .filter_map(|c| u32::try_from(c.as_u64()?).ok())
            .collect();
        cards.sort_unstable();
        known.insert(
            key.to_owned(),
            (cards, deck["source"].as_str() == Some("generated")),
        );
    }
    let mut seated = std::collections::BTreeSet::new();
    let games = std::fs::read_to_string(games_at.join("games.jsonl"))?;
    for line in games.lines() {
        // A cut-off run may end in half a line; the labeller drops it too.
        let Ok(game) = serde_json::from_str::<Value>(line) else {
            continue;
        };
        for key in game["decks"].as_array().into_iter().flatten() {
            seated.insert(key.as_str().context("deck key")?.to_owned());
        }
    }
    seated
        .into_iter()
        .map(|key| {
            let (cards, generated) = known
                .get(&key)
                .with_context(|| format!("deck {key} is not in run.json"))?;
            Ok((key, cards.clone(), *generated))
        })
        .collect()
}

/// Checks a batch's seated decks against the excluded runs and writes
/// `<set>.decks.json` beside its report.
fn check_decks(
    name: &str,
    games_at: &Path,
    exclude: &baylee_train::decksplit::Excluded,
    out: &Path,
) -> anyhow::Result<()> {
    let seated = played_decks(games_at)?;
    let closest: Vec<(f64, bool)> = seated
        .par_iter()
        .map(|(_, cards, _)| exclude.closest(cards))
        .collect();
    let exact = closest.iter().filter(|c| c.1).count();
    let near = closest
        .iter()
        .filter(|c| c.0 >= baylee_train::decksplit::NEAR)
        .count();
    let worst = closest.iter().map(|c| c.0).fold(0.0_f64, f64::max);
    let generated = seated.iter().filter(|d| d.2).count();
    let report = json!({
        "set": name,
        "seated_decks": seated.len(),
        "generated": generated,
        "implemented": seated.len() - generated,
        "excluded_decks_compared": exclude.len(),
        "exact_matches": exact,
        "near_matches": near,
        "near_threshold": baylee_train::decksplit::NEAR,
        "closest_share": worst,
        "decks": seated.iter().map(|(key, cards, generated)| json!({
            "key": key, "generated": generated, "cards": cards,
        })).collect::<Vec<_>>(),
    });
    std::fs::write(out, serde_json::to_vec(&report)?)?;
    ensure!(
        exact == 0 && near == 0,
        "{name}: {exact} identical and {near} near decks of an excluded run were seated"
    );
    Ok(())
}

fn decks_tally(reports: &Path, prefix: &str) -> anyhow::Result<()> {
    use std::collections::{BTreeMap, BTreeSet};
    // Per format (the set name's middle part): distinct decks by card list.
    let mut formats: BTreeMap<String, (BTreeSet<Vec<u32>>, BTreeSet<Vec<u32>>, usize, f64, usize)> =
        BTreeMap::new();
    for entry in std::fs::read_dir(reports)? {
        let path = entry?.path();
        let file = path
            .file_name()
            .and_then(|n| n.to_str())
            .unwrap_or_default()
            .to_owned();
        let Some(set) = file.strip_suffix(".decks.json") else {
            continue;
        };
        if !set.starts_with(prefix) {
            continue;
        }
        let report: Value = serde_json::from_slice(&std::fs::read(&path)?)?;
        let format = set.split('-').nth(1).unwrap_or("?").to_owned();
        let at = formats.entry(format).or_default();
        for deck in report["decks"].as_array().into_iter().flatten() {
            let cards: Vec<u32> = deck["cards"]
                .as_array()
                .into_iter()
                .flatten()
                .filter_map(|c| u32::try_from(c.as_u64()?).ok())
                .collect();
            if deck["generated"].as_bool() == Some(true) {
                at.0.insert(cards);
            } else {
                at.1.insert(cards);
            }
        }
        at.2 += 1;
        at.3 = at.3.max(report["closest_share"].as_f64().unwrap_or(0.0));
        at.4 += usize::try_from(
            report["exact_matches"].as_u64().unwrap_or(0)
                + report["near_matches"].as_u64().unwrap_or(0),
        )?;
    }
    let out: serde_json::Map<String, Value> = formats
        .into_iter()
        .map(|(format, (generated, implemented, sets, worst, hits))| {
            (
                format,
                json!({"sets": sets, "distinct_generated_decks": generated.len(),
                    "distinct_implemented_decks": implemented.len(),
                    "closest_share_to_an_excluded_deck": worst, "excluded_hits": hits}),
            )
        })
        .collect();
    println!("{}", serde_json::to_string_pretty(&Value::Object(out))?);
    Ok(())
}

#[allow(clippy::too_many_arguments, reason = "the subcommand's own options")]
fn harvest(
    root: &Path,
    batches: &[String],
    rounds: std::ops::Range<u64>,
    decks: usize,
    threads: usize,
    held_out_decks: bool,
    remote: Option<&str>,
    drop_games: bool,
    extra: &Extras,
) -> anyhow::Result<()> {
    let beside = std::env::current_exe()?
        .parent()
        .context("no directory")?
        .to_path_buf();
    let exclude = baylee_train::decksplit::Excluded::read(&extra.exclude_decks_of)?;
    eprintln!(
        "[harvest] {} excluded decks from {} runs",
        exclude.len(),
        extra.exclude_decks_of.len()
    );
    // The longest a batch of each spec took in this process.
    let mut took: std::collections::BTreeMap<String, u64> = std::collections::BTreeMap::new();
    for (round, batch) in rounds
        .clone()
        .flat_map(|round| batches.iter().map(move |batch| (round, batch)))
    {
        let parts: Vec<&str> = batch.split(':').collect();
        let &[name, shape, seats, games, deck_seed] = parts.as_slice() else {
            bail!("{batch}: not name:shape:seats:games:deck-seed");
        };
        let spec = name.to_owned();
        let deck_seed = deck_seed.parse::<u64>().context("deck seed")? + 1000 * round;
        let name = &if rounds.end - rounds.start > 1 {
            format!("{name}-r{round:02}")
        } else {
            name.to_owned()
        };
        let games_at = root.join("games").join(name);
        let shards_at = root.join("shards").join(name);
        let report = root.join("reports").join(format!("{name}.json"));
        let decks_report = root.join("reports").join(format!("{name}.decks.json"));
        std::fs::create_dir_all(root.join("reports"))?;
        let done = report.is_file() && decks_report.is_file() && shards_at.is_dir();
        if extra.resume && done {
            eprintln!("[harvest] {name} was done");
            continue;
        }
        if let Some(stop) = extra.stop_at {
            let estimate = took.get(&spec).copied().unwrap_or(extra.assume_secs);
            if unix_now() + estimate > stop {
                eprintln!("[harvest] {name}: {estimate} s would end after the stop time; skipped");
                continue;
            }
        }
        if extra.resume {
            // The remains of a batch that was cut off.
            for path in [&games_at, &shards_at] {
                if path.exists() {
                    std::fs::remove_dir_all(path)?;
                }
            }
            for path in [&report, &decks_report] {
                if path.exists() {
                    std::fs::remove_file(path)?;
                }
            }
        }
        let began = unix_now();
        let threads = if extra.auto_threads {
            let free = free_threads(threads, extra.spare);
            eprintln!("[harvest] {name}: {free} free threads");
            free
        } else {
            threads
        };
        let text = |path: &Path| path.display().to_string();
        let mut play = vec![
            "--generated".into(),
            decks.to_string(),
            "--shapes".into(),
            shape.into(),
            "--house-share".into(),
            "0".into(),
            "--seats".into(),
            seats.into(),
            "--games".into(),
            games.into(),
            "--deck-seed".into(),
            deck_seed.to_string(),
            "--first-seed".into(),
            (deck_seed * 1_000_000).to_string(),
            "--profiles".into(),
            "expert,sharp,steady".into(),
            "--threads".into(),
            threads.to_string(),
            "--working-only".into(),
            "--out".into(),
            text(&games_at),
            "--exclude-decks-of".into(),
        ];
        play.extend(extra.exclude_decks_of.iter().map(|d| text(d)));
        if let Some(manifest) = &extra.manifest {
            play.extend([
                "--decks-manifest".into(),
                text(manifest),
                "--deck-split".into(),
                extra.deck_split.clone(),
            ]);
        }
        if held_out_decks {
            play.push("--held-out-decks".into());
        }
        // An aborted run leaves the games it finished: they are labelled,
        // unless the deadline ended it.
        if let Err(error) = run_until(&beside.join("selfplay"), &play, extra.kill_at) {
            eprintln!("[harvest] {name}: {error:#}");
            if extra.kill_at.is_some_and(|at| unix_now() >= at)
                || !games_at.join("games.jsonl").exists()
            {
                continue;
            }
        }
        // The seated decks are checked again from what was written.
        if let Err(error) = check_decks(name, &games_at, &exclude, &decks_report) {
            eprintln!("[harvest] {name}: DECK CHECK FAILED: {error:#}");
            continue;
        }
        // A batch that cannot be labelled keeps its games and the rounds go on.
        if let Err(error) = run_until(
            &beside.join("mana_census4"),
            &[
                "--runs".into(),
                text(&games_at),
                "--threads".into(),
                threads.to_string(),
                "--split-out".into(),
                text(&shards_at),
                "--out".into(),
                text(&report),
            ],
            extra.kill_at,
        ) {
            eprintln!("[harvest] {name}: {error:#}");
            // A batch without its report is not done; the shards go too.
            let _ = std::fs::remove_dir_all(&shards_at);
            let _ = std::fs::remove_file(&report);
            continue;
        }
        if let Some(remote) = remote {
            let copy = |from: &Path, to: String| {
                run(
                    Path::new("rclone"),
                    &["copy".into(), text(from), format!("{remote}/{to}")],
                )
            };
            // The report is the last file of a set: where it is, the set is.
            // A copy that fails is not the end of the harvest: the set stays
            // here and `rclone copy` of the root brings it later.
            let copied = copy(&games_at, format!("games/{name}"))
                .and_then(|()| copy(&shards_at, format!("shards/{name}")))
                .and_then(|()| copy(&decks_report, "reports".into()))
                .and_then(|()| copy(&report, "reports".into()));
            if let Err(error) = copied {
                eprintln!("[harvest] {name}: not copied: {error:#}");
            }
        }
        if drop_games {
            std::fs::remove_dir_all(&games_at)?;
        }
        let spent = unix_now() - began;
        let longest = took.entry(spec).or_default();
        *longest = (*longest).max(spent);
        eprintln!("[harvest] {name} done in {spent} s");
    }
    Ok(())
}

fn sha_hex(bytes: &[u8]) -> String {
    Sha256::digest(bytes)
        .iter()
        .fold(String::new(), |mut hex, byte| {
            let _ = write!(hex, "{byte:02x}");
            hex
        })
}

/// Every file under `dir` as (path relative to `base`, SHA-256).
fn hash_tree(base: &Path, dir: &Path, out: &mut Vec<(String, String)>) -> anyhow::Result<()> {
    let mut entries: Vec<PathBuf> = std::fs::read_dir(dir)?
        .map(|e| e.map(|e| e.path()))
        .collect::<Result<_, _>>()?;
    entries.sort();
    for path in entries {
        if path.is_dir() {
            hash_tree(base, &path, out)?;
        } else {
            out.push((
                path.strip_prefix(base)?.display().to_string(),
                sha_hex(&std::fs::read(&path)?),
            ));
        }
    }
    Ok(())
}

/// The sets of `prefixes` whose reports are on the remote.
fn remote_sets(remote: &str, prefixes: &[String]) -> anyhow::Result<Vec<String>> {
    let out = Command::new("rclone")
        .args(["lsf", &format!("{remote}/data/reports")])
        .output()?;
    ensure!(out.status.success(), "rclone lsf failed");
    let mut sets: Vec<String> = String::from_utf8_lossy(&out.stdout)
        .lines()
        .filter(|l| !l.ends_with(".decks.json"))
        .filter_map(|l| l.strip_suffix(".json"))
        .filter(|set| prefixes.iter().any(|p| set.starts_with(p.as_str())))
        .map(str::to_owned)
        .collect();
    sets.sort();
    Ok(sets)
}

/// Sets that are complete locally and equal on the remote get their files
/// appended to the remote `data.sha256`.
fn finish(root: &Path, remote: &str, prefixes: &[String], pull: &[String]) -> anyhow::Result<()> {
    let text = |path: &Path| path.display().to_string();
    let data = format!("{remote}/data");
    // Sets written to the remote by another machine come here first.
    for set in remote_sets(remote, pull)? {
        let (shards, report, decks) = (
            root.join("shards").join(&set),
            root.join("reports").join(format!("{set}.json")),
            root.join("reports").join(format!("{set}.decks.json")),
        );
        if report.is_file() && decks.is_file() && shards.is_dir() {
            continue;
        }
        // The report is the last file of a set, so its presence means the rest is there.
        for (from, to) in [
            (format!("{data}/shards/{set}"), shards),
            (format!("{data}/reports/{set}.json"), report),
            (format!("{data}/reports/{set}.decks.json"), decks),
        ] {
            let command = if to.extension().is_some() {
                "copyto"
            } else {
                "copy"
            };
            run(Path::new("rclone"), &[command.into(), from, text(&to)])?;
        }
    }
    let mut sets: Vec<String> = Vec::new();
    for part in ["reports"] {
        for entry in std::fs::read_dir(root.join(part))? {
            let file = entry?.file_name().to_string_lossy().into_owned();
            if let Some(set) = file.strip_suffix(".decks.json") {
                if prefixes.iter().any(|p| set.starts_with(p.as_str()))
                    && root.join("reports").join(format!("{set}.json")).is_file()
                    && root.join("shards").join(set).is_dir()
                {
                    sets.push(set.to_owned());
                }
            }
        }
    }
    sets.sort();
    let sums_local = root.join(".data.sha256");
    run(
        Path::new("rclone"),
        &[
            "copyto".into(),
            format!("{remote}/data.sha256"),
            text(&sums_local),
        ],
    )?;
    let before = std::fs::read_to_string(&sums_local)?;
    let known: std::collections::BTreeSet<&str> = before
        .lines()
        .filter_map(|l| l.split_once("  ").map(|(_, path)| path))
        .collect();
    let mut added = String::new();
    for set in &sets {
        // A set whose report is listed was finished by an earlier pass.
        if known.contains(format!("reports/{set}.json").as_str()) {
            continue;
        }
        // Whatever is not on the remote byte for byte is copied; a set that
        // still differs is left for the next pass.
        let (shards, reports) = (root.join("shards"), root.join("reports"));
        let mut copied = true;
        for (local, to) in [
            (shards.join(set), format!("{data}/shards/{set}")),
            (
                reports.join(format!("{set}.json")),
                format!("{data}/reports"),
            ),
            (
                reports.join(format!("{set}.decks.json")),
                format!("{data}/reports"),
            ),
        ] {
            if run(
                Path::new("rclone"),
                &["copy".into(), text(&local), to.clone()],
            )
            .is_err()
            {
                copied = false;
            }
        }
        let same = copied
            && run(
                Path::new("rclone"),
                &[
                    "check".into(),
                    "--one-way".into(),
                    text(&shards.join(set)),
                    format!("{data}/shards/{set}"),
                ],
            )
            .is_ok();
        if !same {
            eprintln!("[finish] {set}: not equal on the remote yet");
            continue;
        }
        let mut files = Vec::new();
        hash_tree(root, &shards.join(set), &mut files)?;
        for name in [format!("{set}.json"), format!("{set}.decks.json")] {
            let hash = sha_hex(&std::fs::read(reports.join(&name))?);
            files.push((format!("reports/{name}"), hash));
        }
        for (path, hash) in files {
            if !known.contains(path.as_str()) {
                writeln!(added, "{hash}  {path}")?;
            }
        }
    }
    if added.is_empty() {
        eprintln!("[finish] nothing to add ({} sets)", sets.len());
        return Ok(());
    }
    let mut after = before.clone();
    if !after.ends_with('\n') && !after.is_empty() {
        after.push('\n');
    }
    after.push_str(&added);
    // Existing lines stay as they were.
    ensure!(after.starts_with(&before), "the old lines changed");
    let new_local = root.join(".data.sha256.new");
    std::fs::write(&new_local, after)?;
    run(
        Path::new("rclone"),
        &[
            "copyto".into(),
            text(&new_local),
            format!("{remote}/data.sha256"),
        ],
    )?;
    eprintln!("[finish] appended {} lines", added.lines().count());
    Ok(())
}

/// Per judged run: the share of seats (and of games with any seat) whose deck
/// a training run also played.
fn leak(val: &[PathBuf], train: &[PathBuf]) -> anyhow::Result<()> {
    // Training decks that were played: not flagged `held_out`.
    let mut lists: std::collections::BTreeSet<Vec<u32>> = std::collections::BTreeSet::new();
    for dir in train {
        let run: Value = serde_json::from_slice(&std::fs::read(dir.join("run.json"))?)?;
        for deck in run["decks"].as_array().into_iter().flatten() {
            if deck["held_out"].as_bool() == Some(true) {
                continue;
            }
            let mut cards: Vec<u32> = deck["cards"]
                .as_array()
                .into_iter()
                .flatten()
                .filter_map(|c| u32::try_from(c.as_u64()?).ok())
                .collect();
            cards.sort_unstable();
            lists.insert(cards);
        }
    }
    let sets: Vec<(Vec<u32>, std::collections::BTreeSet<u32>)> = lists
        .into_iter()
        .map(|cards| {
            let distinct = cards.iter().copied().collect();
            (cards, distinct)
        })
        .collect();
    let mut out = serde_json::Map::new();
    for dir in val {
        let run: Value = serde_json::from_slice(&std::fs::read(dir.join("run.json"))?)?;
        let mut cards_of = std::collections::BTreeMap::new();
        for deck in run["decks"].as_array().into_iter().flatten() {
            let mut cards: Vec<u32> = deck["cards"]
                .as_array()
                .into_iter()
                .flatten()
                .filter_map(|c| u32::try_from(c.as_u64()?).ok())
                .collect();
            cards.sort_unstable();
            cards_of.insert(deck["key"].as_str().unwrap_or_default().to_owned(), cards);
        }
        // Per distinct deck: (exact, near).
        let keys: Vec<&String> = cards_of.keys().collect();
        let verdicts: std::collections::BTreeMap<&String, (bool, bool)> = keys
            .par_iter()
            .map(|key| {
                let cards = &cards_of[*key];
                let mine: std::collections::BTreeSet<u32> = cards.iter().copied().collect();
                let mut exact = false;
                let mut near = false;
                for (theirs, distinct) in &sets {
                    if theirs == cards {
                        exact = true;
                        break;
                    }
                    near |= baylee_train::decksplit::share(&mine, distinct)
                        >= baylee_train::decksplit::NEAR;
                }
                (*key, (exact, exact || near))
            })
            .collect();
        let (mut seats, mut seats_exact, mut seats_near) = (0_u64, 0_u64, 0_u64);
        let (mut games, mut games_near) = (0_u64, 0_u64);
        let mut seated = std::collections::BTreeSet::new();
        for line in std::fs::read_to_string(dir.join("games.jsonl"))?.lines() {
            let Ok(game) = serde_json::from_str::<Value>(line) else {
                continue;
            };
            games += 1;
            let mut any = false;
            for key in game["decks"].as_array().into_iter().flatten() {
                let key = key.as_str().unwrap_or_default().to_owned();
                let (exact, near) = verdicts
                    .iter()
                    .find(|(k, _)| ***k == key)
                    .map_or((false, false), |(_, v)| *v);
                seats += 1;
                seats_exact += u64::from(exact);
                seats_near += u64::from(near);
                any |= near;
                seated.insert(key);
            }
            games_near += u64::from(any);
        }
        #[allow(clippy::cast_precision_loss, reason = "counts")]
        let share = |n: u64, d: u64| n as f64 / d.max(1) as f64;
        let leaking_decks = seated
            .iter()
            .filter(|key| verdicts.iter().any(|(k, v)| ***k == **key && v.1))
            .count();
        out.insert(
            dir.display().to_string(),
            json!({"games": games, "seats": seats, "distinct_decks_seated": seated.len(),
                "distinct_decks_leaking": leaking_decks,
                "seat_share_identical": share(seats_exact, seats),
                "seat_share_identical_or_near": share(seats_near, seats),
                "game_share_with_any_leaking_seat": share(games_near, games)}),
        );
    }
    out.insert("training_decks".into(), json!(sets.len()));
    println!("{}", serde_json::to_string_pretty(&Value::Object(out))?);
    Ok(())
}

fn main() -> anyhow::Result<()> {
    match Args::parse().command {
        Do::Layout { v2 } => println!(
            "{}",
            serde_json::to_string_pretty(&if v2 {
                mana4::layout()
            } else {
                mana4::v1::layout()
            })?
        ),
        Do::Check2 {
            net,
            latency,
            shards,
        } => {
            let net = net
                .as_deref()
                .map(|path| {
                    baylee_mana_net::net2::Net::from_bytes(&std::fs::read(path)?)
                        .map_err(|error| anyhow::anyhow!("{}: {error:?}", path.display()))
                })
                .transpose()?;
            for directory in &shards {
                println!("{}", v2::check(directory, net.as_ref(), latency)?);
            }
        }
        Do::Check { shards } => {
            for directory in &shards {
                let found = tally(directory, None)?;
                println!(
                    "{}",
                    json!({"directory": directory, "shards": shard_files(directory)?.len(),
                        "holds": found.report(false)})
                );
            }
        }
        Do::Eval { net, shards } => {
            let net = net.as_deref().map(read_net).transpose()?;
            let mut out = serde_json::Map::new();
            for directory in &shards {
                let found = tally(directory, net.as_ref())?;
                out.insert(directory.display().to_string(), found.report(net.is_some()));
            }
            if let Some(net) = &net {
                out.insert(
                    "net".into(),
                    json!({"width": net.width(), "reads_planner": net.reads_planner()}),
                );
            }
            println!("{}", serde_json::to_string_pretty(&Value::Object(out))?);
        }
        Do::Catalogue { net, shards, list } => catalogue(&read_net(&net)?, &shards, list)?,
        Do::Parity { net, rows, scores } => parity(&net, &rows, &scores)?,
        Do::Relay {
            from,
            root,
            remote,
            refresh,
            every,
            passes,
            finish: finish_prefixes,
            sums_remote,
        } => {
            for pass in 0..passes {
                if pass > 0 {
                    std::thread::sleep(std::time::Duration::from_secs(every));
                }
                // A pass that fails is tried again by the next.
                if let Err(error) = relay(from.as_deref(), &root, &remote, refresh.as_deref()) {
                    eprintln!("[relay] pass {pass}: {error:#}");
                }
                if let (false, Some(sums)) = (finish_prefixes.is_empty(), &sums_remote) {
                    if let Err(error) = finish(&root[0], sums, &finish_prefixes, &finish_prefixes) {
                        eprintln!("[relay] pass {pass} finish: {error:#}");
                    }
                }
            }
        }
        Do::Harvest {
            root,
            batch,
            rounds,
            first_round,
            decks,
            threads,
            held_out_decks,
            remote,
            drop_games,
            manifest,
            deck_split,
            exclude_decks_of,
            resume,
            stop_at,
            kill_at,
            assume_secs,
            auto_threads,
            spare,
        } => harvest(
            &root,
            &batch,
            first_round..first_round + rounds,
            decks,
            threads,
            held_out_decks,
            remote.as_deref(),
            drop_games,
            &Extras {
                manifest,
                deck_split,
                exclude_decks_of,
                resume,
                stop_at,
                kill_at,
                assume_secs,
                auto_threads,
                spare,
            },
        )?,
        Do::Leak { val, train } => leak(&val, &train)?,
        Do::Leakage {
            gate,
            val,
            train,
            shards,
            out_json,
            out_exclude,
        } => leakage::leakage(
            &gate,
            &val,
            &train,
            shards.as_deref(),
            &out_json,
            &out_exclude,
        )?,
        Do::SameRows { a, b } => {
            let (x, y) = (sorted_rows(&a)?, sorted_rows(&b)?);
            println!(
                "{}",
                json!({"rows_a": x.len(), "rows_b": y.len(), "same": x == y})
            );
            ensure!(x == y, "the rows differ");
        }
        Do::Overlap { val, reports, val_percent, out } => overlap::overlap(&val, &reports, val_percent, &out)?,
        Do::Decks { reports, prefix } => decks_tally(&reports, &prefix)?,
        Do::Finish {
            root,
            remote,
            prefix,
            pull,
        } => finish(&root, &remote, &prefix, &pull)?,
    }
    Ok(())
}

/// Every row under `directory`, sorted. A row's size is the one its shard's
/// header names (`layout.row_bytes`), so v1 and v2 shards are both cut right.
fn sorted_rows(directory: &Path) -> anyhow::Result<Vec<Vec<u8>>> {
    let mut rows = Vec::new();
    for file in shard_files(directory)? {
        let header: Value = serde_json::from_slice(&std::fs::read(file.with_extension("json"))?)
            .with_context(|| format!("{}: header", file.display()))?;
        let size = usize::try_from(header["layout"]["row_bytes"].as_u64().unwrap_or(0))?;
        ensure!(size > 0, "{}: no row size in its header", file.display());
        let bytes = std::fs::read(&file)?;
        ensure!(
            bytes.len().is_multiple_of(size)
                && header["rows"].as_u64() == Some((bytes.len() / size) as u64),
            "{}: not the rows its header names",
            file.display()
        );
        rows.extend(bytes.chunks(size).map(<[u8]>::to_vec));
    }
    rows.sort_unstable();
    Ok(rows)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A shard of `rows` rows of `size` bytes, each filled with its own byte.
    fn write_shard(dir: &Path, name: &str, size: usize, fills: &[u8]) {
        let bytes: Vec<u8> = fills.iter().flat_map(|&f| vec![f; size]).collect();
        std::fs::write(dir.join(format!("{name}.bin")), &bytes).unwrap();
        std::fs::write(
            dir.join(format!("{name}.json")),
            json!({"rows": fills.len(), "layout": {"row_bytes": size}}).to_string(),
        )
        .unwrap();
    }

    /// v2 rows (2,968 bytes) are cut by their own header, not by the v1 size
    /// (2,456), and the order of rows and shards does not matter.
    #[test]
    fn same_rows_cuts_v2_shards_by_their_header() {
        let (a, b) = (tempfile::tempdir().unwrap(), tempfile::tempdir().unwrap());
        write_shard(a.path(), "shard-00000", 2968, &[1, 2, 3]);
        write_shard(a.path(), "shard-00001", 2968, &[4]);
        write_shard(b.path(), "shard-00000", 2968, &[4, 3]);
        write_shard(b.path(), "shard-00001", 2968, &[2, 1]);
        let rows = sorted_rows(a.path()).unwrap();
        assert_eq!(rows.len(), 4);
        assert!(rows.iter().all(|row| row.len() == 2968));
        assert_eq!(rows, sorted_rows(b.path()).unwrap());
    }

    /// One differing byte at the far end of a v2 row (past the v1 row size) is seen.
    #[test]
    fn same_rows_sees_a_difference_past_the_v1_row_size() {
        let (a, b) = (tempfile::tempdir().unwrap(), tempfile::tempdir().unwrap());
        write_shard(a.path(), "shard-00000", 2968, &[7, 8]);
        let mut bytes = std::fs::read(a.path().join("shard-00000.bin")).unwrap();
        std::fs::copy(a.path().join("shard-00000.json"), b.path().join("shard-00000.json")).unwrap();
        *bytes.last_mut().unwrap() ^= 1;
        std::fs::write(b.path().join("shard-00000.bin"), bytes).unwrap();
        assert_ne!(sorted_rows(a.path()).unwrap(), sorted_rows(b.path()).unwrap());
    }

    /// A shard whose size disagrees with its header is refused.
    #[test]
    fn same_rows_refuses_a_shard_that_misses_its_header() {
        let a = tempfile::tempdir().unwrap();
        write_shard(a.path(), "shard-00000", 2968, &[1, 2]);
        std::fs::write(a.path().join("shard-00000.json"), json!({"rows": 3, "layout": {"row_bytes": 2968}}).to_string()).unwrap();
        assert!(sorted_rows(a.path()).is_err());
    }
}
