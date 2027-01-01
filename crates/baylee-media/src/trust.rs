//! The app carries an audited minimum catalog. Only a strictly newer,
//! independently signed revision can change its approvals at runtime.
use super::{Catalog, Error, Scene, from_hex, verify};
use std::sync::OnceLock;

const PUBLIC: &str = include_str!("../media-public.hex");
const SCENES: [Scene; 8] = include!(concat!(env!("OUT_DIR"), "/scenes.rs"));
static COMPILED: OnceLock<Catalog> = OnceLock::new();
static STORED: OnceLock<Catalog> = OnceLock::new();
static PRIOR: OnceLock<Catalog> = OnceLock::new();
static FRESH: OnceLock<Catalog> = OnceLock::new();

fn list(source: &str) -> Vec<[u8; 32]> {
    source
        .lines()
        .map(|line| {
            assert!(!line.bytes().any(|c| c.is_ascii_uppercase()));
            from_hex(line).expect("checked artwork fingerprint")
        })
        .collect()
}

/// Return the release floor. Its only inputs are reviewed build sources.
///
/// # Panics
/// A malformed compiled release inventory is a build error. The catalog
/// tests and the publishing command exercise this before distribution.
#[must_use]
pub fn baseline() -> &'static Catalog {
    COMPILED.get_or_init(|| {
        let catalog = Catalog {
            revision: include_str!("../../../media/revision")
                .trim()
                .parse()
                .expect("media revision"),
            scenes: SCENES,
            artwork: list(include_str!("../../../media/approved.sha256")),
            stickers: super::Sticker::parse(include_str!("../../../media/stickers.tsv"))
                .expect("checked stickers"),
            planes: super::Plane::parse(include_str!("../../../media/planes.tsv"))
                .expect("checked plane renditions"),
        };
        catalog.validate().expect("invalid built-in media catalog");
        catalog
    })
}

/// Whether this build has a media verification key. Without a key, only
/// the exact built-in content may be decoded.
#[must_use]
pub fn configured() -> bool {
    from_hex::<32>(PUBLIC.trim()).is_ok_and(|bytes| {
        ed25519_dalek::VerifyingKey::from_bytes(&bytes).is_ok_and(|k| !k.is_weak())
    })
}

/// Verify signed bytes against the dedicated media trust root.
///
/// # Errors
/// Rejects missing or invalid keys, signatures and non-canonical content.
/// The caller still enforces the minimum revision.
pub fn verify_release(bytes: &[u8]) -> Result<Catalog, Error> {
    verify(bytes, &from_hex(PUBLIC.trim())?)
}

/// The most recent approved inventory, without any filesystem access.
#[must_use]
pub fn catalog() -> &'static Catalog {
    FRESH
        .get()
        .or_else(|| STORED.get())
        .unwrap_or_else(|| baseline())
}

/// The signed scenery descriptors preceding the on-disk inventory. The
/// loader retains the installed inventory separately across a live refresh.
/// Neither one can reauthorize artwork removed from the current revision.
#[must_use]
pub fn previous() -> Option<&'static Catalog> {
    PRIOR.get()
}

/// Check the SHA-256 of a complete, authorized artwork rendition before
/// handing any part of it to a media parser.
#[must_use]
pub fn approved(digest: &[u8; 32]) -> bool {
    #[cfg(feature = "fixture-art")]
    {
        // Only deterministic synthetic test patterns. Production clients
        // do not enable this dev-dependency feature.
        static FIXTURES: OnceLock<Vec<[u8; 32]>> = OnceLock::new();
        if FIXTURES
            .get_or_init(|| list(include_str!("fixtures.sha256")))
            .contains(digest)
        {
            return true;
        }
    }
    catalog().permits(digest)
}

fn newer(prior: &Catalog, candidate: &Catalog) -> Result<bool, Error> {
    if !prior.planes.is_empty() && candidate.planes.is_empty() {
        return Err(Error::Revision);
    }
    match candidate.revision.cmp(&prior.revision) {
        std::cmp::Ordering::Greater => Ok(true),
        std::cmp::Ordering::Equal if candidate == prior => Ok(false),
        _ => Err(Error::Revision),
    }
}

/// Install the last signed inventory and an optional older public fallback.
/// Must run once at startup before installing a live response.
///
/// # Errors
/// Invalid data and attempts to roll back the compiled inventory are rejected.
pub fn install_cached(bytes: &[u8], prior: Option<&[u8]>) -> Result<(), Error> {
    let candidate = verify_release(bytes)?;
    if newer(catalog(), &candidate)? {
        let rev = candidate.revision;
        STORED.set(candidate).map_err(|_| Error::Revision)?;
        if let Some(old) = prior.and_then(|data| verify_release(data).ok())
            && old.revision > baseline().revision
            && old.revision < rev
        {
            let _ = PRIOR.set(old);
        }
    }
    Ok(())
}

/// Verify and adopt this launch's online revision. Returns true on change.
///
/// # Errors
/// Rejects untrusted, conflicting, stale and repeated replacement attempts.
pub fn install_live(bytes: &[u8]) -> Result<bool, Error> {
    let candidate = verify_release(bytes)?;
    if !newer(catalog(), &candidate)? {
        return Ok(false);
    }
    FRESH.set(candidate).map_err(|_| Error::Revision)?;
    Ok(true)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn only_a_strictly_newer_release_changes_known_content() {
        let floor = baseline();
        assert_eq!(newer(floor, floor), Ok(false));
        let mut next = floor.clone();
        next.scenes[0].length += 1;
        assert_eq!(newer(floor, &next), Err(Error::Revision));
        next.revision += 1;
        assert_eq!(newer(floor, &next), Ok(true));
        assert_eq!(newer(floor, &next.legacy()), Err(Error::Revision));
        assert_eq!(newer(&next, floor), Err(Error::Revision));
        assert!(!approved(&[0; 32]));
        assert!(install_cached(&[0; 1000], None).is_err());
        assert!(install_live(&[0; 1000]).is_err());
        assert_eq!(catalog(), floor);
        assert!(PUBLIC.trim().is_empty() || configured());
    }
}
