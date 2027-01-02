//! Packs `data/unbuilt.tsv` small enough to travel in every client.

use flate2::{Compression, write::DeflateEncoder};
use std::io::Write as _;
use std::path::PathBuf;
use std::{env, fs, io};

fn main() -> io::Result<()> {
    println!("cargo:rerun-if-changed=data/unbuilt.tsv");
    println!("cargo:rerun-if-changed=build.rs");
    let table: String = fs::read_to_string("data/unbuilt.tsv")?
        .lines()
        .filter(|line| !line.starts_with('#'))
        .flat_map(|line| [line, "\n"])
        .collect();
    let mut packed = DeflateEncoder::new(Vec::new(), Compression::best());
    packed.write_all(table.as_bytes())?;
    let out = PathBuf::from(env::var_os("OUT_DIR").ok_or(io::ErrorKind::NotFound)?);
    fs::write(out.join("unbuilt.deflate"), packed.finish()?)
}
