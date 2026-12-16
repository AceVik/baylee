//! The Mana-AI's net: given a payment situation in its fixed shape and the
//! payments that are legal, a score for each (`MANA-AI-PLAN`).
//!
//! It never decides what *can* be paid: the candidates come from the caller,
//! which got them from the engine or the planner. It decides only which of
//! them to make.
//!
//! Everything is integer arithmetic on bytes, 32-bit sums and shifts, so the
//! trainer's forward pass, a native build and a wasm build give the same
//! scores bit for bit ([`Net::scores`] is the definition; the trainer's
//! `tools/trainer/mana_jax/model.py` repeats it). There is no softmax and no
//! normalisation for that reason: a token is a clamped sum of its inputs,
//! and a set is the clamped sum of its tokens.
//!
//! Version 2 (`mana4-shard-v2`, `BMN2`) is [`shape2`] and [`net2`]: static
//! payability inputs, a monotone head M and a free head F, and a lexicographic
//! pick. Version 1 stays for the shards of harvest round 2.
//!
//! This crate also owns the shape ([`shape`]), which the labeler writes rows
//! in (`baylee_train::mana4`).

pub mod fast;
pub mod model;
pub mod options;
pub mod options_fast;
pub mod shape;
pub mod shape2;
pub mod shape3;

mod net;
pub mod net2;
pub mod net3;

pub use net::{Candidate, Error, FLAG_READS_PLANNER, Net, Situation};
