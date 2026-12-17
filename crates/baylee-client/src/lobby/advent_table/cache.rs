//! Encoded cosmetics only. Disk remembers content, never permission to see it.
//! All disk and digest work runs on the existing image or home table worker.
#[cfg(test)]
mod tests;

use super::{AssetMeta, AssetScope, Error, advent};
use baylee_seal::{NONCE_LEN, RestKind, TAG_LEN, at_rest_open, at_rest_seal};
use sha2::{Digest as _, Sha256};
use std::{
    fs,
    io::{self, Read as _, Write as _},
    path::{Path, PathBuf},
    sync::Arc,
};
use uuid::Uuid;
use zeroize::Zeroizing;

/// Guests have no account key and therefore no persistent copy.
#[derive(Clone, Default)]
pub(in crate::lobby) struct Cache(Option<Arc<Storage>>);

struct Storage {
    dir: PathBuf,
    key: Zeroizing<[u8; 32]>,
}

struct File<'a> {
    storage: &'a Storage,
    name: String,
}

impl Cache {
    pub(in crate::lobby) fn for_account(account: &baylee_account::Account) -> Self {
        let scope = Sha256::digest(b"baylee/local-cosmetics/v1").into();
        let Some(dir) = crate::artreader::cache_home() else {
            return Self::default();
        };
        let Ok(key) = account.local_vault_key(&scope) else {
            return Self::default();
        };
        Self(Some(Arc::new(Storage {
            dir: dir.join("cosmetics"),
            key,
        })))
    }

    /// Ask for metadata only on HEVC devices. Pick one file and stick with
    /// its authenticated digest through every page and cache validation.
    pub(super) fn selected(
        &self,
        scope: AssetScope,
        primary: &AssetMeta,
        hevc: bool,
        active: impl Fn() -> bool,
        mut request: impl FnMut(advent::Request) -> Result<advent::Response, Error>,
    ) -> Result<(AssetMeta, Vec<u8>), Error> {
        primary.validate()?;
        if !active() {
            return Err(Error::Conflict);
        }
        let rendition = if hevc && !matches!(scope, AssetScope::Calendar { .. }) {
            match request(advent::Request::Variants { scope }) {
                Ok(advent::Response::Variants { asset, hevc }) => select(primary, asset, hevc)?,
                // Older Central versions reject unknown requests. A fresh
                // primary read must still prove permission for this scope.
                Err(Error::Rejected) => *primary,
                Err(error) => return Err(error),
                Ok(_) => return Err(Error::Rejected),
            }
        } else {
            *primary
        };
        // Central releases the calendar mosaic for a limited time only.
        let file = match scope {
            AssetScope::Owned { .. } | AssetScope::Equipped { .. } => self.file(None, &rendition),
            AssetScope::Calendar { .. } => None,
        };
        let bytes = transfer(file.as_ref(), &rendition, &active, |cached| {
            let page = |query| {
                if !active() {
                    return Err(Error::Conflict);
                }
                let response = request(query)?;
                if let advent::Response::Asset { page } = &response
                    && page.asset != rendition
                {
                    return Err(Error::Conflict);
                }
                Ok(response)
            };
            let (actual, bytes) = if rendition == *primary {
                baylee_account::sdk::advent::read_asset(scope, cached, page)?
            } else {
                baylee_account::sdk::advent::read_asset_variant(
                    scope,
                    rendition.digest,
                    cached,
                    page,
                )?
            };
            if actual != rendition {
                return Err(Error::Conflict);
            }
            Ok(bytes)
        })?;
        Ok((rendition, bytes))
    }

    pub(super) fn home(
        &self,
        origin: &str,
        meta: &AssetMeta,
        active: impl Fn() -> bool,
        request: impl FnOnce(Option<advent::Digest>) -> Result<Option<Vec<u8>>, Error>,
    ) -> Result<Vec<u8>, Error> {
        let file = self.file(Some(origin), meta);
        transfer(file.as_ref(), meta, &active, request)
    }

    /// A home gateway cannot probe Central's collection or another host's
    /// history by presenting guessed metadata. No URL, user ID, token, match,
    /// title, release date or client version is written alongside the image.
    fn file(&self, origin: Option<&str>, meta: &AssetMeta) -> Option<File<'_>> {
        let storage = self.0.as_deref()?;
        let mut key = Sha256::new()
            .chain_update(b"baylee/local-cosmetics/filename/v1")
            .chain_update(storage.key.as_slice())
            .chain_update([u8::from(origin.is_some())]);
        if let Some(origin) = origin {
            key.update(origin.as_bytes());
        }
        key.update(meta.digest);
        let id = baylee_client_core::social::sealing::hex(&key.finalize());
        Some(File {
            storage,
            name: format!("{id}.sealed"),
        })
    }
}

/// Only encoded length and digest may differ from the visible equipment.
pub(super) fn select(
    expected: &AssetMeta,
    primary: AssetMeta,
    hevc: Option<AssetMeta>,
) -> Result<AssetMeta, Error> {
    primary.validate()?;
    if *expected != primary {
        return Err(Error::Conflict);
    }
    let Some(variant) = hevc else {
        return Ok(primary);
    };
    variant.validate()?;
    if variant.digest == primary.digest
        || (AssetMeta {
            digest: variant.digest,
            size: variant.size,
            ..primary
        }) != variant
    {
        return Err(Error::Rejected);
    }
    Ok(variant)
}

fn transfer(
    file: Option<&File<'_>>,
    meta: &AssetMeta,
    active: &impl Fn() -> bool,
    authorize: impl FnOnce(Option<advent::Digest>) -> Result<Option<Vec<u8>>, Error>,
) -> Result<Vec<u8>, Error> {
    meta.validate()?;
    if !active() {
        return Err(Error::Conflict);
    }
    // Neither a valid seat nor a server-supplied digest can approve bytes.
    // Apply this to the selected file even for an older gateway or a guest.
    if !crate::media::approved(&meta.digest) {
        return Err(Error::Rejected);
    }
    let local = file.and_then(|file| file.read(meta));
    // Never serve stale bytes on denied, interrupted or unavailable requests.
    let fresh = authorize(local.as_ref().map(|_| meta.digest))?;
    if !active() {
        return Err(Error::Conflict);
    }
    // An authority refresh can finish while the remote authorization is
    // pending. Do not revive a cached file that has since been withdrawn.
    if !crate::media::approved(&meta.digest) {
        return Err(Error::Rejected);
    }
    let Some(bytes) = fresh else {
        return local
            .map(|mut bytes| std::mem::take(&mut *bytes))
            .ok_or(Error::Rejected);
    };
    baylee_account::check_advent_image(meta, &bytes)?;
    if local.is_none()
        && let Some(file) = file
    {
        // Disk pressure or an inaccessible cache must not break a valid image.
        file.write(&bytes, &|| active() && crate::media::approved(&meta.digest));
    }
    if !active() {
        return Err(Error::Conflict);
    }
    Ok(bytes)
}

impl File<'_> {
    fn read(&self, meta: &AssetMeta) -> Option<Zeroizing<Vec<u8>>> {
        let size = u64::from(meta.size) + (NONCE_LEN + TAG_LEN) as u64;
        let path = self.storage.dir.join(&self.name);
        let info = path.symlink_metadata().ok()?;
        if !info.is_file() || info.len() != size {
            return None;
        }
        let mut sealed = Vec::new();
        sealed
            .try_reserve_exact(usize::try_from(size + 1).ok()?)
            .ok()?;
        fs::File::open(path)
            .ok()?
            .take(size + 1)
            .read_to_end(&mut sealed)
            .ok()?;
        let bytes = at_rest_open(&self.storage.key, RestKind::State, &self.name, &sealed).ok()?;
        baylee_account::check_advent_image(meta, &bytes).ok()?;
        Some(bytes)
    }

    fn write(&self, bytes: &[u8], active: &impl Fn() -> bool) {
        if let Ok(sealed) = at_rest_seal(
            &self.storage.key,
            RestKind::State,
            &self.name,
            bytes,
            &mut crate::social::OsEntropy,
        ) {
            let _ = store(&self.storage.dir.join(&self.name), &sealed, active);
        }
    }
}

fn store(path: &Path, bytes: &[u8], active: &impl Fn() -> bool) -> io::Result<()> {
    if !active() {
        return Err(io::ErrorKind::Interrupted.into());
    }
    let root = path.parent().ok_or(io::ErrorKind::InvalidInput)?;
    let mut dir = fs::DirBuilder::new();
    let mut options = fs::OpenOptions::new();
    #[cfg(unix)]
    {
        use std::os::unix::fs::{DirBuilderExt as _, OpenOptionsExt as _};
        dir.mode(0o700);
        options.mode(0o600);
    }
    dir.recursive(true).create(root)?;
    if !root.symlink_metadata()?.is_dir() {
        return Err(io::ErrorKind::InvalidInput.into());
    }
    // Unique sibling for concurrent workers. A crash can leave only an
    // unaddressable .part file or the complete image at the stable path.
    let staging = root.join(format!("{}.part", Uuid::now_v7()));
    let mut file = options.write(true).create_new(true).open(&staging)?;
    let result = file.write_all(bytes).and_then(|()| file.sync_all());
    drop(file);
    let result = result.and_then(|()| {
        if !active() {
            return Err(io::ErrorKind::Interrupted.into());
        }
        fs::rename(&staging, path)
    });
    if result.is_err() {
        let _ = fs::remove_file(staging);
    }
    result
}
