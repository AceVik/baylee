//! What a LAN party's programs say to each other.
//!
//! ```text
//! guest's client ──TLS──▶ party program ◀──pipe── host's client
//!                              │
//!                              └──pipe── engine child, one per table
//! ```
//!
//! | Module | Between | Before the code is proven |
//! | --- | --- | --- |
//! | [`find`] | clients looking for a party, and the party program (UDP) | yes |
//! | [`door`] | a guest and the party program: the code exchange | yes |
//! | [`opening`] | a guest and the party program: the first bytes of every other connection | yes |
//! | [`room`] | a guest and the party program: chairs, decks, the party's state | no |
//! | [`host`] | the host's client and the party program, over the private pipe | private |
//! | [`table`] | the party program and a table's engine, over the private pipe | private |
//!
//! Both ends run the same release ([`Versions::same`]), so no message has an
//! older or a newer form and none tolerates a field it does not know.
//!
//! The host's rights are a pipe, not a flag: what only the host may ask is
//! [`host::Order`], which has no spelling on the network at all.
//!
//! This crate does no I/O, holds no secret for longer than a message, and
//! builds for the page. Everything that reads bytes from another person takes
//! a slice, checks its length first and never allocates more than the limits
//! in [`limits`] allow; [`hostile`] drives every one of those readers.
#![forbid(unsafe_code)]

mod bytes;
pub mod door;
pub mod find;
pub mod host;
pub mod hostile;
pub mod limits;
pub mod opening;
pub mod room;
pub mod table;
pub mod text;
mod versions;

pub use versions::Versions;

/// Bytes that are no message of ours. Whoever sent them is hung up on; there is
/// nothing in the answer to tell them why.
#[derive(Clone, Copy, Debug, PartialEq, Eq, thiserror::Error)]
#[error("not a message of this party")]
pub struct Broken;
