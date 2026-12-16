//! A single mottled ground for the vertex paint. The weave follows a
//! joint in local space and fades through mip levels at walking distance.

use std::f32::consts::TAU;

use bevy::{
    asset::RenderAssetUsages,
    image::{ImageAddressMode, ImageSampler, ImageSamplerDescriptor},
    prelude::*,
    render::render_resource::{Extent3d, TextureDimension, TextureFormat},
};

pub(super) fn weave() -> Image {
    const SIDE: u32 = 64;
    let mut pixels = Vec::with_capacity((SIDE * SIDE * 4) as usize);
    let mut seed = 41_u32;
    for row in 0..SIDE {
        for col in 0..SIDE {
            seed = seed.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
            let dapple = f32::from((seed >> 24) as u8) / 255. - 0.5;
            let x = col as f32 * TAU / SIDE as f32;
            let y = row as f32 * TAU / SIDE as f32;
            let warp = (3. * x + 5. * y).cos() + 0.66 * (8. * x - 3. * y).sin();
            let twill = (17. * x + 13. * y + warp).cos();
            let pigment = (209. + 72. * dapple + 24. * warp + 24. * twill) as u8;
            pixels.extend([pigment, pigment, pigment, 255]);
        }
    }
    tile(SIDE, pixels, ImageAddressMode::Repeat)
}

/// One shared strip, aligned along the sculpted locks. The unpainted
/// margin doubles as a white sample for the face. Mips suppress shimmer.
pub(super) fn fibres() -> Image {
    const SIDE: u32 = 256;
    let mut pixels = Vec::with_capacity((SIDE * SIDE * 4) as usize);
    for row in 0..SIDE {
        let y = row as f32 / SIDE as f32;
        for col in 0..SIDE {
            let x = col as f32 / SIDE as f32;
            let w = x * TAU + 0.052 * (TAU * y + x * 7.).sin();
            let thread = (w * 17. + (w * 4.).sin()).cos();
            let fine = (w * 36. + (y * 9. + x * 14.).cos()).sin();
            let shine = (w * 5. + y * 4.).sin();
            let amount = ((y - 0.125) * 16.).clamp(0., 1.);
            let down =
                (w * 94. + (w * 27. + y * 31.).sin() * 2. + 3. * (w * 3. - y * 25.).sin()).sin();
            let value = (255.
                - amount * (39. - 19. * thread - 12. * fine - 12. * shine - 17. * down))
                as u8;
            pixels.extend([value, value, value, 255]);
        }
    }
    tile(SIDE, pixels, ImageAddressMode::ClampToEdge)
}

fn tile(side: u32, pixels: Vec<u8>, mode: ImageAddressMode) -> Image {
    let mut tile = Image::new(
        Extent3d {
            width: side,
            height: side,
            depth_or_array_layers: 1,
        },
        TextureDimension::D2,
        pixels,
        TextureFormat::Rgba8Unorm,
        RenderAssetUsages::RENDER_WORLD,
    );
    tile.sampler = ImageSampler::Descriptor(ImageSamplerDescriptor {
        address_mode_u: mode,
        address_mode_v: mode,
        ..ImageSamplerDescriptor::linear()
    });
    let pixels = tile.data.as_mut().expect("new weave has pixels");
    let mut size = side as usize;
    while size > 1 {
        let start = pixels.len() - 4 * size * size;
        for y in (0..size).step_by(2) {
            for x in (0..size).step_by(2) {
                let top = start + 4 * (y * size + x);
                let bottom = top + 4 * size;
                let average = [top, top + 4, bottom, bottom + 4]
                    .map(|index| u16::from(pixels[index]))
                    .into_iter()
                    .sum::<u16>()
                    / 4;
                let shade = average as u8;
                pixels.extend([shade, shade, shade, 255]);
            }
        }
        size /= 2;
        tile.texture_descriptor.mip_level_count += 1;
    }
    tile
}
