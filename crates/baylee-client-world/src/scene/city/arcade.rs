//! Travertine arcades. All four faces are dressed: a street can be
//! approached from any of its neighbouring courts.
use super::{
    BRONZE, COPPER, District, GOLD, INK, IRON, IVORY, Lot, MOSS, Painter, Patch, RUBY, SAND, TEAL,
    TIMBER,
    roof::{self, Crown},
    signs::Inn,
};
use bevy::prelude::*;
use std::f32::consts::PI;

pub(super) struct House {
    storeys: usize,
    plaster: u32,
    crest: u32,
    crown: Crown,
    inn: Option<Inn>,
}

impl House {
    pub(super) fn for_lot(district: District, index: usize) -> Self {
        use Crown::{Atlas, Belfry, Dome, Hip, Lantern};
        // Roofline in rows from north to south. Lower arcades surround
        // the market so even a steep camera sees the central instrument.
        let (storeys, crown, crest) = match district {
            District::Heights => [
                (2, Dome, TEAL),
                (2, Hip, RUBY),
                (2, Belfry, INK),
                (2, Atlas, TEAL),
                (2, Lantern, MOSS),
                (1, Hip, INK),
                (1, Hip, TEAL),
                (2, Hip, RUBY),
                (2, Hip, TEAL),
                (1, Hip, RUBY),
                (1, Lantern, INK),
                (2, Dome, MOSS),
                (2, Belfry, RUBY),
                (2, Hip, TEAL),
                (2, Hip, MOSS),
                (2, Lantern, INK),
            ][index],
            District::Docks => [
                (2, Hip, INK),
                (2, Hip, MOSS),
                (2, Lantern, TEAL),
                (2, Hip, RUBY),
                (1, Hip, TEAL),
                (2, Lantern, RUBY),
                (2, Hip, INK),
                (1, Hip, MOSS),
            ][index],
        };
        let plaster = [0xe3_bd_87, 0xcb_89_69, 0xe7_cd_9b, 0xbc_ad_87, 0xdc_aa_76][index % 5];
        Self {
            storeys,
            plaster,
            crest,
            crown,
            inn: match (district, index) {
                (District::Docks, 5) => Some(Inn::BlueCup),
                (District::Docks, 6) => Some(Inn::TwoAnchors),
                _ => None,
            },
        }
    }

    fn eave(&self) -> f32 {
        let centimetres = if self.storeys == 2 { 526. } else { 314. };
        centimetres / 100.
    }

    pub(super) fn height(&self) -> f32 {
        self.eave() + self.crown.rise()
    }

    pub(super) fn sign(&self, draw: &mut Painter, lot: Lot, owner: Entity) {
        if self.crown == Crown::Atlas {
            roof::orrery(draw, owner, lot.at + Vec3::Y * (self.eave() + 2.77));
        }
    }

    pub(super) fn build(&self, size: Vec2, detail: bool) -> Patch {
        let mut stone = Patch::default();
        let top = self.eave();
        // Clear narrow ledges for sills, piers, cornices and the shadow
        // behind the arcade. Keep the footing inside the authored rectangle.
        let mut slab = |y, h, lip: f32, paint| {
            stone.block(Vec3::Y * y, Vec3::new(size.x + lip, h, size.y + lip), paint);
        };
        slab(top * 0.5, top, -0.5, self.plaster);
        slab(0.13, 0.28, -0.04, IRON);
        slab(0.33, 0.15, -0.12, BRONZE);
        slab(top - 0.08, 0.20, 0., TIMBER);
        if detail {
            slab(0.45, 0.09, -0.07, SAND);
            slab(2.94, 0.14, -0.12, BRONZE);
            slab(3.045, 0.07, 0.01, SAND);
            slab(top - 0.2, 0.048, -0.07, GOLD);
        }
        for normal in [Vec3::Z, Vec3::X, Vec3::NEG_Z, Vec3::NEG_X] {
            let front = normal.x == 0.;
            let face = Face {
                normal,
                right: Vec3::Y.cross(normal),
                depth: (if front { size.y } else { size.x }) * 0.5 - 0.25,
                length: if front { size.x } else { size.y },
            };
            face.arcade(&mut stone, self, detail);
        }
        self.crown.paint(&mut stone, size, top, self.crest, detail);
        if detail && let Some(inn) = self.inn {
            inn.hang(&mut stone, Vec3::new(0., 2.96, size.y * 0.5));
        }
        stone
    }
}

struct Face {
    normal: Vec3,
    right: Vec3,
    depth: f32,
    length: f32,
}

impl Face {
    fn panel(&self, wall: &mut Patch, at: Vec3, width: f32, height: f32, dye: u32) {
        let span = self.right * (width * 0.5);
        let rise = Vec3::Y * height;
        wall.quad(
            at - span,
            at + span,
            at + span + rise,
            at - span + rise,
            dye,
        );
    }

    fn beam(&self, wall: &mut Patch, at: Vec3, size: Vec3, dye: u32) {
        wall.block(
            at,
            size.x * self.right.abs() + size.y * Vec3::Y + size.z * self.normal.abs(),
            dye,
        );
    }

    fn arcade(&self, art: &mut Patch, house: &House, detail: bool) {
        let count = if self.length < 5. { 2 } else { 3 };
        let pitch = (self.length - 0.58) / count as f32;
        for i in 0..=count {
            let pier =
                self.normal * self.depth + self.right * ((i as f32 - count as f32 * 0.5) * pitch);
            let height = house.eave() - 0.27;
            self.beam(
                art,
                pier + Vec3::Y * (height * 0.5),
                Vec3::new(0.19, height, 0.28),
                TIMBER,
            );
            if detail {
                for (y, h, dye) in [
                    (0.54, 0.23, SAND),
                    (0.69, 0.07, COPPER),
                    (1.94, 0.11, BRONZE),
                    (2.04, 0.1, SAND),
                ] {
                    self.beam(art, pier + Vec3::Y * y, Vec3::new(0.31, h, 0.38), dye);
                }
                self.beam(
                    art,
                    pier + self.normal * 0.14 + Vec3::Y * 1.3,
                    Vec3::new(0.094, 1.22, 0.035),
                    IVORY,
                );
            }
            if i == count {
                continue;
            }
            let at = pier + self.right * (pitch * 0.5);
            let door = count == 3 && i == 1;
            self.arch(art, at, pitch, door, detail);
            if house.storeys > 1 {
                self.upper(art, at, house.crest, door, detail);
            }
        }
    }

    fn arch(&self, art: &mut Patch, sill: Vec3, pitch: f32, door: bool, detail: bool) {
        let along = self.right;
        let out = self.normal;
        let foot = sill + Vec3::Y * if door { 0.01 } else { 0.49 };
        let span = pitch * 0.44;
        let base = sill + Vec3::Y * 1.99;
        self.panel(art, foot + out * 0.036, 2. * span, 1.99 - foot.y, IRON);
        let glass = if door { 0x7d_42_2d } else { 0xe5_95_4c };
        self.panel(art, foot + out * 0.049, span * 1.61, 1.97 - foot.y, glass);
        if detail {
            self.beam(
                art,
                foot + out * 0.1,
                Vec3::new(1.86 * span, 0.1, 0.24),
                SAND,
            );
            self.panel(art, foot + out * 0.064, 0.067, 1.97 - foot.y, IRON);
            for sign in [-1., 1.] {
                let x = along * (sign * span);
                self.panel(
                    art,
                    foot + x * 0.62 + out * 0.064,
                    0.044,
                    1.97 - foot.y,
                    BRONZE,
                );
                if door {
                    art.bud(
                        foot + x * 0.19 + out * 0.125 + Vec3::Y * 0.98,
                        Vec3::splat(0.062),
                        GOLD,
                    );
                }
            }
            self.panel(
                art,
                sill + out * 0.075 + Vec3::Y * 1.68,
                span * 1.85,
                0.07,
                TIMBER,
            );
        }
        let count = if detail { 10 } else { 5 };
        let arc = |i: usize, k| {
            let (s, c) = (PI * i as f32 / count as f32).sin_cos();
            (along * (span * c) + Vec3::Y * (0.667 * s)) * k
        };
        let centre = base + out * 0.057;
        for i in 0..count {
            let a = arc(i, 1.);
            let b = arc(i + 1, 1.);
            art.tri(
                centre,
                centre + a,
                centre + b,
                if i % 2 == 0 { INK } else { TEAL },
            );
            if detail {
                let lip = base + out * 0.132;
                let face = if i % 2 == 0 { IVORY } else { SAND };
                art.quad(lip + a, lip + a * 1.16, lip + b * 1.16, lip + b, face);
                art.quad(centre + a, lip + a, lip + b, centre + b, BRONZE);
                art.tri(
                    centre + out * 0.02,
                    centre + a + out * 0.023,
                    centre + a * 0.91 + b * 0.09 + out * 0.023,
                    COPPER,
                );
            }
        }
    }

    fn upper(&self, art: &mut Patch, at: Vec3, dye: u32, balcony: bool, detail: bool) {
        let sill = at + Vec3::Y * 3.41;
        self.panel(art, sill + self.normal * 0.018, 1.13, 1.29, TIMBER);
        self.panel(art, sill + self.normal * 0.032, 0.86, 1.15, 0xf2_b7_5f);
        if !detail {
            return;
        }
        self.panel(art, sill + self.normal * 0.047, 0.071, 1.16, TIMBER);
        self.panel(
            art,
            sill + self.normal * 0.061 + Vec3::Y * 0.8,
            0.96,
            0.045,
            TIMBER,
        );
        self.beam(
            art,
            sill + self.normal * 0.13,
            Vec3::new(1.25, 0.101, 0.26),
            SAND,
        );
        for sign in [-1., 1.] {
            let edge = self.right * (sign * 0.625);
            self.panel(art, sill + edge + self.normal * 0.042, 0.198, 1.23, dye);
            if balcony {
                let top = sill + edge + self.normal * 0.37;
                self.beam(
                    art,
                    top + Vec3::Y * 0.28,
                    Vec3::new(0.066, 0.57, 0.066),
                    BRONZE,
                );
            }
        }
        if balcony {
            self.beam(
                art,
                sill + self.normal * 0.24,
                Vec3::new(1.46, 0.075, 0.44),
                TIMBER,
            );
            self.beam(
                art,
                sill + self.normal * 0.37 + Vec3::Y * 0.56,
                Vec3::new(1.36, 0.052, 0.091),
                GOLD,
            );
            self.panel(art, sill + self.normal * 0.39, 0.66, 0.5, dye);
            let p = sill + self.normal * 0.42 + Vec3::Y * 0.24;
            let x = self.right * 0.105;
            let y = Vec3::Y * 0.19;
            art.quad(p - x, p - y, p + x, p + y, GOLD);
        }
    }
}
