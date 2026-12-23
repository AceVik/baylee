//! One background refresh shared by public scenery and private cosmetics.
//! All local and network reads happen on media workers.
pub use baylee_media::approved;

#[cfg(all(test, not(target_arch = "wasm32")))]
pub(crate) use baylee_media::baseline;
pub(crate) use baylee_media::catalog;
#[cfg(not(target_arch = "wasm32"))]
pub(crate) use native::{network_allowed, publish, scene_url};
#[cfg(target_arch = "wasm32")]
pub(crate) use page::{digest, fetch};

// PLATFORM(browser): a page asks the gateway it came from, under the page's own rules.
#[cfg(target_arch = "wasm32")]
mod page;

/// A film's name where films lie by content: on the media branch and beside a
/// page (`cargo dev web-staging`). `name` is what the repository calls it.
pub(crate) fn file_name(scene: &baylee_media::Scene, name: &str) -> String {
    let ending = name.rsplit_once('.').map_or("avif", |(_, ending)| ending);
    format!("{}.{ending}", baylee_media::hex(&scene.digest))
}

/// The approvals this device holds, the newest first: what a cached film may
/// be played under before anything is asked of the network.
pub(crate) fn held() -> Vec<&'static baylee_media::Catalog> {
    // PLATFORM(browser): a page keeps no files of its own to look through;
    // the approvals it was published with are `catalog`'s.
    #[cfg(target_arch = "wasm32")]
    return Vec::new();
    #[cfg(not(target_arch = "wasm32"))]
    {
        let installed = native::installed();
        let previous = baylee_media::previous().unwrap_or_else(baylee_media::baseline);
        // Another worker may already have completed the update.
        vec![catalog(), installed, previous, baylee_media::baseline()]
    }
}

/// The revision of the approvals in force: a picture refused under one may be
/// approved under the next.
#[must_use]
pub fn revision() -> u64 {
    catalog().revision
}

/// Check for new signed approvals once per launch. Call on a worker only.
pub fn refresh() {
    // PLATFORM-TODO(browser): a page plays the films it was published with. A newer signed
    // revision reaches it with the next release; its rules allow it no other origin, so the
    // gateway would have to hand the revision on.
    #[cfg(not(target_arch = "wasm32"))]
    native::refresh();
}

#[cfg(not(target_arch = "wasm32"))]
mod native {
    use baylee_media::{Catalog, MAX_SIGNED_BYTES, Scene, baseline, catalog};
    use std::{
        fs,
        io::{self, Read, Write},
        path::{Path, PathBuf},
        sync::{OnceLock, mpsc},
        time::Duration,
    };

    const ORIGIN: &str = "https://raw.githubusercontent.com/AceVik/baylee/media-v1";
    // The first public movies are already available at immutable URLs.
    const FIRST: &str = concat!(
        "https://raw.githubusercontent.com/AceVik/baylee/",
        "18065fb5f1770e3d446f5af8644bc2d91cb4e24a/",
        "crates/baylee-client-table/src/vista/loops/"
    );
    const CURRENT: &str = "catalog.bin";
    const PRIOR: &str = "prior.bin";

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

    pub(super) fn refresh() {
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
            if old.revision >= catalog().revision {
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
                .set_len(MAX_SIGNED_BYTES as u64 + 1)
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
}
