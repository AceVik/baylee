//! Streaming content-defined chunking. Gear picks boundaries only. Every
//! deduplication decision and every integrity check uses SHA-256.

use std::collections::BTreeMap;
use std::fs::{self, File};
use std::io::{BufRead, BufReader, Read as _, Write};
use std::path::Path;

use anyhow::{Context as _, Result, ensure};
use sha2::{Digest, Sha256};

use super::archive::{Chunk, Entry, Manifest};
use super::{FILES, FOOTER, MAGIC, MAX_CHUNK, MAX_CHUNKS, MAX_MANIFEST, MAX_PACK_BYTES, MIN_CHUNK};

// A fixed table makes the cut points independent of machine, buffer length
// and file offset. The high 16 bits select one cut per ~64 KiB after MIN.
const GEAR: [u32; 256] = {
    let mut table = [0; 256];
    let mut state = 0x0123_4567_u32;
    let mut i = 0;
    while i < 256 {
        state = state.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
        table[i] = state;
        i += 1;
    }
    table
};

fn next_chunk(input: &mut impl BufRead, buffer: &mut Vec<u8>) -> Result<()> {
    buffer.clear();
    let mut gear = 0_u32;
    while buffer.len() < MAX_CHUNK {
        let available = input.fill_buf()?;
        if available.is_empty() {
            break;
        }
        let data = &available[..available.len().min(MAX_CHUNK - buffer.len())];
        let skip = MIN_CHUNK.saturating_sub(buffer.len()).min(data.len());
        let cut = data[skip..].iter().position(|&byte| {
            gear = (gear << 1).wrapping_add(GEAR[usize::from(byte)]);
            gear >> 16 == 0
        });
        let used = cut.map_or(data.len(), |i| skip + i + 1);
        buffer.extend_from_slice(&data[..used]);
        input.consume(used);
        if cut.is_some() {
            break;
        }
    }
    Ok(())
}

pub(super) fn write(dir: &Path, output: &mut impl Write) -> Result<String> {
    let mut manifest = Manifest {
        version: 1,
        chunks: Vec::new(),
        files: Vec::new(),
    };
    let mut seen = BTreeMap::new();
    let mut payload = 0_u64;
    let mut buffer = Vec::with_capacity(MAX_CHUNK);
    for (name, limit) in FILES {
        let path = dir.join(name);
        let meta = fs::symlink_metadata(&path).with_context(|| format!("reading {name}"))?;
        ensure!(
            meta.is_file() && (1..=limit).contains(&meta.len()),
            "invalid file or size for {name}"
        );
        let file = File::open(path)?;
        ensure!(file.metadata()?.is_file(), "not a regular file: {name}");
        let mut reader = BufReader::with_capacity(128 * 1024, file.take(meta.len() + 1));
        let mut hash = Sha256::new();
        let mut chunks = Vec::new();
        let mut bytes = 0_u64;
        loop {
            next_chunk(&mut reader, &mut buffer)?;
            if buffer.is_empty() {
                break;
            }
            bytes += u64::try_from(buffer.len())?;
            ensure!(bytes <= meta.len(), "{name} grew during packaging");
            hash.update(&buffer);
            let key: [u8; 32] = Sha256::digest(&buffer).into();
            let index = if let Some(&index) = seen.get(&key) {
                index
            } else {
                ensure!(
                    manifest.chunks.len() < MAX_CHUNKS,
                    "too many distinct chunks"
                );
                let index = u32::try_from(manifest.chunks.len())?;
                let len = u32::try_from(buffer.len())?;
                payload += u64::from(len);
                ensure!(payload <= MAX_PACK_BYTES, "oversized pack");
                output.write_all(&buffer)?;
                manifest.chunks.push(Chunk {
                    bytes: len,
                    sha256: super::hex(&key),
                });
                seen.insert(key, index);
                index
            };
            chunks.push(index);
        }
        ensure!(bytes == meta.len(), "{name} was truncated during packaging");
        manifest.files.push(Entry {
            name: name.to_owned(),
            bytes,
            sha256: super::hex(&hash.finalize()),
            chunks,
        });
    }
    let json = serde_json::to_vec(&manifest)?;
    ensure!(
        json.len() <= MAX_MANIFEST
            && payload + u64::try_from(json.len())? + FOOTER <= MAX_PACK_BYTES,
        "oversized pack index"
    );
    output.write_all(&json)?;
    output.write_all(&u32::try_from(json.len())?.to_le_bytes())?;
    output.write_all(MAGIC)?;
    Ok(super::digest(&json))
}
