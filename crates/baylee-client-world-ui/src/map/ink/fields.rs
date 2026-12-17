//! Roads and terrain for the three open-air regions. Every patch of
//! barley, pool, orchard and rock follows a solid on the realm projection.

use super::{BRASS, Brush, Footprint, INK, LIGHT, Point, Site, Zone, tint};

impl Brush {
    pub(super) fn fields(&mut self, zone: Zone, solids: &[Footprint]) {
        let (ground, grass, road) = match zone {
            Zone::Meadow => (0x78_82_46, 0xf6_c6_54, 0xe7_b9_74),
            Zone::Fen => (0x37_60_58, 0x91_ca_8c, 0xb5_98_60),
            _ => (0x51_3a_3a, 0xaa_67_4a, 0xba_80_61),
        };
        self.block(0., 0., self.metres, self.metres, ground);
        self.heath(ground, grass);
        if self.metres > 56. {
            self.roads(zone, road);
        } else {
            self.legacy_roads(zone, road);
        }
        self.decorate_fields(zone, solids, road);
    }

    fn legacy_roads(&mut self, zone: Zone, road: u32) {
        for (extent, tone) in [(1.98, 0.45), (1.72, 0.71), (1.36, 1.)] {
            let pigment = tint(road, tone);
            let (lo, hi) = if zone == Zone::Ridge {
                (-25., 0.)
            } else {
                (-25., 25.)
            };
            for i in 0..=240_i16 {
                let x = lo + (hi - lo) * f32::from(i) / 240.;
                let z = match zone {
                    Zone::Meadow => 1.,
                    Zone::Fen => (-0.65 * x).clamp(0., 6.5),
                    _ => 0.,
                };
                let r = extent + self.jitter(0.1);
                self.pool(x, z, r, pigment);
                let z = f32::from(i) * 0.105;
                let r = extent * 0.88 + self.jitter(0.08);
                self.pool(0., if zone == Zone::Meadow { -z } else { z }, r, pigment);
            }
        }
    }

    fn decorate_fields(&mut self, zone: Zone, solids: &[Footprint], road: u32) {
        if zone == Zone::Fen {
            for i in -28..=28_i16 {
                let tone = tint(road, if i % 3 == 0 { 0.72 } else { 0.84 });
                self.block(0., 12.8 + f32::from(i) * 0.36, 2.4, 0.3, tone);
            }
        }
        for &shape in solids {
            match shape {
                Footprint::Rect { min, max } => {
                    let site = Site::rect(min, max);
                    if zone == Zone::Meadow {
                        self.grain(site);
                    } else {
                        self.basin(site, zone == Zone::Ridge);
                    }
                }
                Footprint::Disc { center, radius } => {
                    let x = f32::from(center.x) * 0.1;
                    let z = f32::from(center.z) * 0.1;
                    let size = f32::from(radius).min(30.) * 0.1;
                    match zone {
                        Zone::Meadow if radius >= 20 && center.within(Point::COMPACT) => {
                            self.windmill(x, z);
                        }
                        Zone::Ridge if radius >= 20 && center.within(Point::COMPACT) => {
                            self.mine(x, z);
                        }
                        Zone::Ridge => self.basalt(x, z, size),
                        _ => self.crown(x, z, (size + 0.58).min(1.9)),
                    }
                }
            }
        }
    }

    fn grain(&mut self, Site { x, z, width, depth }: Site) {
        self.block(x, z, width, depth, 0x6a_56_36);
        for i in 0..22_i16 {
            let x = x + width * ((f32::from(i) + 0.5) / 22. - 0.5);
            let color = tint(0xde_a4_40, 1. + self.jitter(0.17));
            self.block(x, z, width * 0.039, depth, color);
            for _ in 0..20 {
                let z = z + self.jitter(depth * 0.48);
                self.block(x, z, 0.11, 0.16, LIGHT);
            }
        }
    }

    fn windmill(&mut self, x: f32, z: f32) {
        for (r, color) in [
            (2.32, INK),
            (2.12, LIGHT),
            (1.85, 0x91_49_35),
            (1.6, 0xab_63_41),
        ] {
            self.pool(x, z, r, color);
        }
        for angle in [0.62_f32, 2.19, 3.76, 5.33] {
            let (sin, cos) = angle.sin_cos();
            for i in 0..50_i16 {
                let t = f32::from(i) / 50.;
                let x = x + 3.1 * cos * t;
                let z = z + 3.1 * sin * t;
                self.pool(x, z, 0.16 + 0.36 * t, INK);
                self.pool(x, z, 0.11 + 0.28 * t, LIGHT);
            }
        }
        self.pool(x, z, 0.48, INK);
        self.pool(x, z, 0.29, BRASS);
    }

    fn mine(&mut self, x: f32, z: f32) {
        self.block(x, z, 4.8, 4.8, INK);
        self.block(x, z, 3.6, 3.6, 0x9a_52_39);
        self.pool(x, z, 1.5, INK);
        for side in [-1., 1.] {
            self.block(x + 2. * side, z, 0.32, 5.2, BRASS);
            self.block(x, z + 2. * side, 5.2, 0.32, BRASS);
        }
        for i in 0..10_i16 {
            let t = f32::from(i) * 0.34;
            self.block(x, z + 2.5 + t, 1.86, 0.19, 0x70_47_35);
        }
        for side in [-1., 1.] {
            self.block(x + 0.52 * side, z + 3.4, 0.16, 5.8, LIGHT);
        }
    }

    pub(super) fn basalt(&mut self, x: f32, z: f32, size: f32) {
        for _ in 0..9 {
            let x = x + self.jitter(size * 0.73);
            let z = z + self.jitter(size * 0.73);
            let r = size * (0.25 + self.roll(0.34));
            self.pool(x + 0.13, z + 0.13, r, INK);
            self.pool(x, z, r, 0x60_54_59);
            self.pool(x - 0.18, z - 0.18, r * 0.57, 0x91_83_78);
        }
    }

    fn basin(&mut self, Site { x, z, width, depth }: Site, magma: bool) {
        let (rim, inner, shine) = if magma {
            (0xcd_43_23, 0x78_29_24, 0xff_b8_36)
        } else {
            (0x43_a4_91, 0x18_48_59, 0x7d_dd_d1)
        };
        for (inset, pigment) in [(0., INK), (0.26, rim), (0.65, inner)] {
            self.block(
                x,
                z,
                (width - inset).max(0.),
                (depth - inset).max(0.),
                pigment,
            );
        }
        for i in 0..170_i16 {
            let t = f32::from(i) / 170. - 0.5;
            let dx = x + t * width;
            if magma {
                let dz = z + (t * 13.).sin() * depth * 0.2 + self.jitter(0.23);
                self.pool(dx, dz, 0.51, rim);
                self.pool(dx, dz, 0.24, shine);
            } else {
                let dz = z + self.jitter(depth * 0.43);
                let color = tint(shine, 0.48 + self.roll(0.52));
                self.block(dx, dz, 0.61, 0.08, color);
                if i % 6 == 0 {
                    let dz = z + (depth * 0.5 - 0.33) * if i % 4 == 0 { 1. } else { -1. };
                    self.pool(dx, dz, 0.25, 0x6b_93_42);
                    self.pool(dx, dz, 0.11, LIGHT);
                }
            }
        }
    }
}
