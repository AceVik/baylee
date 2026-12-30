//! A loaded picture lives on the graphics card. Bevy would keep its decoded
//! pixels in the client's memory beside it, and copy them once more on the way
//! there: 33 MB each time for a painting of 3840 × 2160, and a browser never
//! gives back what the client's memory once grew to. Nobody reads them again,
//! so the renderer is handed the pixels themselves. What a picture says of
//! itself (its size, its format) stays.
//!
//! Who does want to read a loaded picture's pixels does it as the picture
//! arrives, in a system before [`HandOver`] that reads the same event.
//!
//! A picture the client makes itself says at its making which side it is for. The letters start on
//! both, because the next one is drawn beside them; [`letters`] sees to the rest. One that was
//! loaded for the client alone (`crate::sizes`) stays with it too.

mod letters;
pub use letters::ReadsLetters;

use bevy::asset::{AssetEventSystems, RenderAssetUsages};
use bevy::prelude::*;

/// When the pixels of the pictures that arrived in this frame are given away.
#[derive(SystemSet, Clone, Debug, PartialEq, Eq, Hash)]
pub struct HandOver;

/// Marks every picture that came from a file for the renderer as the
/// renderer's alone. It takes the pixels after this frame's schedules
/// (`extract_render_asset`).
fn hand_over(
    mut events: MessageReader<AssetEvent<Image>>,
    server: Res<AssetServer>,
    mut images: ResMut<Assets<Image>>,
) {
    for event in events.read() {
        let AssetEvent::Added { id } = event else {
            continue;
        };
        if server.get_path(*id).is_none() {
            continue;
        }
        // Untracked: to say it changed would send it to the renderer twice.
        if let Some(image) = images.bypass_change_detection().get_mut_untracked(*id)
            && image.data.is_some()
            && image.asset_usage.contains(RenderAssetUsages::RENDER_WORLD)
        {
            image.asset_usage = RenderAssetUsages::RENDER_WORLD;
        }
    }
}

/// Installs the hand-over, and what tidies the letters.
pub fn install(app: &mut App) {
    letters::install(app);
    app.configure_sets(PostUpdate, HandOver.after(AssetEventSystems))
        .add_systems(PostUpdate, hand_over.in_set(HandOver));
}

#[cfg(test)]
mod tests {
    use super::*;
    use bevy::asset::AssetPlugin;
    use bevy::render::render_resource::{Extent3d, TextureDimension, TextureFormat};

    fn picture() -> Image {
        Image::new_fill(
            Extent3d {
                width: 2,
                height: 2,
                depth_or_array_layers: 1,
            },
            TextureDimension::D2,
            &[1, 2, 3, 4],
            TextureFormat::Rgba8UnormSrgb,
            RenderAssetUsages::default(),
        )
    }

    /// One that came from a file is the renderer's alone; one the client
    /// painted stays the client's, which may paint it again.
    #[test]
    fn a_loaded_picture_is_handed_over_and_a_painted_one_is_not() {
        let mut app = App::new();
        app.add_plugins((MinimalPlugins, AssetPlugin::default()))
            .init_asset::<Image>();
        install(&mut app);
        let server = app.world().resource::<AssetServer>().clone();
        // What a loader does with a file's picture, without a disk.
        let loaded: Handle<Image> = server.load("pictures/one.png");
        let mut images = app.world_mut().resource_mut::<Assets<Image>>();
        images.insert(&loaded, picture()).unwrap();
        let painted = images.add(picture());
        app.update();
        let images = app.world().resource::<Assets<Image>>();
        let usage = |handle: &Handle<Image>| images.get(handle).unwrap().asset_usage;
        assert_eq!(usage(&loaded), RenderAssetUsages::RENDER_WORLD);
        assert_eq!(usage(&painted), RenderAssetUsages::default());
        assert_eq!(images.get(&loaded).unwrap().size(), UVec2::splat(2));
    }
}
