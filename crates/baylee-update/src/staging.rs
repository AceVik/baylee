//! The switch that makes a start a staging client's (`docs/central-login.md`
//! §"Staging").
//!
//! The launcher reads it as well as the client: a staging client has a state folder of
//! its own, and with it its own lock, session and link door, so a live client of the
//! same installation may run beside it. It is read from the arguments of each start and
//! written into no record, because those are frozen (`bootstrap`).
//!
//! That folder holds no downloaded generation. So a staging client is always the one its
//! package brought, and no update of live's reaches it.

use crate::apply::Install;
use std::ffi::OsString;
use std::io;
use std::path::Path;

/// The switch, spelled exactly so.
pub const FLAG: &str = "--staging";

/// The state folder beside live's `baylee`.
pub const FOLDER: &str = "baylee-staging";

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
pub(crate) fn beside(mut install: Install) -> io::Result<Install> {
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
