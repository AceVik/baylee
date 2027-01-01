//! The signer only reads a flat set of eight regular files. It never uses
//! paths, names, lengths or hashes supplied by a staging manifest.

use super::{Error, MANIFEST, PLANE_CATALOG, Result};
use baylee_media::{Catalog, Scene, hex};
use std::{
    fs::{self, File},
    io::{Read, Write},
    path::{Path, PathBuf},
};

const NAMES: [&str; 8] = [
    "world.avif",
    "world.mp4",
    "world-mobile.avif",
    "world-mobile.mp4",
    "tavern.avif",
    "tavern.mp4",
    "tavern-mobile.avif",
    "tavern-mobile.mp4",
];

pub(super) fn sources() -> Result<PathBuf> {
    let mut root = Path::new(env!("CARGO_MANIFEST_DIR"))
        .parent()
        .ok_or(Error::Files)?
        .to_owned();
    for part in ["baylee-client-table", "src", "vista", "loops"] {
        root.push(part);
        directory(&root)?;
    }
    Ok(root)
}

fn directory(dir: &Path) -> Result<()> {
    if !dir.symlink_metadata()?.is_dir() {
        return Err(Error::Files);
    }
    Ok(())
}

pub(super) fn read(path: &Path, max: usize) -> Result<Vec<u8>> {
    let info = path.symlink_metadata()?;
    if !info.is_file() || info.len() > max as u64 {
        return Err(Error::Files);
    }
    let file = File::open(path)?;
    let opened = file.metadata()?;
    if !opened.is_file() || opened.len() != info.len() {
        return Err(Error::Files);
    }
    #[cfg(unix)]
    {
        use std::os::unix::fs::MetadataExt;
        if info.dev() != opened.dev() || info.ino() != opened.ino() {
            return Err(Error::Files);
        }
    }
    let mut bytes = Vec::with_capacity(info.len() as usize + 1);
    file.take(info.len() + 1).read_to_end(&mut bytes)?;
    if bytes.len() as u64 != info.len() {
        return Err(Error::Files);
    }
    Ok(bytes)
}

pub(super) fn write_new(path: &Path, bytes: &[u8]) -> Result<()> {
    let mut out = File::create_new(path)?;
    out.write_all(bytes)?;
    out.sync_all()?;
    Ok(())
}

fn movie(path: &Path, expected: Scene) -> Result<Vec<u8>> {
    if !(1..=32 * 1024 * 1024).contains(&expected.length) {
        return Err(Error::Files);
    }
    let data = read(path, expected.length as usize)?;
    if !expected.matches(&data) {
        return Err(Error::Mismatch);
    }
    Ok(data)
}

fn names(catalog: &Catalog) -> [String; 8] {
    std::array::from_fn(|i| {
        let extension = if i % 2 == 0 { "avif" } else { "mp4" };
        format!("{}.{extension}", hex(&catalog.scenes[i].digest))
    })
}

pub(super) fn prepare(source: &Path, dir: &Path, catalog: &Catalog) -> Result<()> {
    directory(source)?;
    // Enumerate the original spellings even on case-insensitive filesystems.
    // The Rust sources beside the movies are never part of a publication.
    let mut missing = NAMES.to_vec();
    for entry in source.read_dir()? {
        let name = entry?.file_name();
        missing.retain(|&expected| name != expected);
    }
    if !missing.is_empty() {
        return Err(Error::Files);
    }
    // Authenticate every movie before creating any output. Copy the very
    // bytes checked below, without reopening the source after validation.
    let movies = NAMES
        .into_iter()
        .zip(catalog.scenes)
        .map(|(name, scene)| movie(&source.join(name), scene))
        .collect::<Result<Vec<_>>>()?;
    fs::create_dir(dir)?;
    for (name, bytes) in names(catalog).into_iter().zip(movies) {
        write_new(&dir.join(name), &bytes)?;
    }
    validate(dir, catalog, false)
}

pub(super) fn validate(dir: &Path, catalog: &Catalog, signed: bool) -> Result<()> {
    directory(dir)?;
    let names = names(catalog);
    let mut count = 0;
    for entry in dir.read_dir()? {
        let entry = entry?;
        let name = entry.file_name();
        if !entry.file_type()?.is_file()
            || !(names.iter().any(|expected| name == expected.as_str())
                || signed
                    && (name == MANIFEST
                        || name == PLANE_CATALOG
                        || name == baylee_media::STICKER_CATALOG))
        {
            return Err(Error::Files);
        }
        count += 1;
    }
    if count != names.len() + 3 * usize::from(signed) {
        return Err(Error::Files);
    }
    for (name, scene) in names.into_iter().zip(catalog.scenes) {
        movie(&dir.join(name), scene)?;
    }
    Ok(())
}
