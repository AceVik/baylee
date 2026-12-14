//! Same 24 × 16 designs as Central's header. One local, filtered texture
//! keeps a flag crisp on high-DPI screens even where emoji are monochrome.
use super::{Kit, Lang, px_fixed, tokens};
use bevy::{
    asset::{RenderAssetUsages, uuid_handle},
    image::ImageSampler,
    prelude::*,
    render::render_resource::{Extent3d, TextureDimension, TextureFormat},
};

const FLAGS: Handle<Image> = uuid_handle!("01a2746e-6402-719d-91fa-ccbd9c3d4353");
const WIDTH: u16 = 96;
const HEIGHT: u16 = 64;
const ORDER: [Lang; 9] = [
    Lang::En,
    Lang::De,
    Lang::Fr,
    Lang::Es,
    Lang::It,
    Lang::PtBr,
    Lang::Ru,
    Lang::Ja,
    Lang::Ko,
];
const WHITE: u32 = 0xff_ffff;
const BLACK: u32 = 0x18_181b;
const RED: u32 = 0xdc_2626;
const GOLD: u32 = 0xfa_cc15;
const NAVY: u32 = 0x1e_3a8a;
const GREEN: u32 = 0x15_803d;

fn stripe(distance: f32, range: f32, colors: [u32; 3]) -> u32 {
    if distance < -range / 3.0 {
        colors[0]
    } else if distance > range / 3.0 {
        colors[2]
    } else {
        colors[1]
    }
}

fn paint(lang: Lang, x: f32, y: f32) -> u32 {
    let (a, b) = (x.abs(), y.abs());
    match lang {
        Lang::De => stripe(y, 8.0, [BLACK, RED, GOLD]),
        Lang::Ru => stripe(y, 8.0, [WHITE, 0x1d_4ed8, RED]),
        Lang::Fr => stripe(x, 12.0, [0x1e_40af, WHITE, RED]),
        Lang::It => stripe(x, 12.0, [GREEN, WHITE, RED]),
        Lang::Es => {
            if b < 4.0 {
                GOLD
            } else {
                0xb9_1c1c
            }
        }
        Lang::PtBr => {
            if x * x + y * y < 3.3 * 3.3 {
                NAVY
            } else if a / 9.5 + b / 6.0 < 1.0 {
                GOLD
            } else {
                GREEN
            }
        }
        Lang::Ja => {
            if x * x + y * y < 4.6 * 4.6 {
                0xbe_123c
            } else {
                WHITE
            }
        }
        Lang::Ko => {
            if x * x + y * y < 16.0 {
                if y < 0.667 * x { 0xbe_123c } else { NAVY }
            } else if ((a - 7.2) * 3.0 - (b - 4.9) * 2.4).abs() < 2.88
                && ((a - 7.2) * 2.4 + (b - 4.9) * 3.0).abs() < 7.38
            {
                BLACK
            } else {
                WHITE
            }
        }
        Lang::En => {
            let diagonal = (2.0 * a - 3.0 * b).abs() / 3.606;
            let cross = a.min(b);
            if cross < 1.5 {
                RED
            } else if cross < 2.6 {
                WHITE
            } else if diagonal < 0.8 {
                RED
            } else if diagonal < 1.6 {
                WHITE
            } else {
                NAVY
            }
        }
        Lang::ZhHans | Lang::ZhHant => unreachable!("Chinese uses a script glyph"),
    }
}

pub(in crate::lobby) fn install(app: &mut App) {
    let Some(mut images) = app.world_mut().get_resource_mut::<Assets<Image>>() else {
        return;
    };
    let mut pixels = Vec::with_capacity(usize::from(WIDTH) * usize::from(HEIGHT) * ORDER.len() * 4);
    for lang in ORDER {
        for y in 0..HEIGHT {
            for x in 0..WIDTH {
                let [_, r, g, b] = paint(
                    lang,
                    (f32::from(x) + 0.5) / 4.0 - 12.0,
                    (f32::from(y) + 0.5) / 4.0 - 8.0,
                )
                .to_be_bytes();
                pixels.extend_from_slice(&[r, g, b, 255]);
            }
        }
    }
    let mut atlas = Image::new(
        Extent3d {
            width: u32::from(WIDTH),
            height: u32::from(HEIGHT) * u32::try_from(ORDER.len()).unwrap_or_default(),
            depth_or_array_layers: 1,
        },
        TextureDimension::D2,
        pixels,
        TextureFormat::Rgba8UnormSrgb,
        RenderAssetUsages::RENDER_WORLD,
    );
    atlas.sampler = ImageSampler::linear();
    let _ = images.insert(FLAGS.id(), atlas);
}

pub(super) fn mark(commands: &mut Commands, kit: Kit, lang: Lang) -> Entity {
    let h = kit.m.small * 1.18;
    let frame = commands
        .spawn((
            Node {
                width: px_fixed(h * 1.41),
                height: px_fixed(h),
                flex_shrink: 0.0,
                align_items: AlignItems::Center,
                justify_content: JustifyContent::Center,
                border: UiRect::all(px_fixed(1.0)),
                border_radius: BorderRadius::all(px_fixed(h * 0.2)),
                ..default()
            },
            BorderColor::all(tokens::ACCENT.with_alpha(0.57)),
            BackgroundColor(tokens::CONTROL),
            Pickable::IGNORE,
        ))
        .id();
    let emblem = if let Some(row) = ORDER.iter().position(|&l| l == lang) {
        let y = f32::from(u16::try_from(row).unwrap_or_default() * HEIGHT);
        commands
            .spawn((
                ImageNode {
                    image: FLAGS,
                    rect: Some(Rect::new(
                        0.0,
                        y + 0.5,
                        f32::from(WIDTH),
                        y + f32::from(HEIGHT) - 0.5,
                    )),
                    ..default()
                },
                Node {
                    width: px_fixed(h * 1.13),
                    height: px_fixed(h * 0.75),
                    flex_shrink: 0.0,
                    border_radius: BorderRadius::all(px_fixed(kit.m.scaled(2.0))),
                    ..default()
                },
                Pickable::IGNORE,
            ))
            .id()
    } else {
        commands
            .spawn((
                Text::new(if lang == Lang::ZhHans { "简" } else { "繁" }),
                crate::hud::tf_bold(kit.fonts, kit.m.small * 0.8),
                TextColor(tokens::INK),
                Pickable::IGNORE,
            ))
            .id()
    };
    commands.entity(frame).add_child(emblem);
    frame
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn nine_unique_flags_and_two_writing_systems() {
        for lang in Lang::ALL {
            assert_eq!(
                ORDER.iter().filter(|&&choice| choice == lang).count(),
                usize::from(!matches!(lang, Lang::ZhHans | Lang::ZhHant))
            );
        }
        assert_eq!(
            [
                paint(Lang::De, 0.0, -6.0),
                paint(Lang::De, 0.0, 0.0),
                paint(Lang::De, 0.0, 6.0)
            ],
            [BLACK, RED, GOLD]
        );
    }
}
