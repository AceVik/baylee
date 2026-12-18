//! Local-space materials for woven clothing, facial skin and hair.
//! Smaller mip levels filter out fine detail at walking distance.

mod complexion;
pub use complexion::complexion_rgba;
pub(super) const SKIN_SCALE: f32 = 255. / complexion::MID;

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
    tile(SIDE, SIDE, pixels, ImageAddressMode::Repeat)
}

/// One shared strip, aligned along the sculpted locks. The unpainted
/// margin doubles as a white sample for untextured fittings.
fn fibres() -> Vec<u8> {
    const SIDE: u32 = 512;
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
    pixels
}

/// Keep the same material for the whole head. The left tile carries
/// pigment, the right one hair. Bevy reads roughness from green.
pub(super) fn portrait() -> (Image, Image) {
    const SIDE: usize = 512;
    let mut colour = Vec::with_capacity(2 * SIDE * SIDE * 4);
    let mut surface = Vec::with_capacity(colour.capacity());
    let skin = complexion_rgba();
    let hair = fibres();
    let (rows, _) = skin.as_chunks::<{ 4 * SIDE }>();
    let (lock_rows, _) = hair.as_chunks::<{ 4 * SIDE }>();
    for (row, locks) in rows.iter().zip(lock_rows) {
        for pixel in row.as_chunks::<4>().0 {
            colour.extend([pixel[0], pixel[1], pixel[2], 255]);
            surface.extend([255, pixel[3], 0, 255]);
        }
        colour.extend_from_slice(locks);
        for _ in 0..SIDE {
            surface.extend([255, 156, 0, 255]);
        }
    }
    let pack = |bytes| {
        tile(
            2 * SIDE as u32,
            SIDE as u32,
            bytes,
            ImageAddressMode::ClampToEdge,
        )
    };
    (pack(colour), pack(surface))
}

fn tile(width: u32, height: u32, pixels: Vec<u8>, mode: ImageAddressMode) -> Image {
    let mut tile = Image::new(
        Extent3d {
            width,
            height,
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
    // Each dimension halves independently. Average each linear channel
    // including roughness, so minification cannot tint a distant face.
    let (mut w, mut h) = (width as usize, height as usize);
    while w > 1 || h > 1 {
        let start = pixels.len() - 4 * w * h;
        for y in (0..h).step_by(2) {
            for x in (0..w).step_by(2) {
                let top = start + 4 * (y * w + x);
                let bottom = top + if h > 1 { 4 * w } else { 0 };
                let right = if w > 1 { 4 } else { 0 };
                for channel in 0..4 {
                    let sum = [top, top + right, bottom, bottom + right]
                        .map(|index| u16::from(pixels[index + channel]))
                        .into_iter()
                        .sum::<u16>();
                    pixels.push(((sum + 2) / 4) as u8);
                }
            }
        }
        w = (w / 2).max(1);
        h = (h / 2).max(1);
        tile.texture_descriptor.mip_level_count += 1;
    }
    tile
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn portrait_retains_pigment_and_roughness_while_detail_fades() {
        let (paint, surface) = portrait();
        let mip_size = (0..=10)
            .map(|i| (1024 >> i) * (512 >> i).max(1) * 4)
            .sum::<usize>();
        for atlas in [&paint, &surface] {
            assert_eq!(atlas.texture_descriptor.mip_level_count, 11);
            let bytes = atlas.data.as_ref().unwrap();
            assert_eq!(bytes.len(), mip_size);
            assert!(bytes.as_chunks::<4>().0.iter().all(|p| p[3] == 255));
        }
        let colour = paint.data.unwrap();
        let pbr = surface.data.unwrap();
        assert!(pbr.as_chunks::<4>().0.iter().all(|p| p[2] == 0));
        // The last two-pixel mip still has one sample for each material.
        let distant = &colour[mip_size - 12..mip_size - 8];
        assert!(distant[..3].iter().all(|&n| (216..=227).contains(&n)));
        let row = 317 * 1024 * 4;
        let cheek = row + 300 * 4..row + 410 * 4;
        let bright = colour[cheek.clone()].as_chunks::<4>().0.iter();
        assert!(bright.clone().any(|p| p[0] != p[1]));
        assert!(bright.clone().any(|p| p[0] < 205));
        assert!(bright.clone().any(|p| p[0] > 230));
        let roughness = pbr[cheek].as_chunks::<4>().0.iter().map(|p| p[1]);
        assert!(roughness.clone().max().unwrap() - roughness.min().unwrap() > 25);
        assert_eq!(&colour[768 * 4..769 * 4], &[255; 4]);
    }
}
