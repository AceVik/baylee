//! Small landscape engravings in the regional key. They carry atmosphere
//! rather than live map data, so even unvisited places have an illustration.

use super::{BRASS, Brush, LIGHT, SIZE, Zone, tint};

const HEIGHT: usize = 128;
const DARK: u32 = 0x0d_16_1e;

pub(in crate::map) fn panorama(zone: Zone) -> Vec<u8> {
    let mut scene = Brush {
        pixels: vec![[0, 0, 0, 255]; SIZE * HEIGHT],
        seed: 0x4950_14ed,
    };
    let (sky, glow, sun) = match zone {
        Zone::Town => (0xe6_8a_43, 0xff_bd_6d, 0xff_f6_cc),
        Zone::Forest => (0x4d_98_84, 0x8c_c2_95, 0xda_f7_ac),
        Zone::Dungeon => (0x40_68_91, 0x60_ad_ce, 0xb7_ee_ff),
    };
    for row in 0..HEIGHT {
        let t = f32::from(row as u16) / f32::from(HEIGHT as u16);
        let haze = tint(sky, 0.53 + 0.72 * t + scene.jitter(0.035));
        scene.stripe(row as i32, 0, SIZE as i32, haze);
    }
    for (r, color) in [(3.2, sky), (2., glow), (1.45, sun)] {
        scene.pool(16., -24.1, r, color);
    }
    for (h, tone) in [(3.8, 0.7), (4.6, 0.5), (5.3, 0.28)] {
        for col in 0..448_i16 {
            let x = f32::from(col) / 8. - 28.;
            let z = -28.
                + h
                + (x * 0.56 + h).sin() * 0.6
                + (x * 2.8 - h).sin() * 0.09
                + scene.jitter(0.09);
            scene.block(x, z + 2.5, 0.16, 5., tint(sky, tone));
        }
    }
    match zone {
        Zone::Town => {
            for (x, roof, w) in [
                (20., -26.4, 2.),
                (23., -25.5, 2.3),
                (12., -24.9, 2.),
                (9.5, -24., 1.8),
                (17., -23.8, 2.3),
                (26., -27., 2.7),
            ] {
                scene.block(x, roof + 4.7, w, 5., DARK);
                scene.block(x, roof + 1.4, 0.12, 3.8, DARK);
                for k in 0..40_i16 {
                    let t = f32::from(k) * 0.025;
                    scene.block(x, roof + 2.45 * t, w * (0.08 + t * t * 1.21), 0.09, DARK);
                }
                for side in [-1., 1.] {
                    scene.block(x + side * w * 0.27, roof + 3., 0.27, 0.55, LIGHT);
                    scene.block(x + side * w * 0.27, roof + 4.4, 0.2, 0.44, BRASS);
                }
            }
        }
        Zone::Forest => {
            for (x, h) in [
                (9., 7.),
                (12., 5.),
                (13.7, 3.),
                (20., 4.5),
                (22., 6.7),
                (25., 7.9),
                (27., 6.),
            ] {
                scene.block(x, -20. - h * 0.45, 0.25, h * 0.9, DARK);
                for k in 0..70_i16 {
                    let t = f32::from(k) / 70.;
                    let w = h * t * (0.55 + scene.jitter(0.11) + (t * 29.).sin() * 0.15);
                    scene.block(x, -20. - h * (1. - t * 0.85), w, 0.14, DARK);
                }
            }
        }
        Zone::Dungeon => {
            for x in [9., 13., 19., 23., 27.] {
                scene.block(x, -23.8, 1.42, 8., DARK);
                for z in [-27.1, -21.2] {
                    scene.block(x, z, 2., 0.62, DARK);
                    scene.block(x, z, 1.76, 0.09, BRASS);
                }
                scene.block(x, -23.8, 0.09, 5.2, tint(sky, 0.48));
            }
            scene.block(17., -27.8, 26., 0.66, DARK);
            scene.block(16., -26.6, 0.13, 2.8, DARK);
            scene.pool(16., -24.72, 0.67, DARK);
            scene.block(16., -24.33, 1.34, 1.06, DARK);
            scene.block(16., -23.7, 1.78, 0.25, DARK);
            scene.pool(16., -23.52, 0.22, BRASS);
        }
    }
    // Fade the illustration behind the region name and add paper grain.
    for (i, pixel) in scene.pixels.iter_mut().enumerate() {
        let x = f32::from((i % SIZE) as u16) / f32::from(SIZE as u16);
        let strength = 0.12 + ((x - 0.48) * 3.6).clamp(0., 0.88);
        let grain = f32::from(((i * 73 + i / 3) % 17) as u8) - 8.;
        for (c, dark) in pixel[..3].iter_mut().zip([10., 17., 25.]) {
            *c = (dark + (f32::from(*c) - dark) * strength + grain * strength) as u8;
        }
    }
    scene.pixels.into_flattened()
}
