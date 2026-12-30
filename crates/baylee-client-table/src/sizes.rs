//! Pictures that are drawn smaller than they are painted, with the smaller
//! copies of themselves a renderer reads them by.
//!
//! The big paintings are 2720 × 1536, and a window of 1920 × 1080, let alone a
//! phone, steps over texels of them: every pixel reads a place of its own out
//! of sixteen megabytes, fine lines break up, and `scene.wesl` answered with
//! four samples of every picture for every pixel. With their halves beside
//! them one filtered read is the better picture and stays in the graphics
//! chip's cache.
//!
//! A picture loaded here reaches the renderer once, with all its sizes, and
//! keeps nothing in the program's own memory after that. The halving is done
//! beside the frames ([`crate::beside`]) by [`Halves`].

use baylee_client_core::halves::Halves;
use bevy::asset::{AssetTrackingSystems, RenderAssetUsages};
use bevy::image::ImageLoaderSettings;
use bevy::prelude::*;
use bevy::render::render_resource::TextureFormat;

use crate::beside::{Beside, Breath};

/// The pictures on their way.
#[derive(Resource, Default)]
pub struct Sizes {
    /// Being read.
    asked: Vec<Handle<Image>>,
    /// Read, and being halved.
    halving: Vec<(Handle<Image>, Beside<Image>)>,
}

impl Sizes {
    /// Loads the painting at `path` with every smaller size. Asked for again
    /// it is the same picture.
    pub fn colours(&mut self, server: &AssetServer, path: &'static str) -> Handle<Image> {
        self.load(server, path, true)
    }

    /// The same for a picture whose parts are numbers and no colours.
    pub fn numbers(&mut self, server: &AssetServer, path: &'static str) -> Handle<Image> {
        self.load(server, path, false)
    }

    fn load(&mut self, server: &AssetServer, path: &'static str, colour: bool) -> Handle<Image> {
        if let Some(there) = server.get_handle(path) {
            return there;
        }
        let handle = server
            .load_builder()
            .with_settings(move |s: &mut ImageLoaderSettings| {
                s.is_srgb = colour;
                // Not to the renderer yet: it would take the one size up only
                // to have it replaced.
                s.asset_usage = RenderAssetUsages::MAIN_WORLD;
            })
            .load(path);
        self.asked.push(handle.clone());
        handle
    }

    /// Whether the renderer has been given this picture.
    #[must_use]
    pub fn are_there(&self, server: &AssetServer, picture: &Handle<Image>) -> bool {
        server.is_loaded(picture.id())
            && !self.asked.contains(picture)
            && !self.halving.iter().any(|(handle, _)| handle == picture)
    }
}

/// Halves what has been read and hands over what has been halved.
fn halve(mut sizes: ResMut<Sizes>, images: Option<ResMut<Assets<Image>>>) {
    if sizes.asked.is_empty() && sizes.halving.is_empty() {
        return;
    }
    let Some(mut images) = images else {
        return;
    };
    let Sizes { asked, halving } = &mut *sizes;
    asked.retain(|handle| {
        let Some(mut there) = images.get_mut(handle) else {
            return true;
        };
        // What is left in its place is not for the renderer either.
        let nothing = Image {
            asset_usage: RenderAssetUsages::MAIN_WORLD,
            ..default()
        };
        let image = std::mem::replace(&mut *there, nothing);
        let work = Beside::start(|breath| in_every_size(image, breath));
        halving.push((handle.clone(), work));
        false
    });
    halving.retain_mut(|(handle, work)| {
        let Some(image) = work.arrived() else {
            return true;
        };
        // The handle holds the place open, so this cannot be refused.
        let _ = images.insert(handle, image);
        false
    });
}

/// `image` with its halves behind it, for the renderer alone. One of a format
/// this does not halve comes back with the one size.
async fn in_every_size(mut image: Image, mut breath: Breath) -> Image {
    image.asset_usage = RenderAssetUsages::RENDER_WORLD;
    let colour = match image.texture_descriptor.format {
        TextureFormat::Rgba8UnormSrgb => true,
        TextureFormat::Rgba8Unorm => false,
        _ => return image,
    };
    let (width, height) = (image.width(), image.height());
    let Some(data) = &mut image.data else {
        return image;
    };
    if data.len() != width as usize * height as usize * 4 {
        return image;
    }
    let mut halves = Halves::of(width, height, colour);
    while halves.row(data) {
        breath.take().await;
    }
    image.texture_descriptor.mip_level_count = halves.sizes();
    image
}

/// Installs the halving, once, however many ask for it.
pub fn install(app: &mut App) {
    if !app.is_plugin_added::<Halving>() {
        app.add_plugins(Halving);
    }
}

struct Halving;

impl Plugin for Halving {
    fn build(&self, app: &mut App) {
        // After the pictures of this frame have come in, so that none of them
        // is passed over for a frame.
        app.init_resource::<Sizes>()
            .add_systems(PreUpdate, halve.after(AssetTrackingSystems));
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use bevy::render::render_resource::{Extent3d, TextureDimension};

    /// A picture of 8 × 5 as a loader brings it in for the client alone.
    fn painting() -> Image {
        Image::new_fill(
            Extent3d {
                width: 8,
                height: 5,
                depth_or_array_layers: 1,
            },
            TextureDimension::D2,
            &[10, 20, 30, 255],
            TextureFormat::Rgba8UnormSrgb,
            RenderAssetUsages::MAIN_WORLD,
        )
    }

    /// What is still being read, and comes in while a frame is worked out.
    #[derive(Resource)]
    struct Coming(Option<(Handle<Image>, Image)>);

    fn comes_in(mut coming: ResMut<Coming>, mut images: ResMut<Assets<Image>>) {
        if let Some((handle, image)) = coming.0.take() {
            images.insert(&handle, image).expect("its place");
        }
    }

    /// The renderer sees a picture once, with all its sizes, and nothing that
    /// stands in its place before: what is drawn with it binds the first one
    /// it finds and never looks again, and the lobby stayed white. That also
    /// holds beside the hand-over of every loaded picture (`crate::pixels`),
    /// whether the picture comes in before a frame or within one.
    #[test]
    fn the_renderer_sees_a_picture_once_and_with_all_its_sizes() {
        for within in [false, true] {
            let mut app = App::new();
            app.add_plugins((MinimalPlugins, AssetPlugin::default()))
                .init_asset::<Image>()
                .add_systems(Update, comes_in);
            crate::pixels::install(&mut app);
            install(&mut app);
            let server = app.world().resource::<AssetServer>().clone();
            // What a loader does with a file's picture, without a disk.
            let handle = app
                .world_mut()
                .resource_mut::<Sizes>()
                .colours(&server, "pictures/one.png");
            let mut coming = Some((handle.clone(), painting()));
            if !within {
                let (handle, image) = coming.take().expect("the picture");
                let mut images = app.world_mut().resource_mut::<Assets<Image>>();
                images.insert(&handle, image).expect("its place");
            }
            app.insert_resource(Coming(coming));
            let mut seen = None;
            for _ in 0..5_000 {
                app.update();
                let images = app.world().resource::<Assets<Image>>();
                seen = images
                    .get(&handle)
                    .filter(|image| image.asset_usage.contains(RenderAssetUsages::RENDER_WORLD))
                    .map(|image| (image.width(), image.texture_descriptor.mip_level_count));
                if seen.is_some() {
                    break;
                }
                std::thread::sleep(std::time::Duration::from_millis(1));
            }
            assert_eq!(seen, Some((8, 4)), "within a frame: {within}");
        }
    }

    /// A picture asked for is not there while its sizes are made, and is once
    /// they have been handed over under the handle it was asked by.
    #[test]
    fn a_picture_is_there_once_its_sizes_are() {
        let mut app = App::new();
        app.add_plugins((MinimalPlugins, AssetPlugin::default()))
            .init_asset::<Image>();
        install(&mut app);
        let handle = app
            .world_mut()
            .resource_mut::<Assets<Image>>()
            .add(painting());
        app.world_mut()
            .resource_mut::<Sizes>()
            .asked
            .push(handle.clone());
        for _ in 0..5_000 {
            app.update();
            let sizes = app.world().resource::<Sizes>();
            if sizes.asked.is_empty() && sizes.halving.is_empty() {
                break;
            }
            std::thread::sleep(std::time::Duration::from_millis(1));
        }
        let images = app.world().resource::<Assets<Image>>();
        let image = images.get(&handle).expect("the picture");
        assert_eq!(image.texture_descriptor.mip_level_count, 4);
        // 8 × 5, 4 × 2, 2 × 1, 1 × 1.
        assert_eq!(
            image.data.as_ref().map(Vec::len),
            Some((40 + 8 + 2 + 1) * 4)
        );
        assert_eq!(image.asset_usage, RenderAssetUsages::RENDER_WORLD);
    }
}
