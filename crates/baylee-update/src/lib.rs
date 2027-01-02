//! The desktop client's updater (#326), without the client.
//!
//! Everything here is plain Rust with no renderer, so every decision the
//! updater makes is tested on whichever machine runs the tests, for every
//! system it serves:
//!
//! - [`version`]: which release is newer (semver precedence, pre-releases
//!   only for a pre-release build).
//! - [`release`]: GitHub's releases API, and which asset is this target's.
//! - [`sign`]: the Ed25519 signature over each archive, and the keys the
//!   client trusts.
//! - [`archive`]: unpacking a `.zip` or `.tar.gz` without leaving the
//!   staging directory, symlinks and executable bits kept.
//! - [`plan`]: which renames replace an installation, per system, as a pure
//!   function over names.
//! - [`apply`]: staging records, OS-backed mutation claims, and retryable
//!   legacy rename-journal recovery.
//! - [`launch`]: a permanent entry executable, immutable payloads, atomic
//!   activation and process lifetime coordination.
//! - [`translocation`]: where an app macOS runs from a read-only
//!   mount really is.
//! - [`relocate`]: "Move Baylee to Applications", copying the running app
//!   where updates may be installed.
//! - [`relaunch`]: "Restart now": a helper that starts the client again
//!   once the old one and its launcher have ended.
//! - [`question`]: `--help` and `--version`, which the launcher passes on to
//!   the client it would start.
//! - [`staging`]: the switch of a staging client, and its state folder.
//! - [`link`]: the running client's door for `baylee:` links, which a
//!   second launcher knocks on instead of opening a second window.
//! - [`check`]: the HTTP half: asking GitHub, downloading, verifying,
//!   staging.
//! - [`download`]: fetching an archive: resumable, retried with backoff,
//!   over several connections where the server honours ranges, pausable.
//! - [`progress`]: how far staging has got, and the meter that turns a
//!   download's bytes into a few readings a second.
//! - [`pace`]: when the next look is due: every hour, or soon and often
//!   while a gateway's word says that a release is coming.
//! - [`service`]: the thread that checks at start and at that pace, never
//!   with automatic checks off, and reports as it goes.
//!
//! The client (`baylee-client/src/update/`) runs [`check`] on a thread of
//! its own and [`launch::activate`] after its window has closed.
//! `docs/client/update.md` §"Updating" is the design; `docs/releasing.md`
//! §"Signing" the other end.

/// The version type every function here takes.
pub use semver::Version;

/// The public key type the signature checks take.
pub use ed25519_dalek::VerifyingKey;

#[cfg(test)]
extern crate self as baylee_update;
#[cfg(test)]
#[path = "../tests/support/mod.rs"]
mod support;

pub mod apply;
pub mod archive;
pub mod aside;
pub mod bootstrap;
pub mod check;
pub mod download;
pub mod launch;
pub mod link;
pub mod pace;
pub mod plan;
pub mod progress;
pub mod question;
pub mod relaunch;
pub mod release;
pub mod relocate;
pub mod service;
pub mod sign;
pub mod staging;
pub mod translocation;
pub mod version;
