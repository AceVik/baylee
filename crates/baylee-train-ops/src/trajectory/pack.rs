//! A packed set: the frames one run reads, with the whole index of the set
//! they were taken from.
//!
//! A critic run of a few hundred steps reads a tenth of its sets' frames, in an
//! order its seed fixes, and a training runtime whose page cache cannot hold
//! the sets waits on its disk for every one of them. A plan
//! (`train_critic5 --plan-out`) lists the rows each set gives such a run, and
//! [`pack`] copies exactly those frames into a directory that opens as the set
//! does:
//!
//! - `pack.idx` holds every row of the set's index (game, seat, cursor,
//!   length and flags unchanged), so segments, histories and every digest of
//!   them are the set's own; a kept row's offset points into `pack.bin`, an
//!   absent row's is [`ABSENT`];
//! - `pack.bin` holds the kept rows' compressed frames, in row order;
//! - `pack.json` names the set's fingerprint, which the pack answers with
//!   ([`receipt`]): a checkpoint and a cache made on the set fit its pack;
//! - the set's own small files (`meta.json` byte for byte, the card tables,
//!   the ready markers) lie beside them. The shards and the cache do not.
//!
//! Opening a pack hashes nothing: [`verify`] does, once, after a copy.
use super::cache::{self, Receipt};
use crate::files;
use anyhow::{Context, Result, ensure};
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use sha2::{Digest, Sha256};
use std::{
    fs::File,
    io::{BufWriter, Read, Write},
    os::unix::fs::FileExt,
    path::{Path, PathBuf},
};

/// The file that makes a directory a packed set.
pub const MANIFEST: &str = "pack.json";
/// The offset of a row whose frame the pack does not hold.
pub const ABSENT: u64 = u64::MAX;
const KIND: &str = "baylee_trajectory_pack_v1";
const PLAN_KIND: &str = "critic5_plan_v1";
const DATA: &str = "pack.bin";
const INDEX: &str = "pack.idx";
/// The split a critic reads.
const SPLIT: &str = "train";
/// What a pack leaves behind of a set: its shards and the cache built of them.
const CACHE_DIRECTORY: &str = ".trajectory-cache-v2";

/// One set of a plan.
#[derive(Deserialize)]
struct PlanSet {
    /// The directory name the packed set gets.
    name: String,
    /// The set.
    path: PathBuf,
    /// The fingerprint the plan saw; the set must still have it.
    fingerprint: String,
    /// Its rows to keep: a file of little-endian `u64`, ascending, beside the plan.
    rows: PathBuf,
}

/// What `train_critic5 --plan-out` writes for one run.
#[derive(Deserialize)]
struct Plan {
    kind: String,
    sets: Vec<PlanSet>,
    /// Cache files of the run (its opened parts, long-menu rows, "before"
    /// frames) that go into the pack's `cache` directory.
    #[serde(default)]
    cache: Vec<PathBuf>,
    /// What the plan covers, carried into the pack's manifest.
    #[serde(default)]
    run: Value,
}

/// A packed set's manifest.
#[derive(Serialize, Deserialize)]
struct Manifest {
    kind: String,
    split: String,
    /// The fingerprint of the set the frames were taken from.
    fingerprint: String,
    records: u64,
    kept: u64,
    data_bytes: u64,
    data_sha256: String,
    index_sha256: String,
    source: PathBuf,
}

fn manifest(root: &Path) -> Result<Manifest> {
    let manifest: Manifest = serde_json::from_value(files::read_json(&root.join(MANIFEST))?)
        .with_context(|| format!("{} is no pack manifest", root.join(MANIFEST).display()))?;
    ensure!(manifest.kind == KIND, "unknown pack kind {}", manifest.kind);
    Ok(manifest)
}

/// Whether `root` is a packed set.
#[must_use]
pub fn is_pack(root: &Path) -> bool {
    root.join(MANIFEST).is_file()
}

/// The receipt of a packed set: the fingerprint of the set it was taken from
/// and its own two files, checked by their sizes alone.
///
/// # Errors
/// Another split than the packed one, or files that are not the manifest's.
pub fn receipt(root: &Path, split: &str) -> Result<Receipt> {
    let manifest = manifest(root)?;
    ensure!(
        split == manifest.split,
        "{} packs the split {}, not {split}",
        root.display(),
        manifest.split
    );
    let (data_path, index_path) = (root.join(DATA), root.join(INDEX));
    ensure!(
        data_path.metadata()?.len() == manifest.data_bytes
            && index_path.metadata()?.len() == manifest.records * 32,
        "{}: the pack's files are not its manifest's (an unfinished copy?)",
        root.display()
    );
    Ok(Receipt {
        fingerprint: manifest.fingerprint,
        data_path,
        index_path,
        records: manifest.records,
        packed: true,
    })
}

fn rows(path: &Path, records: u64) -> Result<Vec<u64>> {
    let bytes = std::fs::read(path).with_context(|| format!("read {}", path.display()))?;
    ensure!(
        bytes.len() % 8 == 0,
        "{} is no list of rows",
        path.display()
    );
    let rows: Vec<u64> = bytes
        .chunks_exact(8)
        .map(|chunk| u64::from_le_bytes(chunk.try_into().expect("eight bytes")))
        .collect();
    ensure!(
        rows.windows(2).all(|pair| pair[0] < pair[1])
            && rows.last().is_none_or(|&row| row < records),
        "{}: rows are not ascending rows of the set",
        path.display()
    );
    Ok(rows)
}

/// A writer that hashes what it writes.
struct Hashed<W: Write> {
    inner: W,
    hash: Sha256,
    bytes: u64,
}

impl<W: Write> Hashed<W> {
    fn new(inner: W) -> Self {
        Self {
            inner,
            hash: Sha256::new(),
            bytes: 0,
        }
    }
    fn put(&mut self, bytes: &[u8]) -> Result<()> {
        self.inner.write_all(bytes)?;
        self.hash.update(bytes);
        self.bytes += bytes.len() as u64;
        Ok(())
    }
    fn finish(mut self) -> Result<(String, u64)> {
        self.inner.flush()?;
        Ok((files::hex(&self.hash.finalize()), self.bytes))
    }
}

/// Copy the set's own files: everything but its shards and their cache.
fn copy_small(source: &Path, target: &Path) -> Result<()> {
    for entry in std::fs::read_dir(source)? {
        let entry = entry?;
        let name = entry.file_name();
        let skipped = name == CACHE_DIRECTORY
            || super::SPLITS.iter().any(|split| name == split.name)
            || [MANIFEST, DATA, INDEX].iter().any(|own| name == *own);
        if skipped {
            continue;
        }
        let (from, to) = (entry.path(), target.join(&name));
        if entry.file_type()?.is_dir() {
            std::fs::create_dir_all(&to)?;
            copy_small(&from, &to)?;
        } else {
            std::fs::copy(&from, &to)
                .with_context(|| format!("copy {} to {}", from.display(), to.display()))?;
        }
    }
    Ok(())
}

fn pack_set(set: &PlanSet, plan_directory: &Path, target: &Path) -> Result<Manifest> {
    let source = cache::locate(&set.path, SPLIT)?;
    ensure!(
        source.fingerprint == set.fingerprint,
        "{} changed since it was planned (fingerprint {}, the plan saw {})",
        set.path.display(),
        source.fingerprint,
        set.fingerprint
    );
    let keep = rows(&plan_directory.join(&set.rows), source.records)?;
    std::fs::create_dir_all(target)?;
    copy_small(&set.path, target)?;
    let index = std::fs::read(&source.index_path)?;
    ensure!(
        index.len() as u64 == source.records * 32,
        "corrupt trajectory index"
    );
    let frames = File::open(&source.data_path)?;
    let mut data = Hashed::new(BufWriter::with_capacity(
        1 << 22,
        File::create(target.join(DATA))?,
    ));
    let mut packed = Hashed::new(BufWriter::with_capacity(
        1 << 22,
        File::create(target.join(INDEX))?,
    ));
    let mut next = keep.iter().copied().peekable();
    let mut blob = Vec::new();
    for (row, record) in index.chunks_exact(32).enumerate() {
        let mut record: [u8; 32] = record.try_into().expect("a 32-byte row");
        let offset = if next.peek() == Some(&(row as u64)) {
            next.next();
            let from = u64::from_le_bytes(record[16..24].try_into().expect("eight bytes"));
            let length = u32::from_le_bytes(record[24..28].try_into().expect("four bytes"));
            blob.resize(length as usize, 0);
            frames.read_exact_at(&mut blob, from).with_context(|| {
                format!("{}: row {row} lies outside the frames", set.path.display())
            })?;
            let at = data.bytes;
            data.put(&blob)?;
            at
        } else {
            ABSENT
        };
        record[16..24].copy_from_slice(&offset.to_le_bytes());
        packed.put(&record)?;
    }
    let ((data_sha256, data_bytes), (index_sha256, _)) = (data.finish()?, packed.finish()?);
    let manifest = Manifest {
        kind: KIND.into(),
        split: SPLIT.into(),
        fingerprint: source.fingerprint,
        records: source.records,
        kept: keep.len() as u64,
        data_bytes,
        data_sha256,
        index_sha256,
        source: set.path.clone(),
    };
    files::atomic_json(&target.join(MANIFEST), &manifest)?;
    Ok(manifest)
}

/// Every file under `directory` but the packs' frames and indexes, as paths
/// relative to it, sorted.
fn small_files(directory: &Path, relative: &Path, found: &mut Vec<PathBuf>) -> Result<()> {
    for entry in std::fs::read_dir(directory.join(relative))? {
        let entry = entry?;
        let path = relative.join(entry.file_name());
        if entry.file_type()?.is_dir() {
            small_files(directory, &path, found)?;
        } else if ![DATA, INDEX, SMALL]
            .iter()
            .any(|large| entry.file_name() == *large)
        {
            found.push(path);
        }
    }
    Ok(())
}

/// The tar of a pack's small files: a remote store moves a few large files
/// fast and thousands of markers slowly.
const SMALL: &str = "small.tar";

/// Pack the sets of the plan at `plan` into `out` (a new directory):
/// `sets/NAME` per set, the plan's cache files in `cache`, the plan itself,
/// `pack.json` over all of it, and `small.tar` of everything but the frames
/// and indexes. Returns the manifest.
///
/// # Errors
/// An existing `out`, a set that changed since it was planned, rows outside
/// a set, or a failed copy.
pub fn pack(plan: &Path, out: &Path) -> Result<Value> {
    ensure!(!out.exists(), "{} exists already", out.display());
    // A pack appears whole or not at all.
    let mut partial = out.as_os_str().to_owned();
    partial.push(format!(".{}.partial", std::process::id()));
    let partial = PathBuf::from(partial);
    let result = pack_into(plan, &partial).and_then(|manifest| {
        std::fs::rename(&partial, out)?;
        Ok(manifest)
    });
    if result.is_err() {
        let _ = std::fs::remove_dir_all(&partial);
    }
    result
}

fn pack_into(plan: &Path, out: &Path) -> Result<Value> {
    let text = std::fs::read(plan).with_context(|| format!("read {}", plan.display()))?;
    let parsed: Plan = serde_json::from_slice(&text).context("plan")?;
    ensure!(
        parsed.kind == PLAN_KIND,
        "unknown plan kind {}",
        parsed.kind
    );
    let directory = plan.parent().unwrap_or(Path::new("."));
    let mut names: Vec<&str> = parsed.sets.iter().map(|set| set.name.as_str()).collect();
    names.sort_unstable();
    ensure!(
        names.windows(2).all(|pair| pair[0] != pair[1])
            && names.iter().all(|name| Path::new(name)
                .file_name()
                .is_some_and(|base| base == *name)),
        "the plan's sets need distinct plain names"
    );
    std::fs::create_dir_all(out.join("cache"))?;
    let mut sets = Vec::new();
    for set in &parsed.sets {
        let manifest = pack_set(set, directory, &out.join("sets").join(&set.name))
            .with_context(|| format!("pack {}", set.path.display()))?;
        eprintln!(
            "[pack] {}: kept {} of {} frames, {} bytes",
            set.name, manifest.kept, manifest.records, manifest.data_bytes
        );
        sets.push(json!({"name": set.name, "fingerprint": manifest.fingerprint, "records": manifest.records,
                         "kept": manifest.kept, "data_bytes": manifest.data_bytes}));
    }
    for file in &parsed.cache {
        let name = file.file_name().context("a cache file without a name")?;
        std::fs::copy(file, out.join("cache").join(name))
            .with_context(|| format!("copy {}", file.display()))?;
    }
    std::fs::write(out.join("plan.json"), &text)?;
    let manifest = json!({"kind": KIND, "sets": sets, "run": parsed.run,
                          "cache": parsed.cache.iter().filter_map(|file| file.file_name()).map(|name| name.to_string_lossy()).collect::<Vec<_>>()});
    files::atomic_json(&out.join(MANIFEST), &manifest)?;
    let mut small = Vec::new();
    small_files(out, Path::new(""), &mut small)?;
    small.sort();
    let mut archive = tar::Builder::new(BufWriter::new(File::create(out.join(SMALL))?));
    for path in &small {
        archive.append_path_with_name(out.join(path), path)?;
    }
    archive.into_inner()?.flush()?;
    Ok(manifest)
}

/// Whether the kept frames of the packed set at `root` are, byte for byte, the
/// frames of the same rows of the set they were taken from, and every other
/// field of the two indexes the same.
fn same_as_source(root: &Path, manifest: &Manifest, index: &[u8]) -> Result<()> {
    let source = cache::locate(&manifest.source, &manifest.split)?;
    ensure!(
        source.fingerprint == manifest.fingerprint,
        "{} is no longer the set that was packed",
        manifest.source.display()
    );
    let theirs = std::fs::read(&source.index_path)?;
    ensure!(theirs.len() == index.len(), "the indexes differ in length");
    let (packed, frames) = (File::open(root.join(DATA))?, File::open(&source.data_path)?);
    let (mut ours, mut original) = (Vec::new(), Vec::new());
    for (row, (record, other)) in index
        .chunks_exact(32)
        .zip(theirs.chunks_exact(32))
        .enumerate()
    {
        ensure!(
            record[..16] == other[..16] && record[24..] == other[24..],
            "row {row} is another frame than the set's"
        );
        let offset = u64::from_le_bytes(record[16..24].try_into().expect("eight bytes"));
        if offset == ABSENT {
            continue;
        }
        let length = u32::from_le_bytes(record[24..28].try_into().expect("four bytes")) as usize;
        ours.resize(length, 0);
        original.resize(length, 0);
        packed.read_exact_at(&mut ours, offset)?;
        frames.read_exact_at(
            &mut original,
            u64::from_le_bytes(other[16..24].try_into().expect("eight bytes")),
        )?;
        ensure!(
            ours == original,
            "row {row}: the packed frame is not the set's"
        );
    }
    for name in [
        "meta.json",
        "card_structure.json",
        "card_dsl.bin",
        "card_dsl_back.bin",
        "token_dsl.bin",
    ] {
        let (ours, theirs) = (root.join(name), manifest.source.join(name));
        ensure!(
            ours.exists() == theirs.exists()
                && (!ours.exists() || std::fs::read(&ours)? == std::fs::read(&theirs)?),
            "{name} is not the set's"
        );
    }
    Ok(())
}

/// Check every packed set under `out` against its manifest: the hashes of its
/// frames and index, and every kept row inside the frames. With `sources`,
/// also against the set it was taken from, where that still lies: every kept
/// frame and the set's tables byte for byte.
///
/// # Errors
/// A file that is not what was packed.
pub fn verify(out: &Path, sources: bool) -> Result<Value> {
    let top = files::read_json(&out.join(MANIFEST))?;
    let mut checked = Vec::new();
    for set in top["sets"].as_array().context("the pack lists no sets")? {
        let name = set["name"].as_str().context("a set without a name")?;
        let root = out.join("sets").join(name);
        let manifest = manifest(&root)?;
        ensure!(
            files::sha256(&root.join(DATA))? == manifest.data_sha256
                && files::sha256(&root.join(INDEX))? == manifest.index_sha256,
            "{name}: the pack's frames or index are not what was packed"
        );
        let mut index = Vec::new();
        File::open(root.join(INDEX))?.read_to_end(&mut index)?;
        let mut kept = 0;
        for record in index.chunks_exact(32) {
            let offset = u64::from_le_bytes(record[16..24].try_into().expect("eight bytes"));
            let length = u64::from(u32::from_le_bytes(
                record[24..28].try_into().expect("four bytes"),
            ));
            if offset != ABSENT {
                ensure!(
                    offset
                        .checked_add(length)
                        .is_some_and(|end| end <= manifest.data_bytes),
                    "{name}: a kept row lies outside the frames"
                );
                kept += 1;
            }
        }
        ensure!(
            kept == manifest.kept,
            "{name}: {kept} rows kept, the manifest says {}",
            manifest.kept
        );
        if sources {
            same_as_source(&root, &manifest, &index)
                .with_context(|| format!("{name} against its set"))?;
        }
        checked.push(json!({"name": name, "kept": kept, "data_bytes": manifest.data_bytes, "same_as_set": sources}));
    }
    Ok(json!({"verified": checked}))
}
