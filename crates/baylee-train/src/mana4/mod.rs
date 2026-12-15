//! The Mana-AI's labeler (`MANA-AI-PLAN`): what a seat can pay with, read off
//! the engine by tapping in forks.
//!
//! [`explore`] walks every multiset of mana taps the engine offers a seat at
//! one priority, as counts per class of interchangeable permanents, and
//! records at each what the engine then calls castable and activatable, the
//! seat's life and its permanents. Payments of a spell, and what each leaves
//! payable, are read from those nodes ([`Exploration::afterstate`]); nothing
//! here reads a rule itself.

mod encode;
mod encode2;
mod encode3;
mod explore;
mod resolve;

pub mod scenario;

/// The shard format of harvest round 2 (`mana4-shard-v1`), which `mana_data4` still reads.
pub mod v1 {
    pub use super::encode::{FORMAT, ROW_BYTES, layout};
}
pub use baylee_ai::mana::{DemandSpec, Facts, Features, StaticInput, X_GIVEN, demand};
pub use encode2::{
    CANDIDATES, CLASSES, Candidate, DEMANDS, Demand, FLAG_DOMINATED, FLAG_FRONT, FLAG_PLANNER,
    FORMAT, Fields, ROW_BYTES, context, input_twins_disagree, layout, row,
};
pub use encode3::{After, Candidate3, layout as layout3, row3};
pub use explore::{Class, Edge, Exploration, Limits, Node, TapKind, classes, explore};
pub use resolve::{Answers, Resolved, Stopped, resolve};
