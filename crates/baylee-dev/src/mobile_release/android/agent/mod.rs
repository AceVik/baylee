//! An opt-in task of the release Mac: launchd starts the installed binary
//! every 15 minutes, and it builds, signs and hands over the APK of a
//! published release whose tag an allowed key signed
//! (`docs/mobile/agent.md` §"Optional: let the release Mac do it").
//!
//! The files behind the feature need the Mac. What decides does not, and is
//! compiled for the tests of every Unix host.
#[cfg(all(target_os = "macos", feature = "android-agent"))]
mod check;
mod children;
mod disk;
#[cfg(all(target_os = "macos", feature = "android-agent"))]
mod emulator;
#[cfg(all(target_os = "macos", feature = "android-agent"))]
mod follow;
#[cfg(all(target_os = "macos", feature = "android-agent"))]
mod github;
#[cfg(all(target_os = "macos", feature = "android-agent"))]
mod keychain;
mod launchd;
mod releases;
mod state;
mod tag;
mod watchdog;

#[cfg(all(target_os = "macos", feature = "android-agent"))]
pub use follow::Follow;
#[cfg(all(target_os = "macos", feature = "android-agent"))]
pub(super) use keychain::password;

use std::fmt;

/// A failure every further attempt would repeat.
#[derive(Debug)]
struct Stop(String);

impl fmt::Display for Stop {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.0)
    }
}

impl std::error::Error for Stop {}

pub(super) fn stop<T>(why: impl Into<String>) -> anyhow::Result<T> {
    Err(Stop(why.into()).into())
}
