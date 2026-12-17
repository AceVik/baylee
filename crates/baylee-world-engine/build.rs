//! Compile the authored starter with the same typed schema used by the editor.
#![forbid(unsafe_code)]

#[path = "src/content/schema.rs"]
mod schema;

use baylee_world_protocol::{Exit, Footprint, Npc, Point, Prop, Zone};
use schema::{EnemyTier, Loot, Package, Patrol, Profile, ZoneSpec};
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
// the western gates into its eastern boundary before widening the wilderness.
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

// Additive files may populate the new land but never move the original
// checkpoints, replace existing residents or override a region's boundaries.
#[derive(Default, serde::Deserialize)]
#[serde(default, deny_unknown_fields)]
struct District {
    scenery: Vec<Prop>,
    obstacles: Vec<Footprint>,
    npcs: Vec<Npc>,
    profiles: Vec<Profile>,
    patrols: Vec<Patrol>,
    tiers: Vec<EnemyTier>,
    loot: Vec<Loot>,
}

fn expand(area: &mut ZoneSpec, zone: Zone, path: &str) {
    // Keep the arrival and explicit-travel points. Only a walker taking
    // the long route crosses when they reach the new edge of the region.
    let extension = zone.radius() - area.radius();
    for gate in &mut area.exits {
        let edge = &mut gate.edge;
        if gate.at.x == edge.x && gate.at.z != edge.z {
            edge.z += extension * edge.z.signum();
        } else if gate.at.z == edge.z && gate.at.x != edge.x {
            edge.x += extension * edge.x.signum();
        } else {
            panic!("expected an axial road from {zone:?} to {:?}", gate.to);
        }
    }
    let extra: District = read(path);
    area.scenery.extend(extra.scenery);
    area.obstacles.extend(extra.obstacles);
    area.npcs.extend(extra.npcs);
    area.profiles.extend(extra.profiles);
    area.patrols.extend(extra.patrols);
    area.tiers.extend(extra.tiers);
    area.loot.extend(extra.loot);
}

fn starter() -> Package {
    let mut starter: Package = read("content/sonnenhain.json");
    assert_eq!(starter.version, 2);
    let mut meadow = read("content/meadow.json");
    let mut fen = read("content/fen.json");
    let mut ridge: ZoneSpec = read("content/ridge.json");
    let mut capital: ZoneSpec = read("content/capital.json");
    starter
        .town
        .exits
        .push(east_gate(Zone::Town, Zone::Meadow, &meadow));
    starter
        .forest
        .exits
        .push(east_gate(Zone::Forest, Zone::Fen, &fen));
    expand(
        &mut starter.forest,
        Zone::Forest,
        "content/forest-outer.json",
    );
    expand(&mut meadow, Zone::Meadow, "content/meadow-outer.json");
    expand(&mut fen, Zone::Fen, "content/fen-outer.json");
    expand(&mut ridge, Zone::Ridge, "content/ridge-outer.json");
    ridge.exits.extend([
        Exit {
            at: Point { x: 0, z: -450 },
            edge: Point { x: 0, z: -475 },
            to: Zone::Frost,
        },
        Exit {
            at: Point { x: 450, z: 0 },
            edge: Point { x: 475, z: 0 },
            to: Zone::Bloom,
        },
    ]);
    capital.exits.push(Exit {
        at: Point { x: 210, z: 0 },
        edge: Point { x: 235, z: 0 },
        to: Zone::Summit,
    });
    starter.version = 4;
    starter.meadow = Some(meadow);
    starter.fen = Some(fen);
    starter.ridge = Some(ridge);
    starter.capital = Some(capital);
    starter.harbor = Some(read("content/harbor.json"));
    starter.frost = Some(read("content/frost.json"));
    starter.gorge = Some(read("content/gorge.json"));
    starter.bloom = Some(read("content/bloom.json"));
    starter.summit = Some(read("content/summit.json"));
    starter
}

fn main() {
    println!("cargo:rerun-if-changed=src/content/schema.rs");
    let starter = starter();
    let json = serde_json::to_vec(&starter).expect("compact editor package");
    assert!(
        json.len() <= schema::MAX_PACK_BYTES,
        "starter exceeds editor limit"
    );
    let bytes = starter.binary().expect("starter exceeds binary pack limit");
    let out = PathBuf::from(env::var_os("OUT_DIR").expect("Cargo build directory"));
    fs::write(out.join("sonnenhain.bayworld"), bytes).expect("write binary starter world");
}
