//! Compile the authored starter with the same typed schema used by the editor.
#![forbid(unsafe_code)]

#[path = "src/content/schema.rs"]
mod schema;

use std::{env, fs, path::PathBuf};

fn main() {
    println!("cargo:rerun-if-changed=content/sonnenhain.json");
    println!("cargo:rerun-if-changed=src/content/schema.rs");
    let source = include_bytes!("content/sonnenhain.json");
    assert!(source.len() <= schema::MAX_PACK_BYTES);
    let starter: schema::Package = serde_json::from_slice(source).expect("starter world schema");
    let bytes = starter.binary().expect("starter exceeds binary pack limit");
    let out = PathBuf::from(env::var_os("OUT_DIR").expect("Cargo build directory"));
    fs::write(out.join("sonnenhain.bayworld"), bytes).expect("write binary starter world");
}
