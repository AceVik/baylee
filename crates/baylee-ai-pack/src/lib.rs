//! A G3 FP32 release consists of eight fixed files. The archive stores unique
//! chunks in first-use order, then a JSON manifest, its little-endian u32
//! length, and the eight-byte format magic. All offsets are derived.
//!
//! Ship the manifest SHA-256 through a separate trusted channel. A hash
//! supplied alongside an untrusted download cannot authorize that download.
//! Graphs are opaque bytes. This crate checks export declarations and content
//! identity without running a graph or certifying the behaviour of its author.

use std::fs;
use std::io::{BufWriter, Read, Seek, Write};
use std::path::Path;

use anyhow::{Result, ensure};
use serde::Serialize;
use sha2::{Digest, Sha256};

mod archive;
mod build;
mod export;
mod storage;
#[cfg(test)]
mod tests;

pub use archive::copy_verified_file;

/// Upper bound for the complete download, including manifest and footer.
pub const MAX_PACK_BYTES: u64 = 6 * 1024 * 1024 * 1024;
const MAGIC: &[u8; 8] = b"BAYG3PK1";
const FOOTER: u64 = 12;
const MAX_MANIFEST: usize = 16 * 1024 * 1024;
const MAX_CHUNKS: usize = 120_000;
const MIN_CHUNK: usize = 32 * 1024;
const MAX_CHUNK: usize = 512 * 1024;
const GRAPH: u64 = 2 * 1024 * 1024 * 1024;
const FILES: [(&str, u64); 8] = [
    ("model.onnx.json", 1024 * 1024),
    ("card_structure.json", 256 * 1024 * 1024),
    ("model.k0.onnx", GRAPH),
    ("model.k3.onnx", GRAPH),
    ("model.k5.onnx", GRAPH),
    ("model.k7.onnx", GRAPH),
    ("model.k11.onnx", GRAPH),
    ("model.onnx", GRAPH),
];

/// Exact identity of a file in the installed export.
#[derive(Clone, Debug, Serialize, PartialEq, Eq)]
pub struct FileSummary {
    /// Fixed release filename.
    pub name: String,
    /// Exact byte count.
    pub bytes: u64,
    /// Lowercase hex SHA-256 of the original file bytes.
    pub sha256: String,
}

/// Receipt for a newly packed or fully verified export.
#[derive(Clone, Debug, Serialize, PartialEq, Eq)]
pub struct PackSummary {
    /// Pin this lowercase hex SHA-256 independently of the archive.
    pub manifest_sha256: String,
    /// Complete download size, including manifest and footer.
    pub pack_bytes: u64,
    /// Installed size including the separate default graph.
    pub unpacked_bytes: u64,
    /// Number of chunks stored after deduplication.
    pub unique_chunks: usize,
    /// Installed content in canonical order.
    pub files: Vec<FileSummary>,
}

fn digest(data: &[u8]) -> String {
    hex(&Sha256::digest(data))
}

fn hex(data: &[u8]) -> String {
    const DIGITS: &[u8] = b"0123456789abcdef";
    let mut output = String::with_capacity(data.len() * 2);
    for &byte in data {
        output.push(char::from(DIGITS[usize::from(byte >> 4)]));
        output.push(char::from(DIGITS[usize::from(byte & 15)]));
    }
    output
}

fn valid_hash(value: &str) -> bool {
    value.len() == 64
        && value
            .bytes()
            .all(|b| b.is_ascii_digit() || matches!(b, b'a'..=b'f'))
}

/// Pack only the eight inference files from a trusted local export. Siblings
/// such as checkpoints, logs and other precisions are never opened.
///
/// # Errors
/// Refuses existing output, invalid declarations, nonregular inputs, size
/// violations, mismatched default graph, and I/O errors.
pub fn pack(source_dir: &Path, destination: &Path) -> Result<PackSummary> {
    ensure!(
        fs::symlink_metadata(source_dir)?.is_dir(),
        "invalid export directory"
    );
    let (guard, file) = storage::new_pack(destination)?;
    let mut output = BufWriter::new(file);
    let pin = build::write(source_dir, &mut output)?;
    output.flush()?;
    let mut file = output
        .into_inner()
        .map_err(std::io::IntoInnerError::into_error)?;
    file.sync_all()?;
    let archive = archive::Archive::open(&mut file, &pin)?;
    archive.check_export(&mut file, None)?;
    drop(file);
    guard.keep();
    Ok(archive.summary)
}

/// Verify every file against an independently pinned manifest, without
/// creating files. The source may be a file or a seekable memory/range reader.
///
/// # Errors
/// Refuses unpinned, malformed, oversized, truncated or modified packages.
pub fn verify<R: Read + Seek>(mut source: R, manifest_sha256: &str) -> Result<PackSummary> {
    let archive = archive::Archive::open(&mut source, manifest_sha256)?;
    archive.check_export(&mut source, None)?;
    archive.graphs(&mut source, None)?;
    Ok(archive.summary)
}

/// Install in a new private directory under a trusted caller-controlled
/// parent. Stage verified files beside the target and publish by one rename.
///
/// # Errors
/// Refuses an existing destination, verification failure or I/O error.
/// On failure no partial export is published.
pub fn unpack<R: Read + Seek>(
    mut source: R,
    manifest_sha256: &str,
    destination: &Path,
) -> Result<PackSummary> {
    let archive = archive::Archive::open(&mut source, manifest_sha256)?;
    let stage = storage::Stage::new(destination)?;
    archive.check_export(&mut source, Some(stage.path()))?;
    archive.graphs(&mut source, Some(stage.path()))?;
    stage.publish(destination)?;
    Ok(archive.summary)
}
