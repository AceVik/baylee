//! `mana4-shard-v2` shards and `BMN2` nets: verification and the G1 judge.
//!
//! `check2` reads every row of the shards, checks each shard against its
//! header (format, row size, SHA-256) and each row's labels against its own
//! walk fields (`baylee_mana_net::shape2::check_labels`). With `--net` the
//! rows are also judged in Rust: how often the lexicographic pick (the
//! greatest M exactly, then the greatest F) is a dominated candidate, with a
//! tie that includes a dominated candidate counting as an error, and the time
//! of the net alone per situation.
use std::fmt::Write as _;
use std::path::{Path, PathBuf};
use std::time::Instant;

use anyhow::{Context as _, ensure};
use baylee_mana_net::net2::{Net, Score};
use baylee_mana_net::shape2::{
    CANDIDATE_BYTES, CANDIDATES, FLAG_DOMINATED, FLAG_PRESENT, OFFSETS, ROW_BYTES, at, check_labels,
};
use baylee_train::mana4;
use rayon::prelude::*;
use serde_json::{Value, json};
use sha2::{Digest as _, Sha256};

/// Counts of one directory of shards.
#[derive(Default)]
struct Tally {
    rows: u64,
    open: u64,
    candidates: u64,
    full: u64,
    twins: u64,
    net_errors: u64,
    net_errors_first_of_equals: u64,
    net_errors_that_are_ties: u64,
    planner_dominated: u64,
}

impl Tally {
    fn add(&mut self, other: &Self) {
        self.rows += other.rows;
        self.open += other.open;
        self.candidates += other.candidates;
        self.full += other.full;
        self.twins += other.twins;
        self.net_errors += other.net_errors;
        self.net_errors_first_of_equals += other.net_errors_first_of_equals;
        self.net_errors_that_are_ties += other.net_errors_that_are_ties;
        self.planner_dominated += other.planner_dominated;
    }

    fn row(&mut self, row: &[u8], net: Option<&Net>) -> anyhow::Result<()> {
        check_labels(row).map_err(|why| anyhow::anyhow!("row {}: {why}", self.rows))?;
        self.rows += 1;
        let candidate =
            |slot: usize| &row[OFFSETS[3] + slot * CANDIDATE_BYTES..][..CANDIDATE_BYTES];
        let present: Vec<usize> = (0..CANDIDATES)
            .filter(|&slot| candidate(slot)[at::FLAGS] & FLAG_PRESENT != 0)
            .collect();
        let dominated = |slot: usize| candidate(slot)[at::LABEL_FLAGS] & FLAG_DOMINATED != 0;
        self.candidates += present.len() as u64;
        self.full += u64::from(present.len() == CANDIDATES);
        let open = present.iter().any(|&slot| dominated(slot));
        self.open += u64::from(open);
        if open && mana4::input_twins_disagree(row) {
            self.twins += 1;
        }
        self.planner_dominated += u64::from(present.iter().any(|&slot| {
            candidate(slot)[at::FLAGS] & baylee_mana_net::shape2::FLAG_PLANNER != 0
                && dominated(slot)
        }));
        if let Some(net) = net
            && let Some((first, scores)) = net.row_pick(row)
        {
            let best: Score = scores[first].expect("the pick is present");
            let tied: Vec<usize> = present
                .iter()
                .copied()
                .filter(|&slot| scores[slot] == Some(best))
                .collect();
            if open {
                let wrong = tied.iter().any(|&slot| dominated(slot));
                self.net_errors += u64::from(wrong);
                self.net_errors_first_of_equals += u64::from(dominated(first));
                self.net_errors_that_are_ties += u64::from(wrong && tied.len() > 1);
            }
        }
        Ok(())
    }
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

fn shards_in(directory: &Path) -> anyhow::Result<Vec<PathBuf>> {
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

/// Checks and judges one directory; `latency` times the net on that many rows.
#[allow(clippy::cast_precision_loss, reason = "Counts far below 2^52")]
pub(super) fn check(directory: &Path, net: Option<&Net>, latency: usize) -> anyhow::Result<Value> {
    let mut total = Tally::default();
    let mut timed: Vec<u64> = Vec::new();
    for shard in shards_in(directory)? {
        let bytes = rows_of(&shard)?;
        let parts: Vec<anyhow::Result<Tally>> = bytes
            .par_chunks(ROW_BYTES * 512)
            .map(|rows| {
                let mut part = Tally::default();
                for row in rows.as_chunks::<ROW_BYTES>().0 {
                    part.row(row, net)?;
                }
                Ok(part)
            })
            .collect();
        for part in parts {
            total.add(&part?);
        }
        if let Some(net) = net
            && timed.len() < latency
        {
            for row in bytes
                .as_chunks::<ROW_BYTES>()
                .0
                .iter()
                .take(latency - timed.len())
            {
                let started = Instant::now();
                let picked = net.row_pick(row);
                let nanos = started.elapsed().as_nanos();
                std::hint::black_box(&picked);
                timed.push(u64::try_from(nanos).unwrap_or(u64::MAX));
            }
        }
    }
    let share = |count: u64| count as f64 / total.open.max(1) as f64;
    let mut out = json!({
        "directory": directory,
        "rows": total.rows,
        "rows_with_a_dominated_payment": total.open,
        "candidates_per_row": total.candidates as f64 / total.rows.max(1) as f64,
        "rows_with_every_slot_taken": total.full,
        "open_rows_with_input_twins_of_different_labels": total.twins,
        "floor_share_of_open": share(total.twins),
        "planner_dominated": share(total.planner_dominated),
        "labels_read_back_from_walk_fields": true,
    });
    if net.is_some() {
        out["net_dominated_worst_tie"] = json!(share(total.net_errors));
        out["net_dominated_first_of_equals"] = json!(share(total.net_errors_first_of_equals));
        out["net_errors"] = json!(total.net_errors);
        out["net_errors_that_are_ties"] = json!(total.net_errors_that_are_ties);
        timed.sort_unstable();
        let at = |p: f64| {
            timed
                .get(((timed.len() as f64 * p) as usize).min(timed.len().saturating_sub(1)))
                .copied()
        };
        out["net_latency_ns"] = json!({"rows": timed.len(), "p50": at(0.5), "p99": at(0.99),
            "max": timed.last()});
    }
    Ok(out)
}
