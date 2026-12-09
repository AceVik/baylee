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
use std::fmt::Write as _;
use std::path::{Path, PathBuf};
use std::process::Command;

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
    Layout,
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
    },
    /// Play, label and copy away one batch after the other.
    Harvest {
        /// Where `games/`, `shards/` and `reports/` are kept.
        #[arg(long)]
        root: PathBuf,
        /// `name:shape:seats:games:deck-seed`, e.g. `b-cmd4:commander:4:3000:204`.
        #[arg(long, required = true, num_args = 1..)]
        batch: Vec<String>,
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
        header["layout"]["format"] == mana4::FORMAT && header["layout"]["row_bytes"] == ROW_BYTES,
        "{}: not {} rows",
        shard.display(),
        mana4::FORMAT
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

#[allow(clippy::too_many_arguments, reason = "the subcommand's own options")]
fn harvest(
    root: &Path,
    batches: &[String],
    rounds: u64,
    decks: usize,
    threads: usize,
    held_out_decks: bool,
    remote: Option<&str>,
    drop_games: bool,
) -> anyhow::Result<()> {
    let beside = std::env::current_exe()?
        .parent()
        .context("no directory")?
        .to_path_buf();
    for (round, batch) in
        (0..rounds).flat_map(|round| batches.iter().map(move |batch| (round, batch)))
    {
        let parts: Vec<&str> = batch.split(':').collect();
        let &[name, shape, seats, games, deck_seed] = parts.as_slice() else {
            bail!("{batch}: not name:shape:seats:games:deck-seed");
        };
        let deck_seed = deck_seed.parse::<u64>().context("deck seed")? + 1000 * round;
        let name = &if rounds > 1 {
            format!("{name}-r{round:02}")
        } else {
            name.to_owned()
        };
        let games_at = root.join("games").join(name);
        let shards_at = root.join("shards").join(name);
        let report = root.join("reports").join(format!("{name}.json"));
        std::fs::create_dir_all(root.join("reports"))?;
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
        ];
        if held_out_decks {
            play.push("--held-out-decks".into());
        }
        // An aborted run leaves the games it finished: they are labelled.
        if let Err(error) = run(&beside.join("selfplay"), &play) {
            eprintln!("[harvest] {name}: {error:#}");
            if !games_at.join("games.jsonl").exists() {
                continue;
            }
        }
        // A batch that cannot be labelled keeps its games and the rounds go on.
        if let Err(error) = run(
            &beside.join("mana_census4"),
            &[
                "--runs".into(),
                text(&games_at),
                "--threads".into(),
                threads.to_string(),
                "--shards-out".into(),
                text(&shards_at),
                "--out".into(),
                text(&report),
            ],
        ) {
            eprintln!("[harvest] {name}: {error:#}");
            continue;
        }
        if let Some(remote) = remote {
            let copy = |from: &Path, to: String| {
                run(
                    Path::new("rclone"),
                    &["copy".into(), text(from), format!("{remote}/{to}")],
                )
            };
            copy(&shards_at, format!("shards/{name}"))?;
            copy(&report, "reports".into())?;
        }
        if drop_games {
            std::fs::remove_dir_all(&games_at)?;
        }
        eprintln!("[harvest] {name} done");
    }
    Ok(())
}

fn main() -> anyhow::Result<()> {
    match Args::parse().command {
        Do::Layout => println!("{}", serde_json::to_string_pretty(&mana4::layout())?),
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
        } => {
            for pass in 0..passes {
                if pass > 0 {
                    std::thread::sleep(std::time::Duration::from_secs(every));
                }
                // A pass that fails is tried again by the next.
                if let Err(error) = relay(from.as_deref(), &root, &remote, refresh.as_deref()) {
                    eprintln!("[relay] pass {pass}: {error:#}");
                }
            }
        }
        Do::Harvest {
            root,
            batch,
            rounds,
            decks,
            threads,
            held_out_decks,
            remote,
            drop_games,
        } => harvest(
            &root,
            &batch,
            rounds,
            decks,
            threads,
            held_out_decks,
            remote.as_deref(),
            drop_games,
        )?,
    }
    Ok(())
}
