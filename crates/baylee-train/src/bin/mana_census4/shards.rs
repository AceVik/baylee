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
    shard_rows: usize,
    next: usize,
    open: Vec<u8>,
    catalogue: BufWriter<File>,
    pub rows: u64,
}

impl Writer {
    /// A writer into `directory`, which must not hold shards yet.
    pub fn new(directory: &Path, shard_rows: usize) -> anyhow::Result<Self> {
        std::fs::create_dir_all(directory)?;
        let catalogue = std::fs::OpenOptions::new()
            .write(true)
            .create_new(true)
            .open(directory.join("catalogue.jsonl"))
            .with_context(|| format!("{} already holds a run", directory.display()))?;
        Ok(Self {
            directory: directory.to_path_buf(),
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
        for row in rows.as_chunks::<{ mana4::ROW_BYTES }>().0 {
            self.open.extend_from_slice(row);
            self.rows += 1;
            if self.open.len() >= self.shard_rows * mana4::ROW_BYTES {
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
            "layout": mana4::layout(),
            "rows": self.open.len() / mana4::ROW_BYTES,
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

/// Rows written twice and routed by the seat's deck (`mana-v2-p2b`): per run,
/// `train/` and `val/`, each holding `S/` (option fields from the static
/// function) and `W/` (the walk's), the rows of one 1:1 across the pair.
pub(super) struct Paired {
    root: PathBuf,
    shard_rows: usize,
    val_percent: u64,
    runs: std::collections::BTreeMap<String, [[Writer; 2]; 2]>,
    /// The decks each run's rows went to, per half.
    decks: std::collections::BTreeMap<(String, bool), std::collections::BTreeSet<String>>,
}

impl Paired {
    pub fn new(root: &Path, shard_rows: usize, val_percent: u64) -> anyhow::Result<Self> {
        std::fs::create_dir_all(root)?;
        Ok(Self {
            root: root.to_path_buf(),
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

    /// One game's rows: `walk` and `stat` hold the same rows, `seats` the seat
    /// of each, `decks` the deck of each seat.
    pub fn add(
        &mut self,
        run: &str,
        decks: &[String],
        walk: &[u8],
        stat: &[u8],
        seats: &[u8],
    ) -> anyhow::Result<()> {
        anyhow::ensure!(
            walk.len() == stat.len() && walk.len() == seats.len() * mana4::ROW_BYTES,
            "the two row sets are not aligned"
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
                let make = |half: &str, kind: &str| {
                    Writer::new(&self.root.join(run).join(half).join(kind), self.shard_rows)
                };
                let writers = [
                    [make("train", "W")?, make("train", "S")?],
                    [make("val", "W")?, make("val", "S")?],
                ];
                self.runs.insert(run.to_owned(), writers);
            }
            let [w, s] = &mut self.runs.get_mut(run).expect("just made")[usize::from(held)];
            let row = at * mana4::ROW_BYTES..(at + 1) * mana4::ROW_BYTES;
            w.add(&walk[row.clone()], &[], &Value::Null)?;
            s.add(&stat[row], &[], &Value::Null)?;
        }
        Ok(())
    }

    /// Closes every writer; per run and half the rows written, and the
    /// decks, checked disjoint between the halves.
    pub fn finish(self) -> anyhow::Result<Value> {
        let mut report = serde_json::Map::new();
        for (run, [train, val]) in self.runs {
            let [(tw, ts), (vw, vs)] = [
                (train[0].rows, train[1].rows),
                (val[0].rows, val[1].rows),
            ];
            anyhow::ensure!(tw == ts && vw == vs, "{run}: S and W rows differ in number");
            for writer in train.into_iter().chain(val) {
                writer.finish()?;
            }
            let train_decks = self.decks.get(&(run.clone(), false)).cloned().unwrap_or_default();
            let val_decks = self.decks.get(&(run.clone(), true)).cloned().unwrap_or_default();
            anyhow::ensure!(
                train_decks.is_disjoint(&val_decks),
                "{run}: a deck is in both halves"
            );
            report.insert(
                run,
                json!({"train_rows": tw, "val_rows": vw,
                    "train_decks": train_decks, "val_decks": val_decks}),
            );
        }
        Ok(Value::Object(report))
    }
}
