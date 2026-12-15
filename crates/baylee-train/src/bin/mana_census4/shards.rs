//! Rows written as shards: `shard-NNNNN.bin` (rows of `mana4::ROW_BYTES`
//! bytes, nothing else) beside `shard-NNNNN.json` (the layout, the row count,
//! the file's SHA-256), and `catalogue.jsonl`, one dominated situation a line.
use std::fmt::Write as _;
use std::fs::File;
use std::io::{BufWriter, Write as _};
use std::path::{Path, PathBuf};

use anyhow::Context as _;
use baylee_train::mana4;
use serde_json::{Value, json};
use sha2::{Digest as _, Sha256};

pub(super) struct Writer {
    directory: PathBuf,
    /// Rows are `mana4-shard-v3` (the v2 row and a trailer).
    v3: bool,
    shard_rows: usize,
    next: usize,
    open: Vec<u8>,
    catalogue: BufWriter<File>,
    pub rows: u64,
}

impl Writer {
    fn row_bytes(&self) -> usize {
        if self.v3 {
            baylee_mana_net::shape3::ROW_BYTES
        } else {
            mana4::ROW_BYTES
        }
    }

    /// A writer into `directory`, which must not hold shards yet.
    pub fn new(directory: &Path, shard_rows: usize, v3: bool) -> anyhow::Result<Self> {
        std::fs::create_dir_all(directory)?;
        let catalogue = std::fs::OpenOptions::new()
            .write(true)
            .create_new(true)
            .open(directory.join("catalogue.jsonl"))
            .with_context(|| format!("{} already holds a run", directory.display()))?;
        Ok(Self {
            directory: directory.to_path_buf(),
            v3,
            shard_rows,
            next: 0,
            open: Vec::new(),
            catalogue: BufWriter::new(catalogue),
            rows: 0,
        })
    }

    /// Adds one game's rows and catalogue cases, the cases tagged with `game`.
    pub fn add(&mut self, rows: &[u8], cases: &[Value], game: &Value) -> anyhow::Result<()> {
        for case in cases {
            let mut line = case.clone();
            line["game"] = game.clone();
            // A case names its row among all of the run's, in shard order.
            if let Some(row) = line["row"].as_u64() {
                line["row"] = (self.rows + row).into();
            }
            serde_json::to_writer(&mut self.catalogue, &line)?;
            self.catalogue.write_all(b"\n")?;
        }
        let row_bytes = self.row_bytes();
        anyhow::ensure!(rows.len() % row_bytes == 0, "rows are not whole rows");
        for row in rows.chunks_exact(row_bytes) {
            // The writer recomputes dominance from the row's own walk fields.
            if self.v3 {
                baylee_mana_net::shape3::check_labels(row)
            } else {
                baylee_mana_net::shape2::check_labels(row)
            }
            .map_err(|why| anyhow::anyhow!("row {}: {why}", self.rows))?;
            self.open.extend_from_slice(row);
            self.rows += 1;
            if self.open.len() >= self.shard_rows * row_bytes {
                self.flush()?;
            }
        }
        Ok(())
    }

    fn flush(&mut self) -> anyhow::Result<()> {
        if self.open.is_empty() {
            return Ok(());
        }
        let name = format!("shard-{:05}", self.next);
        std::fs::write(self.directory.join(format!("{name}.bin")), &self.open)?;
        let mut sha = String::with_capacity(64);
        for byte in Sha256::digest(&self.open) {
            write!(sha, "{byte:02x}").expect("write to String");
        }
        let header = json!({
            "layout": if self.v3 { mana4::layout3() } else { mana4::layout() },
            "rows": self.open.len() / self.row_bytes(),
            "sha256": sha,
            "engine_revision": baylee_build::COMMIT,
        });
        std::fs::write(
            self.directory.join(format!("{name}.json")),
            serde_json::to_vec_pretty(&header)?,
        )?;
        self.next += 1;
        self.open.clear();
        Ok(())
    }

    /// Writes what is still open.
    pub fn finish(mut self) -> anyhow::Result<u64> {
        self.flush()?;
        self.catalogue.flush()?;
        Ok(self.rows)
    }
}

/// Rows routed by the seat's deck: per run, `train/` and `val/`, each a shard
/// directory. A deck is in one half only; the split is a fixed hash of the
/// run's name and the deck's, the same as P2b and P2c used.
pub(super) struct Split {
    root: PathBuf,
    v3: bool,
    shard_rows: usize,
    val_percent: u64,
    runs: std::collections::BTreeMap<String, [Writer; 2]>,
    /// The decks each run's rows went to, per half.
    decks: std::collections::BTreeMap<(String, bool), std::collections::BTreeSet<String>>,
}

impl Split {
    pub fn new(root: &Path, shard_rows: usize, val_percent: u64, v3: bool) -> anyhow::Result<Self> {
        std::fs::create_dir_all(root)?;
        Ok(Self {
            root: root.to_path_buf(),
            v3,
            shard_rows,
            val_percent,
            runs: std::collections::BTreeMap::new(),
            decks: std::collections::BTreeMap::new(),
        })
    }

    /// Whether `deck` of `run` is held out: a fixed hash of its name.
    pub fn held_out(&self, run: &str, deck: &str) -> bool {
        let mut hash = Sha256::new();
        hash.update(run.as_bytes());
        hash.update([0]);
        hash.update(deck.as_bytes());
        let digest = hash.finalize();
        let number = u64::from_le_bytes(digest[..8].try_into().expect("8 bytes"));
        number % 100 < self.val_percent
    }

    /// One game's rows; `seats` holds the seat of each, `decks` the deck of
    /// each seat.
    pub fn add(
        &mut self,
        run: &str,
        decks: &[String],
        rows: &[u8],
        seats: &[u8],
    ) -> anyhow::Result<()> {
        let row_bytes = if self.v3 {
            baylee_mana_net::shape3::ROW_BYTES
        } else {
            mana4::ROW_BYTES
        };
        anyhow::ensure!(
            rows.len() == seats.len() * row_bytes,
            "rows and seats are not aligned"
        );
        for (at, &seat) in seats.iter().enumerate() {
            let Some(deck) = decks.get(usize::from(seat)) else {
                anyhow::bail!("game of {run} names no deck for seat {seat}");
            };
            let held = self.held_out(run, deck);
            self.decks
                .entry((run.to_owned(), held))
                .or_default()
                .insert(deck.clone());
            if !self.runs.contains_key(run) {
                let make = |half: &str| {
                    Writer::new(&self.root.join(run).join(half), self.shard_rows, self.v3)
                };
                let writers = [make("train")?, make("val")?];
                self.runs.insert(run.to_owned(), writers);
            }
            let writer = &mut self.runs.get_mut(run).expect("just made")[usize::from(held)];
            writer.add(
                &rows[at * row_bytes..(at + 1) * row_bytes],
                &[],
                &Value::Null,
            )?;
        }
        Ok(())
    }

    /// Closes every writer; per run and half the rows written, and the
    /// decks, checked disjoint between the halves.
    pub fn finish(self) -> anyhow::Result<Value> {
        let mut report = serde_json::Map::new();
        for (run, [train, val]) in self.runs {
            let (train_rows, val_rows) = (train.rows, val.rows);
            train.finish()?;
            val.finish()?;
            let train_decks = self
                .decks
                .get(&(run.clone(), false))
                .cloned()
                .unwrap_or_default();
            let val_decks = self
                .decks
                .get(&(run.clone(), true))
                .cloned()
                .unwrap_or_default();
            anyhow::ensure!(
                train_decks.is_disjoint(&val_decks),
                "{run}: a deck is in both halves"
            );
            report.insert(
                run,
                json!({"train_rows": train_rows, "val_rows": val_rows,
                    "train_decks": train_decks, "val_decks": val_decks}),
            );
        }
        Ok(Value::Object(report))
    }
}
