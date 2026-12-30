//! A hidden lobby layer must not trigger a network transfer at sign-in.
use super::{FrontScene, Vista, VistaMaterial};
use bevy::{asset::LoadState, prelude::*};

// PLATFORM(browser): the page fetches its first picture over the network before anything else
// stands there, so it takes copies a tenth of the size (`web/stills/`, `art/baylee/README.md`),
// and decodes them itself (`loops/still.rs`).
#[cfg(target_arch = "wasm32")]
const STILLS: [&str; 2] = [
    "stills/baylees-world.browser.webp",
    "stills/tavern-lobby.browser.webp",
];
// A phone's film is 1280 x 720, and a still of 3840 x 2160 before it took 33 MB of graphics
// memory. Its own two are 1920 x 1080.
#[cfg(not(target_arch = "wasm32"))]
const STILLS: [&str; 2] = if crate::quality::MOBILE {
    [
        "embedded://baylee_client_table/stills/baylees-world.phone.webp",
        "embedded://baylee_client_table/stills/tavern-lobby.phone.webp",
    ]
} else {
    [
        "embedded://baylee_client_table/stills/baylees-world.png",
        "embedded://baylee_client_table/stills/tavern-lobby.png",
    ]
};

pub(crate) const WORLD: &str = STILLS[0];
pub(super) const TAVERN: &str = STILLS[1];

pub(super) fn initial_path(kind: Vista, lazy: bool) -> &'static str {
    if kind == Vista::Interior && !lazy {
        TAVERN
    } else {
        WORLD
    }
}

#[derive(Component, Default)]
pub(super) struct Pending(Option<Handle<Image>>);

/// Keep the front painting as a fallback while loading and on failure.
/// A completed request leaves the query, even if the transfer failed.
pub(super) fn reveal(
    mut commands: Commands,
    front: Res<FrontScene>,
    server: Res<AssetServer>,
    mut materials: ResMut<Assets<VistaMaterial>>,
    mut pending: Query<(Entity, &MaterialNode<VistaMaterial>, &mut Pending)>,
) {
    if front.shown && !front.entering {
        return;
    }
    for (entity, node, mut request) in &mut pending {
        let image = request.0.get_or_insert_with(|| server.load(TAVERN));
        match server.get_load_state(image.id()) {
            Some(LoadState::Loaded) => {
                if let Some(mut material) = materials.get_mut(&node.0) {
                    material.sanctuary = image.clone();
                }
            }
            Some(LoadState::Failed(_)) => {}
            _ => continue,
        }
        commands.entity(entity).try_remove::<Pending>();
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn both_browser_layers_share_the_front_picture_until_entry() {
        let front = initial_path(Vista::Front, false);
        assert_eq!(front, WORLD);
        assert_eq!(
            front.starts_with("embedded://"),
            !cfg!(target_arch = "wasm32")
        );
        assert_eq!(
            TAVERN.starts_with("embedded://"),
            !cfg!(target_arch = "wasm32")
        );
        assert_eq!(initial_path(Vista::Interior, true), front);
        assert_eq!(initial_path(Vista::Wait, false), front);
        assert_eq!(initial_path(Vista::Interior, false), TAVERN);
        let mut app = App::new();
        app.add_plugins((MinimalPlugins, AssetPlugin::default()))
            .init_asset::<Image>()
            .init_asset::<VistaMaterial>()
            .init_resource::<FrontScene>()
            .add_systems(Update, reveal);
        let layer = app
            .world_mut()
            .spawn((MaterialNode::<VistaMaterial>::default(), Pending::default()))
            .id();
        app.update();
        assert!(app.world().get::<Pending>(layer).unwrap().0.is_none());
        app.world_mut().resource_mut::<FrontScene>().entering = true;
        app.update();
        // A missing file may already have reached the terminal fallback.
        assert!(
            app.world()
                .get::<Pending>(layer)
                .is_none_or(|p| p.0.is_some())
        );
    }

    /// Both stills are in the embedded source under the names the code
    /// asks for. They are no files of this crate, so
    /// `cardmat::tests::is_built_in_memory` lets `stills/` pass on the
    /// strength of this read.
    #[cfg(not(target_arch = "wasm32"))]
    #[test]
    fn both_stills_are_read_back_from_memory() {
        let mut app = App::new();
        app.add_plugins((MinimalPlugins, AssetPlugin::default()));
        crate::vista::embed_stills(app.world().resource());
        let server = app.world().resource::<AssetServer>();
        let embedded = server.get_source("embedded").unwrap();
        for url in [WORLD, TAVERN] {
            let path = url.strip_prefix("embedded://").expect("an embedded url");
            let read = bevy::tasks::block_on(embedded.reader().read(std::path::Path::new(path)));
            assert!(read.is_ok(), "{url} is not in the embedded source");
        }
    }

    /// A phone's copies are the desktop's pictures at half the size, which
    /// keeps the film's first frame on them.
    #[test]
    fn a_phones_stills_are_the_desktops_pictures() {
        use image::imageops::{FilterType, resize};
        let here = std::path::Path::new(env!("CARGO_MANIFEST_DIR"));
        for name in ["baylees-world", "tavern-lobby"] {
            let open = |file: String| image::open(here.join(file)).unwrap().into_rgb8();
            let whole = open(format!("../baylee-client/assets/scenes/{name}.png"));
            let small = open(format!("src/vista/stills/{name}.phone.webp"));
            assert_eq!(small.dimensions(), (1920, 1080), "{name}");
            let [a, b] = [whole, small].map(|p| resize(&p, 240, 135, FilterType::Triangle));
            let apart = a.iter().zip(b.iter()).map(|(a, b)| a.abs_diff(*b)).max();
            assert!(apart < Some(8), "{name} is another picture: {apart:?}");
        }
    }

    /// The page's copies are the desktop's pictures: of the same size, so
    /// that the film's first frame still falls on them, and the same to look
    /// at.
    #[test]
    fn the_pages_stills_are_the_desktops_pictures() {
        use image::imageops::{FilterType, resize};
        let client = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../baylee-client");
        for name in ["baylees-world", "tavern-lobby"] {
            let open = |file: String| image::open(client.join(file)).unwrap().into_rgb8();
            let whole = open(format!("assets/scenes/{name}.png"));
            let small = open(format!("web/stills/{name}.browser.webp"));
            assert_eq!(whole.dimensions(), small.dimensions(), "{name}");
            let [a, b] = [whole, small].map(|p| resize(&p, 240, 135, FilterType::Triangle));
            let apart = a.iter().zip(b.iter()).map(|(a, b)| a.abs_diff(*b)).max();
            assert!(apart < Some(8), "{name} is another picture: {apart:?}");
            let file = client.join(format!("web/stills/{name}.browser.webp"));
            assert!(std::fs::metadata(file).unwrap().len() < 1_000_000, "{name}");
        }
    }
}
