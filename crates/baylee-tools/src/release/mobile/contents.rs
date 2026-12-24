//! Whether a signed package holds what was built, and only that.
use anyhow::{Context, Result, ensure};
use std::{fs::File, io::BufReader, io::Read, path::Path};
use zip::ZipArchive;

/// The files the SDK's signer adds for the key `baylee-release`. Its other
/// signature lies outside the archive's files.
const SIGNATURE: [&str; 3] = [
    "META-INF/MANIFEST.MF",
    "META-INF/BAYLEE-R.SF",
    "META-INF/BAYLEE-R.RSA",
];

/// Refuses a `signed` package that is not the `built` one: every file of it
/// under its name, in its order and byte by byte as it was packed, and
/// nothing else but the signature. The signer leaves out the entries `jar`
/// makes for directories, which hold nothing.
pub(super) fn only_signed(built: &Path, signed: &Path) -> Result<()> {
    let mut built = open(built)?;
    let mut signed = open(signed)?;
    let mut files = Vec::new();
    for index in 0..built.len() {
        if !built.by_index_raw(index)?.is_dir() {
            files.push(index);
        }
    }
    let mut files = files.into_iter();
    let mut added = 0;
    for index in 0..signed.len() {
        let after = signed.by_index_raw(index)?;
        let name = after.name()?.into_owned();
        if SIGNATURE.contains(&name.as_str()) {
            added += 1;
            continue;
        }
        let before = files
            .next()
            .context("the signed APK holds a file that was not built")?;
        let before = built.by_index_raw(before)?;
        ensure!(
            before.name()? == name
                && before.compression() == after.compression()
                && before.size() == after.size()
                && before.crc32() == after.crc32()
                && same(before, after)?,
            "the signed APK is not the one that was built"
        );
    }
    ensure!(
        files.next().is_none(),
        "the signed APK lacks a file that was built"
    );
    ensure!(
        added == SIGNATURE.len(),
        "the signed APK lacks a file of its signature"
    );
    Ok(())
}

fn open(apk: &Path) -> Result<ZipArchive<BufReader<File>>> {
    let file = File::open(apk).with_context(|| format!("reading {}", apk.display()))?;
    ZipArchive::new(BufReader::new(file)).context("the APK is no archive")
}

fn same(mut left: impl Read, mut right: impl Read) -> Result<bool> {
    let mut ours = vec![0; 65_536];
    let mut theirs = vec![0; 65_536];
    loop {
        let read = left.read(&mut ours)?;
        if read == 0 {
            return Ok(right.read(&mut theirs)? == 0);
        }
        if right.read_exact(&mut theirs[..read]).is_err() || ours[..read] != theirs[..read] {
            return Ok(false);
        }
    }
}
