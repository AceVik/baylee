//! These three bundled, opaque 1024 px tiles repeat in world space.
//! Trilinear filtering keeps the painted strokes still when zooming out.

use bevy::{
    asset::RenderAssetUsages,
    image::{
        CompressedImageFormats, ImageAddressMode, ImageSampler, ImageSamplerDescriptor, ImageType,
    },
    prelude::*,
    render::render_resource::{Extent3d, TextureDimension, TextureFormat},
};

pub(super) const TILES: [&[u8]; 3] = [
    include_bytes!("../../../../baylee-client/assets/world/terrain/grass.png"),
    include_bytes!("../../../../baylee-client/assets/world/terrain/flagstone.png"),
    include_bytes!("../../../../baylee-client/assets/world/terrain/earth.png"),
];

pub(super) fn load(tile: &[u8]) -> Image {
    let sampler = ImageSampler::Descriptor(ImageSamplerDescriptor {
        address_mode_u: ImageAddressMode::Repeat,
        address_mode_v: ImageAddressMode::Repeat,
        anisotropy_clamp: 4,
        ..ImageSamplerDescriptor::linear()
    });
    let image = Image::from_buffer(
        tile,
        ImageType::Extension("png"),
        CompressedImageFormats::NONE,
        true,
        sampler,
        RenderAssetUsages::RENDER_WORLD,
    )
    .expect("bundled Adventure terrain");
    assert_eq!(
        image.texture_descriptor.format,
        TextureFormat::Rgba8UnormSrgb
    );
    assert_eq!(image.size(), UVec2::splat(1024));
    mipmaps(image)
}

/// Tileable wave field. Store both derivatives of the same height as well
/// as the elevation. Integer wave numbers wrap exactly around the tile and
/// let us reuse one small sine table across all frequencies.
pub(super) fn ripples() -> Image {
    const SIZE: usize = 128;
    const WAVES: [(i32, i32); 16] = [
        (1, 3),
        (3, 1),
        (2, -4),
        (5, 4),
        (-3, 6),
        (0, 7),
        (4, -9),
        (7, 8),
        (-6, -4),
        (1, 13),
        (-7, 11),
        (10, 6),
        (4, 17),
        (9, -17),
        (6, -23),
        (-11, 21),
    ];
    let sine: [f32; SIZE] =
        std::array::from_fn(|i| (i as f32 * std::f32::consts::TAU / SIZE as f32).sin());
    let mut field = vec![Vec3::ZERO; SIZE * SIZE];
    for (i, (x, z)) in WAVES.into_iter().enumerate() {
        let k = Vec2::new(x as f32, z as f32);
        let gain = 0.166 / k.length();
        let direction = (k * gain).extend(0.);
        for (row, line) in field.as_chunks_mut::<SIZE>().0.iter_mut().enumerate() {
            let phase = i as i32 * 47 + row as i32 * z;
            for (col, value) in line.iter_mut().enumerate() {
                let angle = (phase + col as i32 * x).rem_euclid(SIZE as i32) as usize;
                let cosine = sine[(angle + SIZE / 4) % SIZE];
                *value += direction * cosine;
                value.z += 4. * gain * sine[angle];
            }
        }
    }
    let pixels = field
        .into_iter()
        .flat_map(|v| {
            let [x, z, height] = v
                .to_array()
                .map(|s| ((s * 0.46 + 0.5) * 255.).round() as u8);
            [x, z, height, 255]
        })
        .collect();
    let mut image = Image::new(
        Extent3d {
            width: SIZE as u32,
            height: SIZE as u32,
            depth_or_array_layers: 1,
        },
        TextureDimension::D2,
        pixels,
        TextureFormat::Rgba8Unorm,
        RenderAssetUsages::RENDER_WORLD,
    );
    image.sampler = ImageSampler::Descriptor(ImageSamplerDescriptor {
        address_mode_u: ImageAddressMode::Repeat,
        address_mode_v: ImageAddressMode::Repeat,
        ..ImageSamplerDescriptor::linear()
    });
    mipmaps(image)
}

fn mipmaps(mut image: Image) -> Image {
    let mut size = image.width() as usize;
    let data = image.data.as_mut().expect("decoded Adventure pixels");
    assert_eq!(data.len(), size * size * 4);
    data.reserve(data.len() / 3);
    while size > 1 {
        let start = data.len() - 4 * size * size;
        let stride = 4 * size;
        for y in (0..size).step_by(2) {
            for x in (0..size).step_by(2) {
                let base = start + stride * y + x * 4;
                for i in base..base + 3 {
                    let sum = u16::from(data[i])
                        + u16::from(data[i + 4])
                        + u16::from(data[i + stride])
                        + u16::from(data[i + stride + 4]);
                    data.push(((sum + 2) / 4) as u8);
                }
                data.push(255);
            }
        }
        size /= 2;
        image.texture_descriptor.mip_level_count += 1;
    }
    image
}

#[cfg(test)]
mod tests {
    use super::super::{Surface, TerrainAssets};
    use super::*;
    use bevy::ecs::system::SystemState;

    #[test]
    fn distant_water_converges_to_level_reflections() {
        let image = ripples();
        assert_eq!(image.texture_descriptor.format, TextureFormat::Rgba8Unorm);
        assert_eq!(image.texture_descriptor.mip_level_count, 8);
        let pixels = image.data.unwrap();
        let last = &pixels[pixels.len() - 4..];
        assert!(last[..3].iter().all(|v| (125..=132).contains(v)));
        for channel in 0..3 {
            let values = pixels.as_chunks::<4>().0.iter().map(|pixel| pixel[channel]);
            assert!(values.clone().any(|v| v > 200) && values.clone().any(|v| v < 56));
        }
    }

    #[test]
    fn a_visit_builds_ground_and_optional_water_mip_chains_once() {
        let mut world = World::new();
        world.init_resource::<Assets<Image>>();
        world.init_resource::<Assets<Surface>>();
        let mut state: SystemState<TerrainAssets> = SystemState::new(&mut world);
        let mut assets = state.get_mut(&mut world).unwrap();
        assert!(assets.images.is_empty());
        let handles = assets.tiles();
        assert_eq!(assets.tiles(), handles);
        assert_eq!(assets.images.len(), 3);
        for tile in handles {
            let image = assets.images.get(&tile).unwrap();
            assert_eq!(image.size(), UVec2::splat(1024));
            assert_eq!(image.texture_descriptor.mip_level_count, 11);
            let pixels = image.data.as_ref().unwrap();
            assert_eq!(
                pixels.len(),
                4 * (0..=10).map(|i| 4_usize.pow(i)).sum::<usize>()
            );
            assert!(pixels.as_chunks::<4>().0.iter().all(|p| p[3] == 255));
        }
        assert!(assets.waves.is_none());
        let water = assets.ripple_tile();
        assert_eq!(assets.ripple_tile(), water);
        assert_eq!(assets.images.len(), 4);
        assets.clear();
        assert!(assets.tiles.is_none() && assets.waves.is_none());
    }
}
