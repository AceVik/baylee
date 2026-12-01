//! Offline `dev-control` Advent calendar fixture so visual captures can verify
//! borderless framing, hover animations, hinged door openings, and opened-door
//! states without touching any live gateway or user account.

use super::{Book, Screen};
use baylee_account::advent::{
    AssetMeta, AssetScope, Door, DoorState, Finish, Kind, Mime, Request, Response, Text as ApiText,
    collection::{Item, Source},
};
use bevy::{
    asset::RenderAssetUsages,
    prelude::*,
    render::render_resource::{Extent3d, TextureDimension, TextureFormat},
};

const DAY: i64 = 86_400;
const OPEN: i64 = 1_796_083_200;
const CLOSE: i64 = OPEN + 37 * DAY;

impl Book {
    /// Populates an offline 2026 Winter Tavern calendar with a rich mix of
    /// `Open`, `Solved`, `Claimed`, and `Locked` doors plus procedural 3:2
    /// artwork and opens the borderless calendar modal immediately.
    pub(crate) fn seed_dev_calendar(&mut self, images: &mut Assets<Image>) {
        let hero_meta = AssetMeta {
            mime: Mime::Webp,
            tier: Finish::Standard,
            size: 1024,
            width: 900,
            height: 600,
            digest: [0xA7; 32],
            mat_framing: None,
        };
        let doors: Vec<Door> = (1..=24)
            .map(|door| Door {
                door,
                state: match door {
                    2 | 3 | 6 | 8 => DoorState::Claimed,
                    5 => DoorState::Solved,
                    1 | 4 | 7 | 13 | 24 => DoorState::Open,
                    _ => DoorState::Locked,
                },
                enables_at: OPEN + i64::from(door - 1) * DAY,
            })
            .collect();

        self.accept(
            Request::CurrentCalendar {},
            Ok(Response::Calendar {
                year: 2026,
                starts_at: OPEN,
                closes_at: CLOSE,
                now: OPEN + 12 * DAY,
                hero: Some(hero_meta),
                doors,
            }),
        );

        let hero_handle = images.add(paint_winter_tavern_hero(900, 600));
        self.media.insert_ready_for_test(
            AssetScope::Calendar { year: 2026 },
            hero_meta,
            hero_handle,
        );

        let rewards = [
            dev_reward(
                2,
                "Winterlicht-Hülle",
                "Winterlight Sleeve",
                Kind::Sleeve,
                Finish::Standard,
            ),
            dev_reward(
                3,
                "Kaminfeuer-Spielmatte",
                "Hearthfire Playmat",
                Kind::Playmat,
                Finish::Standard,
            ),
            dev_reward(
                6,
                "Nikolaus-Goldhülle",
                "Gilded Solstice Sleeve",
                Kind::Sleeve,
                Finish::Standard,
            ),
            dev_reward(
                8,
                "Nordlicht-Spielmatte",
                "Aurora Tavern Playmat",
                Kind::Playmat,
                Finish::Standard,
            ),
        ];
        self.accept(
            Request::Collection { after: None },
            Ok(Response::Collection {
                items: rewards.to_vec(),
                next: None,
            }),
        );
        for item in &rewards {
            let handle = images.add(paint_reward_art(item));
            self.media.insert_ready_for_test(
                AssetScope::Owned { item: item.id },
                item.asset,
                handle,
            );
        }

        self.opening = None;
        self.screen = Screen::Calendar;
        self.touch();
    }
}

fn dev_reward(door: u8, de: &str, en: &str, kind: Kind, tier: Finish) -> Item {
    let (width, height) = match kind {
        Kind::Playmat => (360, 144),
        Kind::Sleeve => (180, 252),
    };
    Item {
        id: [door; 16],
        kind,
        title: ApiText {
            de: de.into(),
            en: en.into(),
        },
        earned_at: OPEN + i64::from(door) * DAY,
        source: Source::Advent { year: 2026, door },
        asset: AssetMeta {
            mime: Mime::Webp,
            tier,
            size: 512,
            width,
            height,
            digest: [door.wrapping_mul(17); 32],
            mat_framing: None,
        },
    }
}

#[allow(clippy::cast_precision_loss)]
fn hash_u32(mut v: u32) -> f32 {
    v = v.wrapping_mul(747_796_405).wrapping_add(2_891_336_453);
    v = ((v >> ((v >> 28).wrapping_add(4))) ^ v).wrapping_mul(277_803_737);
    v = (v >> 22) ^ v;
    (v as f32) / (u32::MAX as f32)
}

fn mix3(a: [f32; 3], b: [f32; 3], t: f32) -> [f32; 3] {
    let k = t.clamp(0.0, 1.0);
    [
        a[0] + (b[0] - a[0]) * k,
        a[1] + (b[1] - a[1]) * k,
        a[2] + (b[2] - a[2]) * k,
    ]
}

#[allow(clippy::cast_possible_truncation, clippy::cast_sign_loss)]
fn to_u8(c: f32) -> u8 {
    (c.clamp(0.0, 1.0) * 255.0).round() as u8
}

/// Paints a cozy 3:2 Winter Tavern architectural facade for offline visual captures.
#[allow(
    clippy::cast_precision_loss,
    clippy::cast_possible_truncation,
    clippy::cast_sign_loss,
    clippy::too_many_lines
)]
fn paint_winter_tavern_hero(width: u32, height: u32) -> Image {
    let mut bytes = vec![0u8; (width * height * 4) as usize];
    for py in 0..height {
        let v = py as f32 / height as f32;
        for px in 0..width {
            let u = px as f32 / width as f32;
            // Deep starry alpine winter night sky gradient.
            let sky_top = [0.04, 0.08, 0.17];
            let sky_low = [0.09, 0.19, 0.28];
            let mut col = mix3(sky_top, sky_low, (v * 1.45).clamp(0.0, 1.0));

            // Subtle emerald-teal winter aurora band across upper sky.
            let aurora_y = 0.12 + 0.04 * (u * 7.5).sin() + 0.025 * (u * 13.0).cos();
            let aurora =
                (-((v - aurora_y) * 14.0).powi(2)).exp() * (0.45 + 0.55 * (u * 5.0).sin().abs());
            col = mix3(col, [0.16, 0.52, 0.46], aurora * 0.28);

            // Tavern timber roof gable & facade silhouette.
            let dist_center = (u - 0.5).abs();
            let roof_line = 0.14 + dist_center * 0.42;
            let in_facade = v > roof_line && u > 0.04 && u < 0.96 && v < 0.94;
            if in_facade {
                // Warm timber walls & cozy stone plinth near the ground.
                let wood_plank = 0.5 + 0.5 * (v * 90.0).sin();
                let timber = mix3([0.16, 0.10, 0.07], [0.22, 0.14, 0.09], wood_plank * 0.35);
                let stone = mix3(
                    [0.15, 0.16, 0.19],
                    [0.21, 0.22, 0.25],
                    ((u * 28.0).sin() * (v * 20.0).cos()).abs(),
                );
                col = if v > 0.78 {
                    mix3(timber, stone, ((v - 0.78) * 12.0).clamp(0.0, 1.0))
                } else {
                    timber
                };

                // Dark carved timber framing beams framing the central doorway & wings.
                let v_beam = ((u - 0.38).abs() < 0.012
                    || (u - 0.62).abs() < 0.012
                    || (u - 0.19).abs() < 0.008
                    || (u - 0.81).abs() < 0.008)
                    && v > roof_line + 0.02;
                let h_beam = ((v - 0.22).abs() < 0.010
                    || (v - 0.41).abs() < 0.009
                    || (v - 0.59).abs() < 0.009
                    || (v - 0.78).abs() < 0.012)
                    && dist_center < 0.45;
                if v_beam || h_beam {
                    col = mix3(col, [0.08, 0.05, 0.035], 0.72);
                }

                // Warm glowing tavern ambiance radiating around center doorway & upper gable.
                let hearth_d = ((u - 0.5) * 1.6).hypot(v - 0.55);
                let hearth = (-hearth_d * 2.8).exp();
                col = mix3(col, [0.85, 0.52, 0.18], hearth * 0.36);

                // Snow-draped pine garland along the eaves & cornice.
                let eave_dist = (v - (roof_line + 0.018)).abs();
                if eave_dist < 0.024 {
                    let pine = 1.0 - (eave_dist / 0.024);
                    col = mix3(col, [0.07, 0.24, 0.15], pine * 0.85);
                }
            }

            // Crisp snow blanket along roof ridge and courtyard floor.
            let on_roof_snow = (v - roof_line).abs() < 0.018 && u > 0.03 && u < 0.97;
            if on_roof_snow {
                col = mix3(col, [0.86, 0.92, 0.98], 0.82);
            }
            if v > 0.91 {
                let snow_t = ((v - 0.91) / 0.09).clamp(0.0, 1.0);
                col = mix3(col, [0.76, 0.84, 0.92], snow_t * 0.75);
            }

            // Twinkling golden fairy lights draped beneath the eaves.
            let light_y = roof_line + 0.036 + 0.012 * ((u * 24.0).sin().abs());
            let light_u = (u * 24.0).fract() - 0.5;
            let bulb_d = (light_u / 24.0).hypot(v - light_y);
            if bulb_d < 0.018 && u > 0.06 && u < 0.94 {
                let glow = (-bulb_d * 135.0).exp();
                col = mix3(col, [1.0, 0.84, 0.38], glow * 0.85);
            }

            // Crisp stars & gentle drifting snow specks in sky / foreground.
            let gx = (u * 72.0) as u32;
            let gy = (v * 48.0) as u32;
            let star_hash = hash_u32(gx.wrapping_mul(374_761_393) ^ gy.wrapping_mul(668_265_263));
            if star_hash > 0.985 {
                let fx = (u * 72.0).fract() - 0.5;
                let fy = (v * 48.0).fract() - 0.5;
                let star_dist = fx.hypot(fy);
                if star_dist < 0.26 {
                    let bright = (1.0 - star_dist / 0.26).powi(2);
                    let tint = if v < roof_line {
                        [0.98, 0.96, 0.84]
                    } else {
                        [0.92, 0.96, 1.0]
                    };
                    col = mix3(col, tint, bright * 0.80);
                }
            }

            // Soft cozy vignette anchoring the edges of the borderless frame.
            let vig = ((u - 0.5) * 1.15).hypot((v - 0.5) * 1.15);
            let vig_mul = (1.0 - (vig - 0.45).max(0.0) * 0.55).clamp(0.55, 1.0);
            let idx = ((py * width + px) * 4) as usize;
            bytes[idx] = to_u8(col[0] * vig_mul);
            bytes[idx + 1] = to_u8(col[1] * vig_mul);
            bytes[idx + 2] = to_u8(col[2] * vig_mul);
            bytes[idx + 3] = 255;
        }
    }
    Image::new(
        Extent3d {
            width,
            height,
            depth_or_array_layers: 1,
        },
        TextureDimension::D2,
        bytes,
        TextureFormat::Rgba8UnormSrgb,
        RenderAssetUsages::RENDER_WORLD,
    )
}

#[allow(clippy::cast_precision_loss)]
fn paint_reward_art(item: &Item) -> Image {
    let width = u32::from(item.asset.width);
    let height = u32::from(item.asset.height);
    let mut bytes = vec![0u8; (width * height * 4) as usize];
    let (a, b) = match item.kind {
        Kind::Sleeve => ([0.08, 0.22, 0.20], [0.78, 0.56, 0.22]),
        Kind::Playmat => ([0.14, 0.08, 0.16], [0.86, 0.54, 0.18]),
    };
    for py in 0..height {
        let v = py as f32 / height as f32;
        for px in 0..width {
            let u = px as f32 / width as f32;
            let rad = ((u - 0.5) * 1.3).hypot((v - 0.5) * 1.3);
            let glow = (-rad * 2.4).exp();
            let col = mix3(a, b, glow * 0.85);
            let idx = ((py * width + px) * 4) as usize;
            bytes[idx] = to_u8(col[0]);
            bytes[idx + 1] = to_u8(col[1]);
            bytes[idx + 2] = to_u8(col[2]);
            bytes[idx + 3] = 255;
        }
    }
    Image::new(
        Extent3d {
            width,
            height,
            depth_or_array_layers: 1,
        },
        TextureDimension::D2,
        bytes,
        TextureFormat::Rgba8UnormSrgb,
        RenderAssetUsages::RENDER_WORLD,
    )
}
