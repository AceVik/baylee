//! Compile the authored starter with the same typed schema used by the editor.
#![forbid(unsafe_code)]

#[path = "src/content/schema.rs"]
mod schema;

use baylee_world_protocol::{Exit, Point, Zone};
use schema::{Package, ZoneSpec};
use std::{env, fs, path::PathBuf};

fn read<T: serde::de::DeserializeOwned>(path: &str) -> T {
    println!("cargo:rerun-if-changed={path}");
    let source = fs::read(path).unwrap_or_else(|e| panic!("{path}: {e}"));
    assert!(
        source.len() <= schema::MAX_PACK_BYTES,
        "{path} is too large"
    );
    serde_json::from_slice(&source).unwrap_or_else(|e| panic!("{path}: {e}"))
}

// The original three-region source stays a deployable v2 package. Mirror
// the western gates into its eastern boundary for the compiled v3 world.
fn east_gate(from: Zone, to: Zone, neighbor: &ZoneSpec) -> Exit {
    let west = neighbor
        .exits
        .iter()
        .find(|exit| exit.to == from)
        .unwrap_or_else(|| panic!("missing westbound trail from {to:?} to {from:?}"));
    let reflect = |p: Point| {
        assert!(p.in_bounds() && p.x < 0, "invalid west gate in {to:?}");
        Point { x: -p.x, z: p.z }
    };
    Exit {
        at: reflect(west.at),
        to,
        edge: reflect(west.edge),
    }
}

fn main() {
    println!("cargo:rerun-if-changed=src/content/schema.rs");
    let mut starter: Package = read("content/sonnenhain.json");
    assert_eq!(starter.version, 2);
    let meadow = read("content/meadow.json");
    let fen = read("content/fen.json");
    starter
        .town
        .exits
        .push(east_gate(Zone::Town, Zone::Meadow, &meadow));
    starter
        .forest
        .exits
        .push(east_gate(Zone::Forest, Zone::Fen, &fen));
    starter.version = 3;
    starter.meadow = Some(meadow);
    starter.fen = Some(fen);
    starter.ridge = Some(read("content/ridge.json"));
    starter.capital = Some(read("content/capital.json"));
    starter.harbor = Some(read("content/harbor.json"));
    let json = serde_json::to_vec(&starter).expect("compact editor package");
    assert!(
        json.len() <= schema::MAX_PACK_BYTES,
        "starter exceeds editor limit"
    );
    let bytes = starter.binary().expect("starter exceeds binary pack limit");
    let out = PathBuf::from(env::var_os("OUT_DIR").expect("Cargo build directory"));
    fs::write(out.join("sonnenhain.bayworld"), bytes).expect("write binary starter world");
}
