//! The switch that makes a start a staging client's (`docs/central-login.md`
//! §"Staging").
//!
//! The launcher reads it as well as the client: a staging client has a state folder of
//! its own, and with it its own lock, session and link door, so a live client of the
//! same installation may run beside it. It is read from the arguments of each start and
//! written into no record, because those are frozen (`bootstrap`).
//!
//! Only a staging start looks at this folder's generations.

mod index;
pub use index::{Index, LINUX, MAC, Package, Pin, Signed, build, index_name, version};

use crate::apply::Install;
use std::ffi::OsString;
use std::io;
use std::path::Path;

/// The switch, spelled exactly so.
pub const FLAG: &str = "--staging";

/// The state folder beside live's `baylee`.
pub const FOLDER: &str = "baylee-staging";

/// Name of the staging bundle, including inside a generation.
pub const BUNDLE: &str = "Baylee Staging.app";

/// Only quick desktop packages carry this stamp. Never read it at run time.
pub const STAMP: Option<&str> = option_env!("BAYLEE_STAGING_VERSION");

/// The version before the first staging build, for an ordinary package
/// explicitly started on staging.
pub const FIRST: &str = "0.0.0-staging.0";

/// The public pin installed by `cargo dev staging client` for starting an
/// ordinary package with the switch. Quick packages always use their own.
///
/// # Errors
/// No per-user state folder.
pub fn public_file() -> io::Result<std::path::PathBuf> {
    Ok(crate::launch::state_root()?.join(FOLDER).join("client.pub"))
}

/// Only called after this start has chosen staging.
///
/// # Errors
/// No staging trust anchor has been provisioned.
pub fn pinned() -> io::Result<Pin> {
    let pin = match option_env!("BAYLEE_STAGING_PUBLIC") {
        Some(key) => Pin::parse(key),
        None => public_file()
            .and_then(std::fs::read_to_string)
            .and_then(|text| Pin::parse(&text)),
    };
    pin.map_err(|error| io::Error::new(error.kind(), format!("{error}. {RESET_PIN}")))
}

/// Instructions for a missing or changed staging pin.
pub const RESET_PIN: &str = "Verify client_key in ~/.config/baylee/staging.toml with the operator, move aside baylee-staging/client.pub in your state directory if present, then run cargo dev staging client (docs/staging.md).";

/// The name inside a generation is independent of any rename of the original.
pub(crate) fn program(install: &Install) -> &'static str {
    if install.os == crate::plan::Os::MacOs && separate(install) {
        BUNDLE
    } else {
        install.os.program()
    }
}

/// Only a managed staging installation can receive a staging archive.
#[must_use]
pub fn separate(install: &Install) -> bool {
    install
        .state
        .as_deref()
        .and_then(Path::parent)
        .and_then(Path::file_name)
        .is_some_and(|name| name == FOLDER)
}

/// Whether these arguments ask for staging. Only what stands before a `baylee:` link
/// counts: the system puts a link behind the command it registered, and nothing a link
/// brings along may choose the servers.
#[must_use]
pub fn asked(args: &[OsString]) -> bool {
    args.iter()
        .take_while(|arg| crate::link::among(std::slice::from_ref(*arg)).is_none())
        .any(|arg| arg == FLAG)
}

/// [`asked`], and takes the switch out of the arguments. One behind a link stays, and
/// is refused there like any other argument nobody knows.
pub fn take(args: &mut Vec<OsString>) -> bool {
    let asked = asked(args);
    let mut behind = false;
    args.retain(|arg| {
        behind |= crate::link::among(std::slice::from_ref(arg)).is_some();
        behind || arg != FLAG
    });
    asked
}

/// The same installation with staging's state folder in the place of live's.
///
/// # Errors
/// It has no state folder of live's shape. Going on in that one would share it.
pub fn beside(mut install: Install) -> io::Result<Install> {
    let state = install.state.as_deref().and_then(|state| {
        let root = state.parent().and_then(Path::parent)?;
        Some(root.join(FOLDER).join(state.file_name()?))
    });
    install.state = Some(state.ok_or_else(|| io::Error::other("no state folder for staging"))?);
    Ok(install)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::plan::Os;

    fn args(list: &[&str]) -> Vec<OsString> {
        list.iter().map(OsString::from).collect()
    }

    #[test]
    fn only_the_switch_itself_and_never_from_behind_a_link() {
        for (list, staging, rest) in [
            (&["--staging"][..], true, &[][..]),
            (&["--console", "--staging"], true, &["--console"]),
            (&["--staging", "baylee://open"], true, &["baylee://open"]),
            (&["--staging", "--staging"], true, &[]),
            (&[], false, &[]),
            (&["baylee://staging"], false, &["baylee://staging"]),
            (
                &["BAYLEE://open", "--staging"],
                false,
                &["BAYLEE://open", "--staging"],
            ),
            (&["--Staging"], false, &["--Staging"]),
            (&["--staging=1"], false, &["--staging=1"]),
        ] {
            let mut given = args(list);
            assert_eq!(asked(&given), staging, "{list:?}");
            assert_eq!(take(&mut given), staging, "{list:?}");
            assert_eq!(given, args(rest), "{list:?}");
        }
    }

    #[test]
    fn staging_keeps_its_state_beside_lives() {
        let live = Install {
            state: Some("/state/baylee/0a1b".into()),
            os: Os::Linux,
            base: "/opt/baylee".into(),
            program: "baylee-client".into(),
        };
        let staging = beside(live.clone()).unwrap();
        assert_eq!(
            staging.state.as_deref(),
            Some(Path::new("/state/baylee-staging/0a1b"))
        );
        assert_ne!(
            crate::link::Door::keyed(
                Path::new("/state"),
                staging.stage().as_os_str().as_encoded_bytes()
            ),
            crate::link::Door::keyed(
                Path::new("/state"),
                live.stage().as_os_str().as_encoded_bytes()
            ),
            "each answers its own links"
        );
        let nowhere = Install {
            state: None,
            ..live
        };
        assert!(beside(nowhere).is_err());
    }
}
