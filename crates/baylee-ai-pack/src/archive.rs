//! Verify the pinned index first. Files are reconstructed from verified
//! chunks, checking the installed bytes as well as the stored payload.

use std::collections::BTreeSet;
use std::fs::File;
use std::io::{self, BufReader, Read, Seek, SeekFrom, Write as _};
use std::path::Path;

use anyhow::{Result, ensure};
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};

use super::{
    FILES, FOOTER, FileSummary, MAGIC, MAX_CHUNK, MAX_CHUNKS, MAX_MANIFEST, MAX_PACK_BYTES,
    MIN_CHUNK, PackSummary, digest, export, hex, storage, valid_hash,
};

#[derive(Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub(super) struct Chunk {
    pub bytes: u32,
    pub sha256: String,
}

#[derive(Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub(super) struct Entry {
    pub name: String,
    pub bytes: u64,
    pub sha256: String,
    pub chunks: Vec<u32>,
}

#[derive(Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub(super) struct Manifest {
    pub version: u8,
    pub chunks: Vec<Chunk>,
    pub files: Vec<Entry>,
}

impl Manifest {
    fn validate(&self, payload: u64) -> Result<Vec<u64>> {
        ensure!(
            self.version == 1 && self.files.len() == FILES.len(),
            "invalid G3 file set"
        );
        ensure!(
            (1..=MAX_CHUNKS).contains(&self.chunks.len()),
            "invalid chunk count"
        );
        let mut offsets = Vec::with_capacity(self.chunks.len());
        let mut hashes = BTreeSet::new();
        let mut position = 0;
        for chunk in &self.chunks {
            ensure!(
                (1..=MAX_CHUNK).contains(&(chunk.bytes as usize))
                    && valid_hash(&chunk.sha256)
                    && hashes.insert(&chunk.sha256),
                "invalid or duplicate chunk"
            );
            offsets.push(position);
            position += u64::from(chunk.bytes);
        }
        ensure!(position == payload, "truncated pack or trailing payload");
        let mut next = 0;
        for (file, (name, limit)) in self.files.iter().zip(FILES) {
            ensure!(
                file.name == name && (1..=limit).contains(&file.bytes) && valid_hash(&file.sha256),
                "invalid file record for {name}"
            );
            ensure!(
                u64::try_from(file.chunks.len())? <= file.bytes.div_ceil(MIN_CHUNK as u64),
                "too many references for {name}"
            );
            let mut size = 0;
            for (i, &id) in file.chunks.iter().enumerate() {
                let index = id as usize;
                ensure!(
                    index < self.chunks.len() && index <= next,
                    "invalid chunk order for {name}"
                );
                if index == next {
                    next += 1;
                }
                let bytes = self.chunks[index].bytes;
                ensure!(
                    i + 1 == file.chunks.len() || bytes as usize >= MIN_CHUNK,
                    "short interior chunk"
                );
                size += u64::from(bytes);
            }
            ensure!(file.bytes == size, "incorrect length for {name}");
        }
        ensure!(next == self.chunks.len(), "unreferenced chunk");
        let (default, k3) = (&self.files[7], &self.files[3]);
        ensure!(
            default.sha256 == k3.sha256 && default.chunks == k3.chunks,
            "model.onnx must be identical to model.k3.onnx"
        );
        Ok(offsets)
    }
}

/// Stream one named release file to a browser or mobile staging store. This
/// checks the pinned manifest, metadata, catalog and selected file only. Use
/// [`crate::verify`] to check every graph. No local filesystem is needed.
///
/// **Consume or publish the output only after success.** An error may leave
/// partial bytes in the writer. Discard that staging object on any error.
///
/// # Errors
/// Refuses unknown names, invalid declarations, digest failures and I/O errors.
pub fn copy_verified_file<R: Read + Seek, W: io::Write>(
    mut source: R,
    manifest_sha256: &str,
    name: &str,
    mut output: W,
) -> Result<FileSummary> {
    let archive = Archive::open(&mut source, manifest_sha256)?;
    let Some(index) = FILES.iter().position(|&(file, _)| file == name) else {
        anyhow::bail!("unknown G3 release file");
    };
    archive.check_export(&mut source, None)?;
    let mut stream = archive.stream(&mut source, None, index)?;
    while stream.load()? {
        output.write_all(&stream.block)?;
    }
    stream.finish()?;
    output.flush()?;
    Ok(archive.summary.files[index].clone())
}

pub(super) struct Archive {
    manifest: Manifest,
    offsets: Vec<u64>,
    pub summary: PackSummary,
}

impl Archive {
    pub(super) fn open(source: &mut (impl Read + Seek), pin: &str) -> Result<Self> {
        ensure!(valid_hash(pin), "expected a lowercase manifest SHA-256");
        let pack_bytes = source.seek(SeekFrom::End(0))?;
        ensure!(
            (FOOTER..=MAX_PACK_BYTES).contains(&pack_bytes),
            "invalid pack size"
        );
        source.seek(SeekFrom::Start(pack_bytes - FOOTER))?;
        let mut len = [0; 4];
        let mut magic = [0; 8];
        source.read_exact(&mut len)?;
        source.read_exact(&mut magic)?;
        let len = u32::from_le_bytes(len);
        ensure!(
            &magic == MAGIC
                && (1..=MAX_MANIFEST).contains(&(len as usize))
                && u64::from(len) < pack_bytes - FOOTER,
            "invalid G3 pack footer"
        );
        let payload = pack_bytes - FOOTER - u64::from(len);
        source.seek(SeekFrom::Start(payload))?;
        let mut json = vec![0; len as usize];
        source.read_exact(&mut json)?;
        ensure!(digest(&json) == pin, "manifest SHA-256 mismatch");
        let manifest: Manifest = serde_json::from_slice(&json)?;
        let offsets = manifest.validate(payload)?;
        let summary = PackSummary {
            manifest_sha256: pin.to_owned(),
            pack_bytes,
            unpacked_bytes: manifest.files.iter().map(|f| f.bytes).sum(),
            unique_chunks: offsets.len(),
            files: manifest
                .files
                .iter()
                .map(|f| FileSummary {
                    name: f.name.clone(),
                    bytes: f.bytes,
                    sha256: f.sha256.clone(),
                })
                .collect(),
        };
        Ok(Self {
            manifest,
            offsets,
            summary,
        })
    }

    fn stream<'a, R: Read + Seek>(
        &'a self,
        source: &'a mut R,
        dir: Option<&Path>,
        index: usize,
    ) -> Result<Stream<'a, R>> {
        let output = dir
            .map(|path| storage::create_file(&path.join(FILES[index].0)))
            .transpose()?;
        Ok(Stream {
            source,
            output,
            archive: self,
            file: &self.manifest.files[index],
            next: 0,
            position: None,
            hash: Sha256::new(),
            block: Vec::new(),
            consumed: 0,
        })
    }

    pub(super) fn check_export(
        &self,
        source: &mut (impl Read + Seek),
        dir: Option<&Path>,
    ) -> Result<()> {
        let mut metadata = self.stream(source, dir, 0)?;
        let structure = export::metadata(BufReader::new(&mut metadata))?;
        metadata.finish()?;
        let mut catalog = self.stream(source, dir, 1)?;
        export::catalog(BufReader::new(&mut catalog), &structure)?;
        catalog.finish()
    }

    pub(super) fn graphs(&self, source: &mut (impl Read + Seek), dir: Option<&Path>) -> Result<()> {
        for index in 2..FILES.len() {
            // The default has exactly K3's recipe and digest. Still install
            // it as an independent file so future writes cannot affect K3.
            if index == 7 && dir.is_none() {
                continue;
            }
            let mut stream = self.stream(source, dir, index)?;
            while stream.load()? {}
            stream.finish()?;
        }
        Ok(())
    }
}

struct Stream<'a, R> {
    source: &'a mut R,
    output: Option<File>,
    archive: &'a Archive,
    file: &'a Entry,
    next: usize,
    position: Option<u64>,
    hash: Sha256,
    block: Vec<u8>,
    consumed: usize,
}

impl<R: Read + Seek> Stream<'_, R> {
    fn load(&mut self) -> io::Result<bool> {
        let Some(&id) = self.file.chunks.get(self.next) else {
            return Ok(false);
        };
        let chunk = &self.archive.manifest.chunks[id as usize];
        let offset = self.archive.offsets[id as usize];
        if self.position != Some(offset) {
            self.source.seek(SeekFrom::Start(offset))?;
        }
        self.block.resize(chunk.bytes as usize, 0);
        self.source.read_exact(&mut self.block)?;
        if digest(&self.block) != chunk.sha256 {
            return Err(io::Error::new(
                io::ErrorKind::InvalidData,
                "chunk SHA-256 mismatch",
            ));
        }
        self.hash.update(&self.block);
        if let Some(output) = &mut self.output {
            output.write_all(&self.block)?;
        }
        self.next += 1;
        self.position = Some(offset + u64::from(chunk.bytes));
        self.consumed = 0;
        Ok(true)
    }

    fn finish(self) -> Result<()> {
        ensure!(
            self.next == self.file.chunks.len() && hex(&self.hash.finalize()) == self.file.sha256,
            "file SHA-256 mismatch for {}",
            self.file.name
        );
        if let Some(output) = self.output {
            output.sync_all()?;
        }
        Ok(())
    }
}

impl<R: Read + Seek> Read for Stream<'_, R> {
    fn read(&mut self, out: &mut [u8]) -> io::Result<usize> {
        if out.is_empty() || (self.consumed == self.block.len() && !self.load()?) {
            return Ok(0);
        }
        let n = (&self.block[self.consumed..]).read(out)?;
        self.consumed += n;
        Ok(n)
    }
}
