//! Prepare public movies without a secret, then authenticate only the
//! catalog compiled from the reviewed checkout. A signing job needs no
//! checkout or unsigned manifest. Only the eight prepared movies cross over.
#![forbid(unsafe_code)]

use baylee_media::{Catalog, MAX_SIGNED_BYTES, PLANE_CATALOG, baseline, from_hex, sign, verify};
use ed25519_dalek::SigningKey;
use std::{
    env,
    io::{self, Read},
    path::Path,
    process::ExitCode,
};
use zeroize::Zeroizing;

#[path = "media-publish/files.rs"]
mod files;
#[cfg(test)]
#[path = "media-publish/tests.rs"]
mod tests;

const KEY: &str = "BAYLEE_MEDIA_SIGNING_KEY";
const PUBLIC: &str = include_str!("../../media-public.hex");
const MANIFEST: &str = "catalog.bin";
type Result<T> = std::result::Result<T, Error>;

#[derive(Debug, thiserror::Error)]
enum Error {
    #[error("usage: media-publish prepare|sign|sign-local|check <directory>")]
    Usage,
    #[error("expected the exact set of regular public files, without links or extras")]
    Files,
    #[error("media bytes or catalog differ from this build's reviewed revision")]
    Mismatch,
    #[error("this build has no valid media verification key")]
    Unprovisioned,
    #[error("missing or invalid media signing key, or key does not match this build")]
    Key,
    #[error("sign-local expects a password-manager pipe, never a terminal")]
    Terminal,
    #[error(transparent)]
    Catalog(#[from] baylee_media::Error),
    #[error("media I/O failed: {0}")]
    Io(#[from] io::Error),
}

fn main() -> ExitCode {
    match run() {
        Ok(()) => ExitCode::SUCCESS,
        Err(error) => {
            eprintln!("media-publish: {error}");
            ExitCode::FAILURE
        }
    }
}

fn run() -> Result<()> {
    let mut args = env::args_os().skip(1);
    let (Some(action), Some(path), None) = (args.next(), args.next(), args.next()) else {
        return Err(Error::Usage);
    };
    let dir = Path::new(&path);
    let catalog = baseline();
    match action.to_str() {
        Some("prepare") => files::prepare(&files::sources()?, dir, catalog)?,
        Some("sign") => publish(dir, catalog, public_key(PUBLIC)?, environment)?,
        Some("sign-local") => publish(dir, catalog, public_key(PUBLIC)?, local)?,
        Some("check") => check(dir, catalog, &public_key(PUBLIC)?)?,
        _ => return Err(Error::Usage),
    }
    println!("media-publish: revision {} OK", catalog.revision);
    Ok(())
}

fn public_key(text: &str) -> Result<[u8; 32]> {
    let bytes = from_hex(text.trim()).map_err(|_| Error::Unprovisioned)?;
    let key = ed25519_dalek::VerifyingKey::from_bytes(&bytes).map_err(|_| Error::Unprovisioned)?;
    if key.is_weak() {
        return Err(Error::Unprovisioned);
    }
    Ok(bytes)
}

fn environment() -> Result<SigningKey> {
    let text = Zeroizing::new(env::var(KEY).map_err(|_| Error::Key)?);
    signing_key(&text)
}

#[cfg(unix)]
fn local() -> Result<SigningKey> {
    pipe_only(&io::stdin())
}

#[cfg(unix)]
fn pipe_only(input: &impl std::os::fd::AsFd) -> Result<SigningKey> {
    use std::{fs::File, os::unix::fs::FileTypeExt};
    // Read through a duplicate of the pipe descriptor. This rejects both a
    // terminal and a redirected seed file and bypasses stdin's global buffer.
    let pipe = File::from(input.as_fd().try_clone_to_owned()?);
    if !pipe.metadata()?.file_type().is_fifo() {
        return Err(Error::Terminal);
    }
    from_pipe(pipe)
}

#[cfg(not(unix))]
fn local() -> Result<SigningKey> {
    use std::io::IsTerminal;
    let input = io::stdin();
    if input.is_terminal() {
        return Err(Error::Terminal);
    }
    from_pipe(input.lock())
}

fn from_pipe(input: impl Read) -> Result<SigningKey> {
    // One 64-digit line, an optional LF or CRLF and one byte to detect
    // overflow. Never read unbounded input or propagate errors containing it.
    let mut line = Zeroizing::new(Vec::with_capacity(68));
    input
        .take(67)
        .read_to_end(&mut line)
        .map_err(|_| Error::Key)?;
    let text = std::str::from_utf8(&line).map_err(|_| Error::Key)?;
    signing_key(
        text.strip_suffix("\r\n")
            .or_else(|| text.strip_suffix('\n'))
            .unwrap_or(text),
    )
}

fn signing_key(text: &str) -> Result<SigningKey> {
    let seed = Zeroizing::new(from_hex(text).map_err(|_| Error::Key)?);
    Ok(SigningKey::from_bytes(&seed))
}

fn publish(
    dir: &Path,
    catalog: &Catalog,
    public: [u8; 32],
    load_key: impl FnOnce() -> Result<SigningKey>,
) -> Result<()> {
    files::validate(dir, catalog, false)?;
    let (signed, planes, legacy) = {
        // The key exists only while signing the compiled baseline. There
        // is no path for an artifact-supplied list of approved cosmetics.
        let key = load_key()?;
        if key.verifying_key().to_bytes() != public {
            return Err(Error::Key);
        }
        (
            sign(catalog, &key)?,
            sign(&catalog.without_stickers(), &key)?,
            sign(&catalog.legacy(), &key)?,
        )
    };
    if verify(&signed, &public)? != *catalog
        || verify(&legacy, &public)? != catalog.legacy()
        || verify(&planes, &public)? != catalog.without_stickers()
    {
        return Err(Error::Mismatch);
    }
    files::write_new(&dir.join(MANIFEST), &legacy)?;
    files::write_new(&dir.join(PLANE_CATALOG), &planes)?;
    files::write_new(&dir.join(baylee_media::STICKER_CATALOG), &signed)?;
    check(dir, catalog, &public)
}

fn check(dir: &Path, catalog: &Catalog, public: &[u8; 32]) -> Result<()> {
    files::validate(dir, catalog, true)?;
    let bytes = files::read(&dir.join(PLANE_CATALOG), MAX_SIGNED_BYTES)?;
    let legacy = files::read(&dir.join(MANIFEST), MAX_SIGNED_BYTES)?;
    let full = files::read(&dir.join(baylee_media::STICKER_CATALOG), MAX_SIGNED_BYTES)?;
    if verify(&full, public)? != *catalog
        || verify(&bytes, public)? != catalog.without_stickers()
        || verify(&legacy, public)? != catalog.legacy()
    {
        return Err(Error::Mismatch);
    }
    Ok(())
}
