//! The paper our own sheets and slips are made of.
//!
//! They lie a little turned, and an interface box ends hard on the pixel: a
//! turned one has steps along its sides. So the paper is a picture whose
//! outermost pixel is clear, and the sampler smooths the edge at any turn.

use bevy::asset::RenderAssetUsages;
use bevy::prelude::*;
use bevy::render::render_resource::{Extent3d, TextureDimension, TextureFormat};

/// The paper lit from above: its upper and its lower edge.
const LIT: [[u8; 3]; 2] = [[243, 227, 187], [214, 189, 134]];
/// The picture's size; its inner part is stretched.
const BLANK: (u32, u32) = (8, 16);
/// The grain's tile, in pixels.
const GRAIN: u32 = 240;

/// The pictures of paper, painted once.
#[derive(Resource, Clone)]
pub(super) struct Papers {
    blank: Handle<Image>,
    grain: Handle<Image>,
}

/// Paints them as soon as there is somewhere to keep pictures.
pub(super) fn paint(mut commands: Commands, images: Option<ResMut<Assets<Image>>>) {
    let Some(mut images) = images else {
        return;
    };
    commands.insert_resource(Papers {
        blank: images.add(picture(BLANK, blank())),
        grain: images.add(picture((GRAIN, GRAIN), speckled())),
    });
}

impl Papers {
    /// The ground of a sheet, behind all it holds. A paper that is laid out
    /// `sharp` times as large as it is drawn has an edge as much wider.
    pub(super) fn ground(&self, sharp: f32) -> impl Bundle {
        (
            over(-sharp),
            ImageNode {
                image: self.blank.clone(),
                image_mode: NodeImageMode::Sliced(TextureSlicer {
                    border: BorderRect::all(2.0),
                    max_corner_scale: sharp,
                    ..default()
                }),
                ..default()
            },
            Pickable::IGNORE,
        )
    }

    /// Its grain, which ends before the edge does.
    pub(super) fn grain(&self) -> impl Bundle {
        (
            over(1.0),
            ImageNode {
                image: self.grain.clone(),
                image_mode: NodeImageMode::Tiled {
                    tile_x: true,
                    tile_y: true,
                    stretch_value: 1.0,
                },
                ..default()
            },
            Pickable::IGNORE,
        )
    }
}

/// All of its parent, but this far inside.
fn over(inset: f32) -> Node {
    Node {
        position_type: PositionType::Absolute,
        left: px(inset),
        top: px(inset),
        right: px(inset),
        bottom: px(inset),
        ..default()
    }
}

/// One clear pixel round paper that darkens downwards. The clear ones have
/// their neighbours' colour, so no other shines through the edge.
#[allow(clippy::cast_possible_truncation, clippy::cast_sign_loss)] // a colour
fn blank() -> Vec<u8> {
    let (wide, high) = BLANK;
    let mut data = Vec::with_capacity((wide * high * 4) as usize);
    for y in 0..high {
        let down = y.clamp(2, high - 3) - 2;
        let part = f32::from(down as u8) / f32::from((high - 5) as u8);
        for x in 0..wide {
            let edge = x == 0 || y == 0 || x == wide - 1 || y == high - 1;
            for (upper, lower) in LIT[0].into_iter().zip(LIT[1]) {
                let tone = f32::from(upper).lerp(f32::from(lower), part);
                data.push(tone.round() as u8);
            }
            data.push(if edge { 0 } else { u8::MAX });
        }
    }
    data
}

/// Brown at up to a fifth, never the same twice within the tile and always
/// the same from one start to the next.
fn speckled() -> Vec<u8> {
    let mut seed = 0x2f6e_2b1d_u32;
    let mut data = Vec::with_capacity((GRAIN * GRAIN * 4) as usize);
    for _ in 0..GRAIN * GRAIN {
        seed ^= seed << 13;
        seed ^= seed >> 17;
        seed ^= seed << 5;
        let noise = (seed >> 24) as u8;
        // Most of it is nearly clean: few specks, and faint ones.
        let dark = u16::from(noise) * u16::from(noise) / 255;
        data.extend_from_slice(&[92, 58, 18, (dark / 6) as u8]);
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

    /// The outermost pixel is clear and the next one whole, on every side.
    #[test]
    fn the_paper_ends_in_one_clear_pixel() {
        let (wide, high) = BLANK;
        let data = blank();
        let clear = |x: u32, y: u32| data[((y * wide + x) * 4 + 3) as usize];
        for y in 0..high {
            for x in 0..wide {
                let ring = x.min(y).min(wide - 1 - x).min(high - 1 - y);
                assert_eq!(clear(x, y), if ring == 0 { 0 } else { 255 }, "{x} {y}");
            }
        }
        let row = |y: u32| &data[(y * wide * 4 + 4) as usize..][..3];
        assert_eq!(row(1), LIT[0]);
        assert_eq!(row(high - 2), LIT[1]);
    }

    /// The grain stays faint: words are read on it.
    #[test]
    fn the_grain_is_faint() {
        let grain = speckled();
        assert_eq!(grain.len(), (GRAIN * GRAIN * 4) as usize);
        assert!(grain.as_chunks::<4>().0.iter().all(|dot| dot[3] <= 51));
    }
}
