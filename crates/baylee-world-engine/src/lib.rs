//! Adventure zone content and deterministic pedestrian simulation.
//!
//! The realm owns characters and progress. Workers receive only public actor
//! IDs and their positions. No movement step consults a clock, a network
//! connection, the filesystem or an unordered collection.

#![forbid(unsafe_code)]

mod content;
mod details;
mod geometry;
mod navigation;
mod simulation;

pub use content::{
    ContentError, Loot, MAX_PACK_BYTES, PackFormat, Profile, STARTER_PACK, World, ZoneSpec,
    pack_digest,
};
pub use geometry::Obstacle;
pub use simulation::{Motion, PATROL_STEP, Simulation, TICK_MILLIS, WALK_STEP, walk_step_bound};
