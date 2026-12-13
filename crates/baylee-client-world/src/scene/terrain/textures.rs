//! These three bundled, opaque 1024 px tiles repeat in world space.
//! Trilinear filtering keeps the painted strokes still when zooming out.

use bevy::{
    asset::RenderAssetUsages,
    image::{
        CompressedImageFormats, ImageAddressMode, ImageSampler, ImageSamplerDescriptor, ImageType,
    },
    prelude::*,
    render::render_resource::TextureFormat,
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
    let mut image = Image::from_buffer(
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
    fn a_visit_builds_the_three_mip_chains_once() {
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
        assets.clear();
        assert!(assets.tiles.is_none());
    }
}
