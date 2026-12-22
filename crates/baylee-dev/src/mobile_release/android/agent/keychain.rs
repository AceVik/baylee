//! The release key's password in the login Keychain.
use super::state::say;
use anyhow::{Context, Result, ensure};
use std::ffi::OsString;

pub(in crate::mobile_release::android) fn password() -> Result<OsString> {
    say("waiting for Keychain approval");
    let entry = baylee_keyring::Entry::new("app.baylee.android.release", "baylee-release")
        .ok()
        .context("could not open the login Keychain")?;
    let pass = entry
        .get_password()
        .ok()
        .context("the Keychain did not give the agent the Android password")?;
    ensure!(!pass.is_empty(), "empty Android password");
    Ok(pass.into())
}
