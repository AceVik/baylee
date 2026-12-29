//! The desktop's and the phone's films: a cache on disk, filled over HTTPS.
//! Cache hits need no movie request.

use super::Asset;
#[cfg(test)]
use super::{Rendition, select};
use crate::media::{network_allowed, publish, scene_url};
use baylee_media::{digest, hex};
use std::{
    fs,
    io::Read,
    path::{Path, PathBuf},
    sync::{Arc, mpsc},
    time::Duration,
};

impl Asset {
    fn path(self) -> Option<PathBuf> {
        // Unit tests can play the real movies without touching the player's
        // cache. A library in an integration test has its store shut, too.
        if cfg!(test) {
            return Some(
                Path::new(env!("CARGO_MANIFEST_DIR"))
                    .join("src/vista/loops")
                    .join(self.name),
            );
        }
        crate::settings::store_is_open()
            .then(crate::artreader::cache_home)
            .flatten()
            .map(|dir| self.cache_path(&dir))
    }

    fn cache_path(self, root: &Path) -> PathBuf {
        root.join("vista").join(hex(&self.scene.digest))
    }

    fn valid(self, bytes: &[u8]) -> bool {
        self.approves(bytes.len(), &digest(bytes))
    }

    fn read(self, file: &Path) -> Option<Arc<[u8]>> {
        let length = self.length()?;
        let meta = file.symlink_metadata().ok()?;
        if !meta.is_file() || meta.len() != length as u64 {
            return None;
        }
        // Even a concurrent resize cannot evade the bound or digest.
        let mut bytes = Vec::new();
        bytes.try_reserve_exact(length + 1).ok()?;
        fs::File::open(file)
            .ok()?
            .take(length as u64 + 1)
            .read_to_end(&mut bytes)
            .ok()?;
        self.valid(&bytes).then(|| bytes.into())
    }

    fn request(self) -> Option<Vec<u8>> {
        if !network_allowed() {
            return None;
        }
        // The native ureq transport verifies TLS, follows no redirects and
        // reads at most length + 1 decoded bytes, regardless of framing.
        // No session headers, player identifiers or URL parameters.
        bevy::log::debug!("Fetching verified scenery {}", self.name);
        let mut request = ehttp::Request::get(scene_url(&self.scene, self.name));
        request.timeout = Some(Duration::from_secs(120));
        let (send, receive) = mpsc::sync_channel(1);
        crate::transport::fetch_limited(request, self.length()?, move |answer| {
            let _ = send.send(answer);
        });
        let response = receive.recv().ok()?.ok()?;
        (response.status == 200).then_some(response.bytes)
    }

    /// Validate local bytes without waiting for any network activity.
    pub(in super::super) fn cached(self) -> impl Future<Output = Option<Arc<[u8]>>> {
        let bytes = self.path().and_then(|path| self.read(&path));
        if bytes.is_some() {
            bevy::log::debug!("Verified cached scenery {}", self.name);
        }
        std::future::ready(bytes)
    }

    /// Another worker or client may have published the file in the meantime.
    /// The worker that asks waits here, where the browser's page may not.
    pub(in super::super) fn load(self) -> impl Future<Output = Option<Arc<[u8]>>> {
        std::future::ready(self.obtain(self.path().as_deref(), Self::request))
    }

    fn obtain(
        self,
        file: Option<&Path>,
        fetch: impl FnOnce(Self) -> Option<Vec<u8>>,
    ) -> Option<Arc<[u8]>> {
        if let Some(hit) = file.and_then(|path| self.read(path)) {
            return Some(hit);
        }
        let bytes = fetch(self)?;
        if !self.valid(&bytes) {
            bevy::log::warn!("Failed integrity check for {}", self.name);
            return None;
        }
        if let Some(file) = file
            && let Err(error) = publish(file, &bytes)
        {
            bevy::log::warn!("Cannot cache {} ({:?})", self.name, error.kind());
        }
        Some(bytes.into())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use baylee_avif::Backend;
    use baylee_media::Scene;

    fn sample() -> Asset {
        Asset {
            name: "fixture",
            scene: Scene {
                length: 3,
                digest: digest(b"abc"),
            },
        }
    }

    #[test]
    fn each_pin_matches_the_requested_scene_size_and_codec() {
        let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("src/vista/loops");
        for small in [false, true] {
            for tavern in [false, true] {
                for backend in [
                    Backend::HardwareAv1,
                    Backend::HardwareHevc,
                    Backend::SoftwareAv1,
                ] {
                    let asset = select(
                        crate::media::baseline(),
                        tavern,
                        Rendition { backend, small },
                    );
                    let name = if tavern { "tavern" } else { "world" };
                    let size = if small { "-mobile" } else { "" };
                    let extension = if backend == Backend::HardwareHevc {
                        "mp4"
                    } else {
                        "avif"
                    };
                    assert_eq!(asset.name, format!("{name}{size}.{extension}"));
                    if backend != Backend::SoftwareAv1 {
                        assert!(
                            asset.read(&dir.join(asset.name)).is_some(),
                            "{}",
                            asset.name
                        );
                    }
                }
            }
        }
        assert!(sample().request().is_none());
    }

    #[test]
    fn prefetch_failure_and_success_both_preserve_the_playing_revision() {
        let root = std::env::temp_dir().join(uuid::Uuid::now_v7().to_string());
        let old = sample();
        let mut new = old;
        new.scene.digest = digest(b"def");
        let installed = old.cache_path(&root);
        let pending = new.cache_path(&root);
        publish(&installed, b"abc").unwrap();
        assert!(
            new.obtain(Some(&pending), |_| Some(b"bad".to_vec()))
                .is_none()
        );
        assert!(!pending.exists());
        assert_eq!(old.read(&installed).unwrap().as_ref(), b"abc");
        assert!(
            new.obtain(Some(&pending), |_| Some(b"def".to_vec()))
                .is_some()
        );
        assert_eq!(old.read(&installed).unwrap().as_ref(), b"abc");
        assert_eq!(new.read(&pending).unwrap().as_ref(), b"def");
        fs::remove_dir_all(root).unwrap();
    }

    #[test]
    fn cache_misses_are_repaired_only_with_the_verified_bytes() {
        let dir = std::env::temp_dir().join(uuid::Uuid::now_v7().to_string());
        let asset = sample();
        let path = dir.join(hex(&asset.scene.digest));
        let get = |data: &[u8]| asset.obtain(Some(&path), |_| Some(data.to_vec()));
        for bad in [&b"ab"[..], b"abd", b"abcd"] {
            assert!(get(bad).is_none());
            assert!(!path.exists());
        }
        assert_eq!(get(b"abc").unwrap().as_ref(), b"abc");
        assert_eq!(fs::read_dir(&dir).unwrap().count(), 1);
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt as _;
            assert_eq!(path.metadata().unwrap().permissions().mode() & 0o077, 0);
        }
        assert!(
            asset
                .obtain(Some(&path), |_| panic!("cache hit made an HTTP request"))
                .is_some()
        );
        for bad in [&b"ab"[..], b"abd", b"abcd"] {
            fs::write(&path, bad).unwrap();
            assert!(asset.read(&path).is_none());
            assert!(get(b"bad").is_none());
            assert_eq!(fs::read(&path).unwrap(), bad);
            assert!(get(b"abc").is_some());
            assert!(asset.read(&path).is_some());
        }
        let blocked = path.join("blocked");
        assert!(
            asset
                .obtain(Some(&blocked), |_| Some(b"abc".to_vec()))
                .is_some()
        );
        assert!(asset.obtain(None, |_| Some(b"abc".to_vec())).is_some());
        fs::remove_dir_all(dir).unwrap();
    }
}
