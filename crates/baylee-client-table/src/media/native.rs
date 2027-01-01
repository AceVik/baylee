//! Artwork on a computer and a phone: a cache on disk, filled over HTTPS by the
//! workers that need it.
use super::{CURRENT, ORIGIN, PRIOR};
use baylee_client_core::deployment::{self, Deployment};
use baylee_media::{
    Catalog, MAX_SIGNED_BYTES, PLANE_ORIGIN, PLANE_PATH, Rendition, Scene, baseline, catalog,
};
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
            && let Some(data) =
                read(&dir.join(CURRENT)).or_else(|| read(&dir.join(baylee_media::PLANE_CATALOG)))
            && baylee_media::install_cached(&data, read(&dir.join(PRIOR)).as_deref()).is_err()
        {
            bevy::log::warn!("Rejected the cached media catalog");
        }
        catalog()
    })
}

fn latest(name: &str) -> Option<Vec<u8>> {
    let mut request = ehttp::Request::get(format!("{ORIGIN}/{name}"));
    request.timeout = Some(Duration::from_secs(3));
    let (tx, rx) = mpsc::sync_channel(1);
    crate::transport::fetch_limited(request, MAX_SIGNED_BYTES, move |result| {
        let _ = tx.send(result);
    });
    let response = rx.recv_timeout(Duration::from_secs(4)).ok()?.ok()?;
    if name == CURRENT && response.status == 404 && catalog().stickers.is_empty() {
        return latest(baylee_media::PLANE_CATALOG);
    }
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
        let Some(bytes) = latest(CURRENT) else {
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

fn plane_origin() -> Option<String> {
    #[cfg(feature = "dev-control")]
    if let Some(port) = crate::harness::plane_port() {
        return Some(format!("http://127.0.0.1:{port}"));
    }
    // Staging's page serves the same files as live's.
    network_allowed().then(|| match deployment::current() {
        Deployment::Live => PLANE_ORIGIN.to_owned(),
        here @ Deployment::Staging => here.play().to_owned(),
    })
}

#[allow(clippy::unused_async)] // Decoding runs on a worker. The page awaits the browser.
pub(super) async fn decode_sticker(
    bytes: Vec<u8>,
    n: u8,
    still: bool,
    stop: &std::sync::atomic::AtomicBool,
) -> Option<Vec<bevy::prelude::Image>> {
    use baylee_avif::{Frame, Player, sticker::BOUNDS};
    let mut frames = Vec::new();
    let mut player = if still {
        None
    } else {
        Some(Player::open(bytes.clone().into(), &BOUNDS, 1).ok()?)
    };
    let mut frame = Frame::default();
    for _ in 0..n {
        if stop.load(std::sync::atomic::Ordering::Relaxed) {
            return None;
        }
        if let Some(player) = &mut player {
            player.advance(&mut frame).ok()?;
        } else {
            frame = Player::sticker(&bytes).ok()?;
        }
        if frame.alpha.is_none() || frame.width != 512 || frame.height != 512 {
            return None;
        }
        let mut pixels = Vec::new();
        frame.to_rgba(&mut pixels);
        frames.push(super::tile(pixels)?);
    }
    Some(frames)
}

/// Only a digest from a verified plane can choose a public file.
#[allow(clippy::unused_async)] // Runs on the delivery worker. A page awaits its fetch.
pub(super) async fn plane_file(file: Scene, slot: Rendition, limit: usize) -> Option<Vec<u8>> {
    let path = crate::artreader::cache_home()
        .map(|root| root.join("planes").join(baylee_media::hex(&file.digest)));
    read_plane(
        file,
        slot,
        limit,
        path.as_deref(),
        plane_origin().as_deref(),
    )
}

fn read_plane(
    scene: Scene,
    slot: Rendition,
    limit: usize,
    path: Option<&Path>,
    origin: Option<&str>,
) -> Option<Vec<u8>> {
    if let Some(path) = path
        && path
            .symlink_metadata()
            .is_ok_and(|m| m.is_file() && m.len() == u64::from(scene.length))
        && let Ok(file) = fs::File::open(path)
    {
        let mut bytes = Vec::new();
        if file
            .take(u64::from(scene.length))
            .read_to_end(&mut bytes)
            .is_ok()
            && scene.matches(&bytes)
        {
            return Some(bytes);
        }
    }
    let mut request =
        ehttp::Request::get(format!("{}{PLANE_PATH}/{}", origin?, slot.file_name(scene)));
    request.timeout = Some(Duration::from_secs(60));
    let (tx, rx) = mpsc::sync_channel(1);
    crate::transport::fetch_limited(request, limit, move |result| {
        let _ = tx.send(result);
    });
    let response = rx.recv().ok()?.ok()?;
    let bytes = response.bytes;
    if response.status != 200 || !scene.matches(&bytes) {
        return None;
    }
    if let Some(file) = path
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
pub(crate) async fn plane_still(bytes: Vec<u8>, slot: Rendition) -> Option<bevy::prelude::Image> {
    let (width, height) = slot.dimensions();
    let frame = baylee_avif::Player::poster(&bytes, &super::bounds(slot), width, height).ok()?;
    if frame.alpha.is_some() || frame.full_range || frame.matrix != baylee_avif::Matrix::Bt709 {
        return None;
    }
    let mut rgb = Vec::new();
    frame.to_rgba(&mut rgb);
    Some(super::poster(slot, rgb))
}

#[cfg(test)]
#[path = "plane_tests.rs"]
mod plane_tests;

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
