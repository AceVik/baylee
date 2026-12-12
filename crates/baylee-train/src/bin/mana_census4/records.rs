//! Indexed record reads for every index shape the runs carry: an evaluation's
//! (`i`, sidecars) and a staged kit's (`game`, `shard` only).
use std::fs::File;
use std::io::{Read as _, Seek as _, SeekFrom};
use std::path::{Path, PathBuf};

use anyhow::{Context as _, ensure};
use baylee_gamehost::record::Line;
use flate2::read::GzDecoder;
use serde::Deserialize;

#[derive(Deserialize)]
pub(super) struct Entry {
    pub shard: String,
    pub offset: u64,
    pub len: u64,
    /// The deck of each seat, as the run names it.
    #[serde(default)]
    pub decks: Vec<String>,
}

pub(super) fn directories(root: &Path) -> anyhow::Result<Vec<PathBuf>> {
    if root.join("games.jsonl").is_file() {
        return Ok(vec![root.to_path_buf()]);
    }
    let mut directories = Vec::new();
    for child in std::fs::read_dir(root).with_context(|| root.display().to_string())? {
        let path = child?.path();
        if path.is_dir() && path.join("games.jsonl").is_file() {
            directories.push(path);
        }
    }
    directories.sort();
    ensure!(
        !directories.is_empty(),
        "no indexed record directories under {}",
        root.display()
    );
    Ok(directories)
}

pub(super) fn entries(directory: &Path) -> anyhow::Result<Vec<Entry>> {
    let text = std::fs::read_to_string(directory.join("games.jsonl"))?;
    let lines: Vec<&str> = text.lines().filter(|line| !line.is_empty()).collect();
    let mut entries = Vec::with_capacity(lines.len());
    for (at, line) in lines.iter().enumerate() {
        match serde_json::from_str(line) {
            Ok(entry) => entries.push(entry),
            // A run that was cut off leaves its last line unfinished.
            Err(_) if at + 1 == lines.len() && !text.ends_with('\n') => {}
            Err(error) => {
                return Err(error).with_context(|| format!("games.jsonl line {}", at + 1));
            }
        }
    }
    Ok(entries)
}

pub(super) fn record(directory: &Path, entry: &Entry) -> anyhow::Result<Vec<Line>> {
    ensure!(
        Path::new(&entry.shard).components().count() == 1,
        "shard must be a filename"
    );
    let path = directory.join("records").join(&entry.shard);
    let mut file = File::open(&path).with_context(|| path.display().to_string())?;
    ensure!(entry.len <= 128 * 1024 * 1024, "record exceeds 128 MiB");
    file.seek(SeekFrom::Start(entry.offset))?;
    let mut member = vec![0; usize::try_from(entry.len)?];
    file.read_exact(&mut member)?;
    let mut bytes = Vec::new();
    GzDecoder::new(member.as_slice())
        .take(512 * 1024 * 1024)
        .read_to_end(&mut bytes)?;
    bytes
        .split(|&b| b == b'\n')
        .filter(|line| !line.is_empty())
        .map(|line| serde_json::from_slice(line).context("record line"))
        .collect()
}
