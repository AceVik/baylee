//! The picture of noise every material may read, painted once at start.
//!
//! What is in it, and why, is `baylee_client_core::tilenoise`; this spreads
//! the work over the first frames and hands the texture out. A few rows a
//! frame, on every platform: a browser has one thread, and a quarter of a
//! second of arithmetic would be seen there.

use baylee_client_core::tilenoise::{LEVELS, SIDE, texel, with_levels};
use bevy::asset::RenderAssetUsages;
use bevy::image::{ImageAddressMode, ImageFilterMode, ImageSampler, ImageSamplerDescriptor};
use bevy::prelude::*;
use bevy::render::render_resource::{Extent3d, TextureDimension, TextureFormat};

/// Rows painted in one frame: about a millisecond of a laptop's, and the
/// whole picture in the two seconds a window needs to come up anyway.
const ROWS_A_FRAME: usize = 4;

/// The picture, for any material that reads it (`tile_noise.wesl`).
///
/// Until it is painted this is a grey texel, and then **another handle**: a
/// material that keeps a copy compares it and is written again, which is
/// what makes the renderer bind the new picture.
#[derive(Resource, Clone, Debug, PartialEq, Eq)]
pub struct TileNoise(pub Handle<Image>);

/// The picture while it is being painted.
#[derive(Resource)]
struct Easel {
    texels: Vec<u8>,
    rows: usize,
}

/// `texels` as a repeating picture that is read between its texels.
fn picture(texels: Vec<u8>, side: u32, levels: u32) -> Image {
    let mut image = Image::new_uninit(
        Extent3d {
            width: side,
            height: side,
            depth_or_array_layers: 1,
        },
        TextureDimension::D2,
        // Numbers, not colours: nothing converts them on the way.
        TextureFormat::Rgba8Unorm,
        RenderAssetUsages::RENDER_WORLD,
    );
    image.texture_descriptor.mip_level_count = levels;
    image.data = Some(texels);
    image.sampler = ImageSampler::Descriptor(ImageSamplerDescriptor {
        address_mode_u: ImageAddressMode::Repeat,
        address_mode_v: ImageAddressMode::Repeat,
        mag_filter: ImageFilterMode::Linear,
        min_filter: ImageFilterMode::Linear,
        mipmap_filter: ImageFilterMode::Linear,
        ..default()
    });
    image
}

/// Paints the next few rows, and hands the picture over after the last.
fn paint(
    mut commands: Commands,
    mut easel: ResMut<Easel>,
    mut images: ResMut<Assets<Image>>,
    mut noise: ResMut<TileNoise>,
) {
    let rows = easel.rows..(easel.rows + ROWS_A_FRAME).min(SIDE);
    for y in rows.clone() {
        for x in 0..SIDE {
            easel.texels.extend(texel(x, y));
        }
    }
    easel.rows = rows.end;
    if easel.rows == SIDE {
        let texels = with_levels(std::mem::take(&mut easel.texels));
        noise.0 = images.add(picture(texels, 512, LEVELS));
        commands.remove_resource::<Easel>();
    }
}

/// Installs the picture and its shader module.
pub struct TileNoisePlugin;

impl Plugin for TileNoisePlugin {
    fn build(&self, app: &mut App) {
        bevy::shader::load_shader_library!(app, "shaders/tile_noise.wesl");
        let grey = app
            .world_mut()
            .resource_mut::<Assets<Image>>()
            .add(picture(vec![128; 4], 1, 1));
        app.insert_resource(TileNoise(grey))
            .insert_resource(Easel {
                texels: Vec::with_capacity(SIDE * SIDE * 4 * 4 / 3 + 4),
                rows: 0,
            })
            .add_systems(Update, paint.run_if(resource_exists::<Easel>));
    }
}

#[cfg(test)]
mod tests;
