//! The self-updating gateway with the real programs, run by `cargo dev joint`
//! (`docs/releasing.md` §"The joint test"): two packages built from one
//! commit, signed with a key made for the run and served on loopback.
//!
//! Every scenario has a database, a folder and a release page of its own, so
//! they run side by side, and fails when a process of its folder is left.

mod harness;
mod scenarios;
