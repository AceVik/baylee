//! The gateway token from a file of the operator's, for a gateway without the
//! web console: `BAYLEE_CENTRAL_TOKEN_FILE`, or `central-token` in the state
//! directory of a gateway that starts its parts itself.
//!
//! It is taken exactly as one pasted into the console is (`link::link_with`),
//! while the gateway runs too, so nobody has to restart it. The file must be
//! its owner's alone: a token in it opens this gateway's sign-ins. What the
//! console did later than the file was written stands, the removal of the link
//! included, over a restart too: only a file written anew links again.

use std::io::Read as _;
use std::path::{Path, PathBuf};
use std::time::{Duration, UNIX_EPOCH};

use baylee_account::owner;
use zeroize::Zeroizing;

use crate::Shared;

/// How often the file is looked for.
const LOOK_EVERY: Duration = Duration::from_secs(10);
/// `bgt_`, 64 digits and what an editor adds.
const MOST_BYTES: u64 = 256;
/// Its name in the state directory.
const NAME: &str = "central-token";

/// Where a token is looked for, if anywhere.
pub(crate) fn token_file() -> Option<PathBuf> {
    let named = |name| std::env::var_os(name).filter(|value| !value.is_empty());
    named("BAYLEE_CENTRAL_TOKEN_FILE")
        .map(PathBuf::from)
        .or_else(|| {
            named(baylee_companions::wire::SUPERVISED_STATE_VAR)
                .map(|state| Path::new(&state).join(NAME))
        })
}

/// The file's words and when it was written, in Unix seconds; `None` where
/// there is none.
fn read(path: &Path) -> Result<Option<(Zeroizing<String>, i64)>, String> {
    let failed = |e: std::io::Error| format!("{}: {e}", path.display());
    let file = match std::fs::File::open(path) {
        Ok(file) => file,
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => return Ok(None),
        Err(e) => return Err(failed(e)),
    };
    // Of the opened file, so that nobody swaps it between look and read.
    let about = file.metadata().map_err(failed)?;
    if !about.is_file() {
        return Err(format!("{} is no file", path.display()));
    }
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt as _;
        if about.permissions().mode() & 0o077 != 0 {
            return Err(format!(
                "{0} can be read by others, so the token in it is not used: chmod 600 {0}",
                path.display()
            ));
        }
    }
    let written = about
        .modified()
        .ok()
        .and_then(|at| at.duration_since(UNIX_EPOCH).ok())
        .and_then(|at| i64::try_from(at.as_secs()).ok())
        .unwrap_or(0);
    let mut text = Zeroizing::new(String::new());
    file.take(MOST_BYTES)
        .read_to_string(&mut text)
        .map_err(failed)?;
    Ok(Some((text, written)))
}

/// Looks for the file from now on, and links with what is in it.
pub(crate) fn spawn(state: Shared) {
    let Some(path) = token_file() else {
        return;
    };
    if state.central.fixed_by_file() {
        return;
    }
    tokio::spawn(async move {
        // The last writing that was dealt with, well or badly; and the last
        // complaint, said once.
        let mut done = None;
        let mut said = String::new();
        loop {
            match read(&path) {
                Ok(Some((text, written))) if done != Some(written) => {
                    match take(&state, &text, written).await {
                        Ok(()) => done = Some(written),
                        // Central is away, or the database: asked again.
                        Err((again, why)) => {
                            if !again {
                                done = Some(written);
                            }
                            complain(&mut said, format!("{}: {why}", path.display()));
                        }
                    }
                }
                Ok(_) => {}
                Err(why) => complain(&mut said, why),
            }
            tokio::time::sleep(LOOK_EVERY).await;
        }
    });
}

fn complain(said: &mut String, why: String) {
    if *said != why {
        tracing::warn!("the gateway token's file: {why}");
        *said = why;
    }
}

/// Links with the token in `text`, unless what is stored is this one or was
/// put there later. An error says whether trying again could help.
async fn take(state: &Shared, text: &str, written: i64) -> Result<(), (bool, String)> {
    let token = owner::parse_token_text(text.trim()).map_err(|_| {
        (
            false,
            "not a gateway token: bgt_ and 64 lowercase hex digits".to_owned(),
        )
    })?;
    let stored = baylee_db::central::link(&state.db)
        .await
        .map_err(|e| (true, e.to_string()))?;
    let stands = match stored {
        Some(stored) => stored.set_at >= written || stored.token == *token.to_secret_bytes(),
        None => baylee_db::central::unlinked_at(&state.db)
            .await
            .map_err(|e| (true, e.to_string()))?
            .is_some_and(|at| at >= written),
    };
    if stands {
        return Ok(());
    }
    super::link::link_with(state, &token, "the token's file")
        .await
        .map_err(|(status, body)| {
            (
                status == axum::http::StatusCode::SERVICE_UNAVAILABLE,
                body.0.error.clone().into_owned(),
            )
        })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[cfg(unix)]
    #[test]
    fn a_token_others_can_read_is_not_used() {
        use std::os::unix::fs::PermissionsExt as _;
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join(NAME);
        assert_eq!(read(&path), Ok(None));
        std::fs::write(&path, "bgt_x\n").unwrap();
        let allow = |mode| {
            std::fs::set_permissions(&path, std::fs::Permissions::from_mode(mode)).unwrap();
        };
        for open in [0o644, 0o640, 0o604] {
            allow(open);
            let why = read(&path).unwrap_err();
            assert!(why.contains("chmod 600"), "{why}");
            assert!(!why.contains("bgt_x"), "{why}");
        }
        allow(0o600);
        assert_eq!(&*read(&path).unwrap().unwrap().0, "bgt_x\n");
        assert!(read(dir.path()).is_err());
    }
}
