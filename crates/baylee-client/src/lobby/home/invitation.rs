//! The pictures of the invitation to a LAN party: a sheet that has been
//! carried about, and the wax it was closed with. Both are painted here once,
//! from numbers alone, and always the same.

use bevy::asset::RenderAssetUsages;
use bevy::prelude::*;
use bevy::render::render_resource::{Extent3d, TextureDimension, TextureFormat};

/// The sheet's picture, as wide for its height as the paper on the table.
const SHEET: (u32, u32) = (800, 224);
/// The seal's, with room for its shadow.
const SEAL: u32 = 160;
/// The sheet lit from above, its upper and its lower edge, and what its rim
/// has taken on.
const LIT: [Vec3; 2] = [
    Vec3::new(238.0, 211.0, 166.0),
    Vec3::new(212.0, 177.0, 126.0),
];
const STAIN: Vec3 = Vec3::new(128.0, 84.0, 38.0);
const WAX: Vec3 = Vec3::new(150.0, 26.0, 22.0);
/// Where the light on the wax comes from: the lantern, above and behind.
const LIGHT: Vec3 = Vec3::new(-0.42, -0.62, 0.66);

/// The two pictures.
#[derive(Resource, Clone)]
pub(super) struct Invitation {
    pub(super) sheet: Handle<Image>,
    pub(super) seal: Handle<Image>,
}

/// Paints them as soon as there is somewhere to keep pictures.
pub(super) fn paint(mut commands: Commands, images: Option<ResMut<Assets<Image>>>) {
    let Some(mut images) = images else {
        return;
    };
    commands.insert_resource(Invitation {
        sheet: images.add(picture(SHEET, sheet())),
        seal: images.add(picture((SEAL, SEAL), seal())),
    });
}

/// A number from 0 to 1 for a place on a grid, the same at every start.
#[allow(clippy::cast_precision_loss)] // ten bits of it are kept
fn speck(x: i32, y: i32) -> f32 {
    let mut seed =
        x.cast_unsigned().wrapping_mul(0x9e37_79b1) ^ y.cast_unsigned().wrapping_mul(0x85eb_ca77);
    seed = (seed ^ (seed >> 15)).wrapping_mul(0x2c1b_3c6d);
    seed = (seed ^ (seed >> 12)).wrapping_mul(0x297a_2d39);
    ((seed ^ (seed >> 15)) & 1023) as f32 / 1023.0
}

/// Those numbers, run into each other: from -1 to 1.
#[allow(clippy::cast_possible_truncation)] // a place on the grid
fn cloud(at: Vec2) -> f32 {
    let (cell, part) = (at.floor(), at.fract_gl());
    let soft = part * part * (Vec2::splat(3.0) - 2.0 * part);
    let (x, y) = (cell.x as i32, cell.y as i32);
    let row = |y| speck(x, y).lerp(speck(x + 1, y), soft.x);
    row(y).lerp(row(y + 1), soft.y) * 2.0 - 1.0
}

/// How far a point lies inside the sheet's worn edge, in pixels.
fn inside(at: Vec2, size: Vec2) -> f32 {
    let worn = |along: f32, side: f32| {
        let long = cloud(Vec2::new(along / 46.0, side));
        let short = cloud(Vec2::new(along / 9.0, side + 20.0));
        // Here and there a small piece is missing.
        let torn = (cloud(Vec2::new(along / 17.0, side + 40.0)) - 0.62).max(0.0);
        4.2 + 1.6 * long + 1.1 * short + 11.0 * torn
    };
    let from_left = at.x - worn(at.y, 1.5);
    let from_top = at.y - worn(at.x, 5.5);
    let from_right = size.x - at.x - worn(at.y, 9.5);
    let from_foot = size.y - at.y - worn(at.x, 13.5);
    from_left.min(from_top).min(from_right).min(from_foot)
}

/// Paper with a worn and darkened rim, and the two folds it was carried in.
fn sheet() -> Vec<u8> {
    let size = UVec2::from(SHEET).as_vec2();
    painted(SHEET, |at| {
        let deep = inside(at, size);
        let ground = LIT[0].lerp(LIT[1], at.y / size.y);
        let cloudy = 1.0 + 0.028 * cloud(at / 58.0) + 0.016 * cloud(at / 13.0);
        // A fold catches the light on one side and throws none on the other.
        let fold = |off: f32| {
            let lit = (-(off + 1.2).powi(2) / 2.4).exp();
            let dark = (-(off - 1.2).powi(2) / 3.2).exp();
            0.05 * lit - 0.10 * dark
        };
        let folds = fold(at.x - size.x * 0.655) + fold(at.y - size.y * 0.515);
        let rim = 0.62 * (-deep.max(0.0) / 3.2).exp() + 0.20 * (-deep.max(0.0) / 17.0).exp();
        let tone = (ground * cloudy * (1.0 + folds)).lerp(STAIN, rim);
        tone.extend(deep.clamp(0.0, 1.0))
    })
}

/// How high the wax stands at a point, from the seal's middle in shares of
/// its radius: a thick rim, and in the pressed middle a round table with its
/// seats.
fn wax(at: Vec2) -> f32 {
    let (far, round) = (at.length(), at.to_angle());
    let edge = 1.0
        + 0.045 * cloud(Vec2::new(round * 1.3 + 8.0, 60.5))
        + 0.020 * cloud(Vec2::new(round * 3.7 + 24.0, 70.5));
    if far >= edge {
        return 0.0;
    }
    let step = |from: f32, to: f32, at: f32| {
        let t = ((at - from) / (to - from)).clamp(0.0, 1.0);
        t * t * (3.0 - 2.0 * t)
    };
    let blob = (1.0 - (far / edge).powi(6)).sqrt() * 0.20;
    let pressed = 0.085 * (1.0 - step(0.66, 0.76, far));
    let table = step(0.31, 0.24, far);
    let seats = (0..6_u8)
        .map(|i| {
            let turn = f32::from(i) * std::f32::consts::FRAC_PI_3 + 0.52;
            let seat = Vec2::from_angle(turn) * 0.47;
            step(0.105, 0.055, at.distance(seat))
        })
        .fold(0.0, f32::max);
    blob - pressed + 0.05 * table.max(seats)
}

/// The seal, lit, with its own soft shadow on the paper.
#[allow(clippy::cast_precision_loss)] // a picture's side
fn seal() -> Vec<u8> {
    let middle = Vec2::splat(SEAL as f32 * 0.5);
    let radius = SEAL as f32 * 0.42;
    painted((SEAL, SEAL), |at| {
        let on = (at - middle) / radius;
        let there = wax(on);
        let d = 0.02;
        let slope = Vec2::new(
            wax(on + Vec2::X * d) - wax(on - Vec2::X * d),
            wax(on + Vec2::Y * d) - wax(on - Vec2::Y * d),
        ) / (2.0 * d);
        let normal = Vec3::new(-slope.x, -slope.y, 0.9).normalize();
        let light = LIGHT.normalize();
        let lit = normal.dot(light).max(0.0);
        let gleam = (light + Vec3::Z).normalize().dot(normal).max(0.0).powi(38);
        let tone = WAX * (0.42 + 0.78 * lit) + Vec3::new(255.0, 196.0, 160.0) * 0.34 * gleam;
        let off = (on - Vec2::new(0.02, 0.07)).length();
        let shade = 0.5 * (1.0 - ((off - 0.88) / 0.24).clamp(0.0, 1.0)).powi(2);
        let whole = (there * radius * 0.5).clamp(0.0, 1.0);
        // The wax over its shadow, which is nearly black.
        let alpha = whole + shade * (1.0 - whole);
        (tone * (whole / alpha.max(1e-3))).extend(alpha)
    })
}

/// A picture of what stands at the middle of every pixel, in 0 to 255 and an
/// alpha of 0 to 1. The outermost pixel is clear, as `paper` says.
#[allow(
    clippy::cast_possible_truncation,
    clippy::cast_sign_loss,
    clippy::cast_precision_loss
)] // a colour, and a picture's side
fn painted((wide, high): (u32, u32), at: impl Fn(Vec2) -> Vec4) -> Vec<u8> {
    let mut data = Vec::with_capacity((wide * high * 4) as usize);
    for y in 0..high {
        for x in 0..wide {
            let edge = x == 0 || y == 0 || x == wide - 1 || y == high - 1;
            let dot = at(Vec2::new(x as f32 + 0.5, y as f32 + 0.5));
            let tone = dot.truncate().clamp(Vec3::ZERO, Vec3::splat(255.0));
            data.extend([tone.x as u8, tone.y as u8, tone.z as u8]);
            data.push(if edge { 0 } else { (dot.w * 255.0) as u8 });
        }
    }
    data
}

fn picture((width, height): (u32, u32), data: Vec<u8>) -> Image {
    Image::new(
        Extent3d {
            width,
            height,
            depth_or_array_layers: 1,
        },
        TextureDimension::D2,
        data,
        TextureFormat::Rgba8UnormSrgb,
        RenderAssetUsages::RENDER_WORLD,
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    fn dot(data: &[u8], wide: u32, (x, y): (u32, u32)) -> &[u8] {
        &data[((y * wide + x) * 4) as usize..][..4]
    }

    /// The edge is worn within a few pixels, and where words stand the paper
    /// is whole and light enough to be read on.
    #[test]
    fn the_sheet_is_worn_at_its_edge_and_light_where_words_stand() {
        let (wide, high) = SHEET;
        let data = sheet();
        let mut clear = 0;
        for y in 0..high {
            for x in 0..wide {
                let ring = x.min(y).min(wide - 1 - x).min(high - 1 - y);
                let [r, g, b, a] = *dot(&data, wide, (x, y)) else {
                    unreachable!()
                };
                if ring == 0 {
                    assert_eq!(a, 0, "{x} {y}");
                } else if ring < 14 {
                    clear += u32::from(a < 128);
                } else {
                    assert_eq!(a, 255, "a hole at {x} {y}");
                    let light = u32::from(r) * 2 + u32::from(g) * 7 + u32::from(b);
                    assert!(light > 1400, "{r} {g} {b} at {x} {y}");
                }
            }
        }
        assert!(clear > 2 * (wide + high), "an edge like a ruler's: {clear}");
        assert_eq!(data, sheet());
    }

    /// The seal is whole in its middle, clear in its corners, and its shadow
    /// ends before the picture does.
    #[test]
    fn the_seal_ends_within_its_picture() {
        let data = seal();
        let half = SEAL / 2;
        assert_eq!(dot(&data, SEAL, (half, half))[3], 255);
        for i in 0..SEAL {
            for at in [(i, 1), (1, i), (i, SEAL - 2), (SEAL - 2, i)] {
                assert!(dot(&data, SEAL, at)[3] < 24, "{at:?}");
            }
        }
    }
}
