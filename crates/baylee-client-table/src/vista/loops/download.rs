//! Public scenery only. The signed catalog pins content; the platform's reel
//! names the codec and size it plays. Whatever the platform fetches it with,
//! a film is used only when its length and digest are the catalog's.

use baylee_avif::{Backend, Bounds};
use baylee_media::{Catalog, Scene};

// PLATFORM(browser): files on this device, or the browser's own cache.
#[cfg(not(target_arch = "wasm32"))]
mod files;
// PLATFORM(browser): the other half of the line above.
#[cfg(target_arch = "wasm32")]
mod page;

/// Which of a scene's files this device plays.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) struct Rendition {
    pub(super) backend: Backend,
    /// The 720p30 track instead of the 2160p60 one.
    pub(super) small: bool,
}

#[derive(Clone, Copy, Eq, PartialEq)]
pub(super) struct Asset {
    name: &'static str,
    scene: Scene,
}

fn select(catalog: &Catalog, tavern: bool, rendition: Rendition) -> Asset {
    let Rendition { backend, small } = rendition;
    let hevc = backend == Backend::HardwareHevc;
    let name = match (tavern, hevc, small) {
        (false, false, false) => "world.avif",
        (false, true, false) => "world.mp4",
        (false, false, true) => "world-mobile.avif",
        (false, true, true) => "world-mobile.mp4",
        (true, false, false) => "tavern.avif",
        (true, true, false) => "tavern.mp4",
        (true, false, true) => "tavern-mobile.avif",
        (true, true, true) => "tavern-mobile.mp4",
    };
    Asset {
        name,
        scene: catalog.scene(tavern, hevc, small),
    }
}

pub(super) fn scenes(catalog: &Catalog, rendition: Rendition) -> [Asset; 2] {
    [false, true].map(|tavern| select(catalog, tavern, rendition))
}

impl Asset {
    fn length(self) -> Option<usize> {
        let length = self.scene.length as usize;
        (1..=Bounds::SHIPPED_LOOP.max_bytes)
            .contains(&length)
            .then_some(length)
    }

    /// Whether bytes of this length and SHA-256 are the approved file. Asked
    /// before anything reads them.
    fn approves(self, length: usize, digest: &[u8; 32]) -> bool {
        self.length() == Some(length) && *digest == self.scene.digest
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_the_catalogs_length_and_digest_together_are_approved() {
        let asset = Asset {
            name: "fixture",
            scene: Scene {
                length: 3,
                digest: [7; 32],
            },
        };
        assert!(asset.approves(3, &[7; 32]));
        assert!(!asset.approves(4, &[7; 32]));
        assert!(!asset.approves(3, &[8; 32]));
    }

    /// `cargo dev web-staging` lays every file of this folder beside the page
    /// under its digest, so what a page may ask for has to be one of them.
    #[test]
    fn every_film_a_page_may_choose_is_published_with_it() {
        let films = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("src/vista/loops");
        for backend in [Backend::HardwareAv1, Backend::HardwareHevc] {
            for small in [false, true] {
                for asset in scenes(crate::media::baseline(), Rendition { backend, small }) {
                    let bytes = std::fs::read(films.join(asset.name)).unwrap();
                    let laid = format!("{}.", baylee_media::hex(&baylee_media::digest(&bytes)));
                    let asked = crate::media::file_name(&asset.scene, asset.name);
                    assert!(asked.starts_with(&laid), "{} is not {asked}", asset.name);
                    assert!(asset.name.ends_with(asked.rsplit('.').next().unwrap()));
                }
            }
        }
    }

    #[test]
    fn scene_length_must_fit_the_decoder_before_reading() {
        let mut asset = Asset {
            name: "fixture",
            scene: Scene {
                length: 3,
                digest: [7; 32],
            },
        };
        for invalid in [0, u32::MAX] {
            asset.scene.length = invalid;
            assert_eq!(asset.length(), None);
            assert!(!asset.approves(invalid as usize, &[7; 32]));
        }
    }
}
