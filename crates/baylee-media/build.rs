//! Pin the checked-in fallback scenes by length and hash, without linking their bytes.

#![forbid(unsafe_code)]

use sha2::{Digest, Sha256};
use std::{
    env, fs,
    io::{self, BufRead, BufReader, Write},
    path::{Path, PathBuf},
};

const LOOPS: &str = "../baylee-client-table/src/vista/loops";
// Catalog::scene indexes these slots by tavern, mobile and HEVC, in that order.
const FILES: [&str; 8] = [
    "world.avif",
    "world.mp4",
    "world-mobile.avif",
    "world-mobile.mp4",
    "tavern.avif",
    "tavern.mp4",
    "tavern-mobile.avif",
    "tavern-mobile.mp4",
];

fn main() -> io::Result<()> {
    println!("cargo:rerun-if-changed=build.rs");
    let source = Path::new(env!("CARGO_MANIFEST_DIR")).join(LOOPS);
    let mut expression = Vec::new();
    writeln!(expression, "[")?;
    for name in FILES {
        println!("cargo:rerun-if-changed={LOOPS}/{name}");
        let path = source.join(name);
        let (length, digest) = fingerprint(&path)
            .map_err(|e| io::Error::new(e.kind(), format!("{}: {e}", path.display())))?;
        writeln!(
            expression,
            "Scene {{ length: 0x{:04x}_{:04x}, digest: {digest:?} }},",
            length >> 16,
            length & 0xffff,
        )?;
    }
    writeln!(expression, "]")?;
    let out = env::var_os("OUT_DIR").ok_or_else(|| io::Error::other("missing OUT_DIR"))?;
    fs::write(PathBuf::from(out).join("scenes.rs"), expression)
}

fn fingerprint(path: &Path) -> io::Result<(u32, [u8; 32])> {
    let metadata = fs::symlink_metadata(path)?;
    if !metadata.is_file() || !(1..=32 * 1024 * 1024).contains(&metadata.len()) {
        return Err(io::Error::new(
            io::ErrorKind::InvalidData,
            "expected a regular scene file of 1 byte to 32 MiB",
        ));
    }
    let mut reader = BufReader::with_capacity(64 * 1024, fs::File::open(path)?);
    let mut hash = Sha256::new();
    let mut length = 0;
    loop {
        let bytes = reader.fill_buf()?;
        let n = bytes.len();
        length += n as u64;
        if n == 0 || length > metadata.len() {
            break;
        }
        hash.update(bytes);
        reader.consume(n);
    }
    if length != metadata.len() {
        return Err(io::Error::other("scene length changed during build"));
    }
    Ok((length as u32, hash.finalize().into()))
}
