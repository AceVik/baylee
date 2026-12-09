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
