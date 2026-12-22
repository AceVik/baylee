//! Offline `dev-control` Advent calendar fixture so visual captures can verify
//! the painterly Fantasy Winter Sanctum backdrop, carved oak & wrought-brass
//! shutters, hover animations, hinged door openings, and opened-door states
//! without touching any live gateway or user account.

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

#[cfg(not(any(target_arch = "wasm32", target_os = "android", target_os = "ios")))]
pub(crate) mod examples;
#[cfg(not(any(target_arch = "wasm32", target_os = "android", target_os = "ios")))]
mod local;

const DAY: i64 = 86_400;
const OPEN: i64 = 1_796_083_200;
const CLOSE: i64 = OPEN + 37 * DAY;
// The two designs already equipped by Page::dev_gallery.
const SLEEVE: (u8, &str, &str) = (2, "Sonnenwacht", "Sunwatch");
const PLAYMAT: (u8, &str, &str) = (3, "Gezeitenpalast", "Tidal Palace");

impl Book {
    /// Eight different designs for the offline picker, made from Baylee's own
    /// scenery. The normal calendar fixture deliberately has only four images.
    pub(crate) fn seed_gallery(&mut self, images: &mut Assets<Image>) {
        *self = Self::default();
        self.dev_owner = true;
        let sheets: [(&[u8], Kind, [_; 4]); 2] = [
            (
                include_bytes!("../../../assets/world/homelands-a.png"),
                Kind::Sleeve,
                [
                    SLEEVE,
                    (6, "Smaragdhain", "Emerald Grove"),
                    (9, "Glutkamm", "Ember Ridge"),
                    (12, "Goldene Weite", "Golden Expanse"),
                ],
            ),
            (
                include_bytes!("../../../assets/world/homelands-b.png"),
                Kind::Playmat,
                [
                    PLAYMAT,
                    (8, "Nachtwache", "Night Watch"),
                    (10, "Ahornpfad", "Maple Path"),
                    (14, "Kristallgipfel", "Crystal Peak"),
                ],
            ),
        ];
        for (bytes, kind, titles) in sheets {
            let Ok(sheet) = image::load_from_memory(bytes) else {
                continue;
            };
            let (w, h) = (sheet.width() / 2, sheet.height() / 2);
            for (n, (door, de, en)) in (0u32..).zip(titles) {
                let mut item = dev_reward(
                    door,
                    de,
                    en,
                    kind,
                    if n == 1 {
                        Finish::Special
                    } else {
                        Finish::Standard
                    },
                );
                item.asset.width *= 2;
                item.asset.height *= 2;
                let cell = sheet.crop_imm(w * (n % 2) + 3, h * (n / 2) + 3, w - 6, h - 6);
                let image = cell.resize_to_fill(
                    item.asset.width.into(),
                    item.asset.height.into(),
                    image::imageops::FilterType::Triangle,
                );
                let handle = images.add(Image::from_dynamic(
                    image,
                    true,
                    RenderAssetUsages::RENDER_WORLD,
                ));
                self.media.insert_ready_for_test(
                    AssetScope::Owned { item: item.id },
                    item.asset,
                    handle,
                );
                self.inventory.push(item);
            }
        }
        self.inventory_loaded = true;
        self.inventory_revision += 1;
        self.touch();
    }

    /// Two of those designs as personal gifts nobody has seen yet, in a closed
    /// book: the presenter (`personal`) opens them as after a sign-in.
    pub(crate) fn seed_gifts(&mut self, images: &mut Assets<Image>) {
        self.seed_gallery(images);
        self.inventory
            .retain(|item| [SLEEVE.0, PLAYMAT.0].contains(&item.id[0]));
        for item in &mut self.inventory {
            item.source = Source::Personal;
        }
    }

    /// Render a seeded inventory item in the victory sheet. No collection
    /// mutation and no completion request are involved.
    pub(crate) fn dev_prize(&self, door: u8) -> Option<baylee_account::advent::Reward> {
        if !self.dev_owner || self.owner.is_some() {
            return None;
        }
        let item = self.inventory.iter().find(|i| i.id == [door; 16])?;
        Some(baylee_account::advent::Reward {
            id: item.id,
            kind: item.kind,
            title: item.title.clone(),
            asset: item.asset,
            year: 2026,
            door,
            earned_at: item.earned_at,
        })
    }

    /// Populates an offline 2026 Winter Sanctum calendar with a rich mix of
    /// `Open`, `Solved`, `Claimed`, and `Locked` doors using the embedded
    /// painterly Fantasy 3:2 backdrop (`winter_sanctum.jpg`) and opens the
    /// borderless calendar modal immediately.
    pub(crate) fn seed_dev_calendar(&mut self, images: &mut Assets<Image>) {
        self.seed_dev_book(images);
        self.opening = None;
        self.screen = Screen::Calendar;
        self.touch();
    }

    /// The same calendar, left closed: the lobby shows its plaque as if an
    /// account held it, so a capture can watch the lobby around it.
    pub(crate) fn seed_dev_lobby(&mut self, images: &mut Assets<Image>) {
        self.seed_dev_book(images);
        self.dev_owner = true;
        self.opening = None;
        self.screen = Screen::Closed;
        self.touch();
    }

    fn seed_dev_book(&mut self, images: &mut Assets<Image>) {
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

        // Leave `hero: None` so `seasonal::mosaic` uses the embedded painterly
        // Fantasy Winter Sanctum illustration (`winter_sanctum.jpg`) directly.
        self.accept(
            Request::CurrentCalendar {},
            Ok(Response::Calendar {
                year: 2026,
                starts_at: OPEN,
                closes_at: CLOSE,
                now: OPEN + 12 * DAY,
                hero: None,
                doors,
            }),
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

#[allow(clippy::cast_precision_loss)]
fn paint_reward_art(item: &Item) -> Image {
    let width = u32::from(item.asset.width);
    let height = u32::from(item.asset.height);
    let mut bytes = vec![0u8; (width * height * 4) as usize];
    let (a, b) = match item.kind {
        Kind::Sleeve => ([0.11, 0.06, 0.04], [0.84, 0.58, 0.22]),
        Kind::Playmat => ([0.15, 0.06, 0.05], [0.90, 0.56, 0.18]),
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
