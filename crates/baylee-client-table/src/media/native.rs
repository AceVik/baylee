//! Artwork on a computer and a phone: a cache on disk, filled over HTTPS by the
//! workers that need it.
use super::{CURRENT, ORIGIN, PRIOR};
use baylee_media::{Catalog, MAX_SIGNED_BYTES, Scene, baseline, catalog};
use std::{
    fs,
    io::{self, Read, Write},
    path::{Path, PathBuf},
    sync::{OnceLock, mpsc},
    time::Duration,
};

// The first public movies are already available at immutable URLs.
const FIRST: &str = concat!(
    "https://raw.githubusercontent.com/AceVik/baylee/",
    "18065fb5f1770e3d446f5af8644bc2d91cb4e24a/",
    "crates/baylee-client-table/src/vista/loops/"
);

pub(crate) fn scene_url(scene: &Scene, name: &str) -> String {
    if baseline().revision == 1 && baseline().scenes.contains(scene) {
        return format!("{FIRST}{name}");
    }
    format!("{ORIGIN}/{}", super::file_name(scene, name))
}

pub(crate) fn network_allowed() -> bool {
    !cfg!(test) && crate::settings::store_is_open() && !harness_keeps_offline()
}

/// A passive harness pointed at the dead gateway port fetches no
/// scene, unless the vista's end-to-end test asks it to.
#[cfg(feature = "dev-control")]
fn harness_keeps_offline() -> bool {
    crate::harness::passive()
        && std::env::var("BAYLEE_GATEWAY").as_deref() == Ok("http://127.0.0.1:9")
        && std::env::var("BAYLEE_E2E_VISTA_FETCH").as_deref() != Ok("1")
}

#[cfg(not(feature = "dev-control"))]
const fn harness_keeps_offline() -> bool {
    false
}

fn home() -> Option<PathBuf> {
    crate::artreader::cache_home().map(|dir| dir.join("vista"))
}

fn read(path: &Path) -> Option<Vec<u8>> {
    let metadata = path.symlink_metadata().ok()?;
    if !metadata.is_file() || metadata.len() > MAX_SIGNED_BYTES as u64 {
        return None;
    }
    let mut bytes = Vec::new();
    fs::File::open(path)
        .ok()?
        .take(MAX_SIGNED_BYTES as u64 + 1)
        .read_to_end(&mut bytes)
        .ok()?;
    (bytes.len() <= MAX_SIGNED_BYTES).then_some(bytes)
}

pub(crate) fn installed() -> &'static Catalog {
    static LOCAL: OnceLock<&Catalog> = OnceLock::new();
    if cfg!(test) || !crate::settings::store_is_open() {
        return baseline();
    }
    LOCAL.get_or_init(|| {
        if let Some(dir) = home()
            && let Some(data) = read(&dir.join(CURRENT))
            && baylee_media::install_cached(&data, read(&dir.join(PRIOR)).as_deref()).is_err()
        {
            bevy::log::warn!("Rejected the cached media catalog");
        }
        catalog()
    })
}

fn latest() -> Option<Vec<u8>> {
    let mut request = ehttp::Request::get(format!("{ORIGIN}/{CURRENT}"));
    request.timeout = Some(Duration::from_secs(3));
    let (tx, rx) = mpsc::sync_channel(1);
    crate::transport::fetch_limited(request, MAX_SIGNED_BYTES, move |result| {
        let _ = tx.send(result);
    });
    let response = rx.recv_timeout(Duration::from_secs(4)).ok()?.ok()?;
    (response.status == 200).then_some(response.bytes)
}

/// [`installed`], as whoever can wait for a browser asks for it.
#[allow(clippy::unused_async)] // a page waits
pub(super) async fn kept() -> &'static Catalog {
    installed()
}

/// [`refresh`], asked in the same way.
#[allow(clippy::unused_async)] // a page waits
pub(super) async fn refreshed() {
    refresh();
}

/// Check for new signed approvals once per launch. Call on a worker only.
fn refresh() {
    static CHECKED: OnceLock<()> = OnceLock::new();
    installed();
    if !network_allowed() || !baylee_media::configured() {
        return;
    }
    CHECKED.get_or_init(|| {
        let Some(bytes) = latest() else {
            bevy::log::debug!("Media catalog unavailable, using verified local content");
            return;
        };
        match baylee_media::install_live(&bytes) {
            Err(error) => bevy::log::warn!("Media catalog rejected: {error}"),
            Ok(false) => {}
            Ok(true) => {
                if let Some(dir) = home()
                    && let Err(error) = persist(&dir, &bytes)
                {
                    bevy::log::warn!("Cannot save media catalog ({:?})", error.kind());
                }
            }
        }
    });
}

fn persist(dir: &Path, bytes: &[u8]) -> io::Result<()> {
    fs::create_dir_all(dir)?;
    if !dir.symlink_metadata()?.is_dir() {
        return Err(io::ErrorKind::InvalidInput.into());
    }
    // Two clients may be open on the same machine. Recheck the newer
    // process's signed high-water mark while holding a local writer lock.
    let lock = fs::OpenOptions::new()
        .create(true)
        .truncate(false)
        .write(true)
        .open(dir.join("catalog.lock"))?;
    lock.try_lock().map_err(io::Error::from)?;
    let current = dir.join(CURRENT);
    if let Some(prior) = read(&current)
        && let Ok(old) = baylee_media::verify_release(&prior)
    {
        if super::stands(&old, catalog()) {
            return Ok(());
        }
        publish(&dir.join(PRIOR), &prior)?;
    }
    publish(&current, bytes)
}

pub(crate) fn publish(file: &Path, bytes: &[u8]) -> io::Result<()> {
    let dir = file.parent().ok_or(io::ErrorKind::InvalidInput)?;
    let mut directory = fs::DirBuilder::new();
    #[cfg(unix)]
    std::os::unix::fs::DirBuilderExt::mode(&mut directory, 0o700);
    directory.recursive(true).create(dir)?;
    if !dir.symlink_metadata()?.is_dir() {
        return Err(io::ErrorKind::InvalidInput.into());
    }
    let part = dir.join(format!("{}.part", uuid::Uuid::now_v7()));
    let mut options = fs::OpenOptions::new();
    #[cfg(unix)]
    std::os::unix::fs::OpenOptionsExt::mode(&mut options, 0o600);
    let mut output = options.create_new(true).write(true).open(&part)?;
    let saved = output.write_all(bytes).and_then(|()| output.sync_all());
    drop(output);
    let result = saved.and_then(|()| fs::rename(&part, file));
    if result.is_err() {
        let _ = fs::remove_file(part);
    }
    result
}

/// Only the digest in the shipped manifest can choose a public file. A
/// server cannot turn a private cosmetic into a request for public art.
#[allow(clippy::unused_async)] // Runs on the delivery worker. A page awaits its fetch.
pub(super) async fn plane_file(digest: [u8; 32], suffix: &str, limit: usize) -> Option<Vec<u8>> {
    let name = baylee_media::hex(&digest);
    let path = crate::artreader::cache_home().map(|root| root.join("planes").join(&name));
    if let Some(path) = path.as_deref()
        && let Ok(file) = fs::File::open(path)
        && file
            .metadata()
            .is_ok_and(|m| m.is_file() && m.len() <= u64::try_from(limit).unwrap_or_default())
    {
        let mut bytes = Vec::new();
        if file
            .take(u64::try_from(limit + 1).ok()?)
            .read_to_end(&mut bytes)
            .is_ok()
            && bytes.len() <= limit
            && baylee_media::digest(&bytes) == digest
        {
            return Some(bytes);
        }
    }
    if !network_allowed() {
        return None;
    }
    let mut request = ehttp::Request::get(format!("{ORIGIN}/{name}.{suffix}"));
    request.timeout = Some(Duration::from_secs(30));
    let (tx, rx) = mpsc::sync_channel(1);
    crate::transport::fetch_limited(request, limit, move |result| {
        let _ = tx.send(result);
    });
    let response = rx.recv().ok()?.ok()?;
    let bytes = response.bytes;
    if response.status != 200 || bytes.len() > limit || baylee_media::digest(&bytes) != digest {
        return None;
    }
    if let Some(file) = path.as_deref()
        && publish(file, &bytes).is_ok()
        && let Some(dir) = file.parent()
    {
        trim_planes(dir);
    }
    Some(bytes)
}

fn trim_planes(dir: &Path) {
    let Ok(files) = fs::read_dir(dir) else { return };
    let mut kept = files
        .flatten()
        .filter_map(|file| {
            baylee_media::from_hex::<32>(file.file_name().to_str()?).ok()?;
            let meta = file.metadata().ok()?;
            meta.is_file()
                .then_some((meta.modified().ok()?, meta.len(), file.path()))
        })
        .collect::<Vec<_>>();
    kept.sort_unstable();
    let mut total = kept.iter().map(|(_, n, _)| *n).sum::<u64>();
    for (_, size, path) in kept {
        if total <= 200 * 1024 * 1024 {
            break;
        }
        if fs::remove_file(path).is_ok() {
            total = total.saturating_sub(size);
        }
    }
}

/// The publisher supplies a single opaque AVIF still.
#[allow(clippy::unused_async)] // A page awaits its decoder.
pub(crate) async fn plane_still(bytes: Vec<u8>) -> Option<bevy::prelude::Image> {
    use baylee_avif::{Bounds, Player};
    let bounds = Bounds {
        max_bytes: 150 * 1024,
        max_side: 1280,
        pixel_limit: 1280 * 720,
        max_samples: 1,
        max_duration_ms: 10000,
        exact_side: None,
    };
    let frame = Player::poster(&bytes, &bounds, 1280, 720).ok()?;
    let mut rgb = Vec::new();
    frame.to_rgba(&mut rgb);
    Some(super::poster(rgb))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reject_oversized_on_disk_before_read_and_never_request_in_tests() {
        assert!(!network_allowed());
        assert_eq!(installed(), baseline());
        let dir = std::env::temp_dir().join(uuid::Uuid::now_v7().to_string());
        let path = dir.join(CURRENT);
        publish(&path, b"corrupt").unwrap();
        assert!(baylee_media::verify_release(&read(&path).unwrap()).is_err());
        fs::File::create(&path)
            .unwrap()
            .set_len(u64::try_from(MAX_SIGNED_BYTES).unwrap() + 1)
            .unwrap();
        assert!(read(&path).is_none());
        fs::remove_dir_all(dir).unwrap();
    }

    #[test]
    fn signed_content_never_selects_an_external_origin() {
        let scene = Scene {
            length: 1,
            digest: [0xab; 32],
        };
        let url = scene_url(&scene, "world.mp4");
        assert_eq!(url, format!("{ORIGIN}/{}.mp4", "ab".repeat(32)));
    }
}
