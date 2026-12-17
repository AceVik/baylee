//! Cartography of the outer roads. Draw the terrain's centre lines and
//! realm-authored footprints in metres, then decorate the named landmarks.

use super::{BRASS, Brush, Footprint, INK, LIGHT, Point, Site, Zone, tint};
use baylee_client_world::map_roads;

impl Brush {
    pub(super) fn roads(&mut self, zone: Zone, road: u32) {
        let main = match zone {
            Zone::Frost | Zone::Gorge | Zone::Summit => 1,
            _ => 2,
        };
        for (width, tone) in [(1.87, 0.47), (1.57, 0.82), (1.23, 1.)] {
            for (index, line) in map_roads(zone).iter().enumerate() {
                let width = if index < main { width } else { width * 0.51 };
                for ends in line.windows(2) {
                    let (x, z) = ends[0];
                    let dx = f32::from(ends[1].0 - x) * 0.1;
                    let dz = f32::from(ends[1].1 - z) * 0.1;
                    let count = (dx.hypot(dz) * 4.).ceil().max(1.) as u16;
                    for step in 0..=count {
                        let along = f32::from(step) / f32::from(count);
                        let radius = width + self.jitter(0.09);
                        let shade = tint(road, tone + self.jitter(0.055));
                        self.pool(
                            f32::from(x) * 0.1 + along * dx,
                            f32::from(z) * 0.1 + along * dz,
                            radius,
                            shade,
                        );
                    }
                }
            }
        }
    }

    pub(super) fn woodland(&mut self, solids: &[Footprint]) {
        self.roads(Zone::Forest, 0xbc_92_60);
        for &shape in solids {
            match shape {
                Footprint::Disc { center, radius } if !center.within(Point::COMPACT) => {
                    let size = (f32::from(radius) * 0.1 + 0.5).clamp(0.6, 2.7);
                    self.crown(f32::from(center.x) * 0.1, f32::from(center.z) * 0.1, size);
                }
                Footprint::Rect { min, max } if !min.within(Point::COMPACT) => {
                    self.lagoon(Site::rect(min, max), 0x24_6c_75);
                }
                _ => {}
            }
        }
    }

    pub(super) fn highlands(&mut self, zone: Zone, solids: &[Footprint]) {
        let (ground, grass, road) = match zone {
            Zone::Frost => (0xa5_c0_ce, 0xf2_fa_ff, 0x78_95_b6),
            Zone::Gorge => (0xa0_53_30, 0xff_b8_66, 0xed_b5_6b),
            Zone::Bloom => (0x4c_3c_6c, 0xee_8f_f9, 0x93_8f_cd),
            _ => (0x33_44_57, 0x50_e3_dd, 0x8c_ad_b5),
        };
        self.block(0., 0., self.metres, self.metres, ground);
        self.heath(ground, grass);
        self.roads(zone, road);
        for &shape in solids {
            match shape {
                Footprint::Rect { min, max } => {
                    let site = Site::rect(min, max);
                    match zone {
                        Zone::Frost => self.lagoon(site, 0x58_bc_e0),
                        Zone::Gorge => self.lagoon(site, 0x1d_a2_93),
                        Zone::Bloom => self.lagoon(site, 0x66_7a_cf),
                        _ => self.rampart(site),
                    }
                }
                Footprint::Disc { center, radius } => {
                    let x = f32::from(center.x) * 0.1;
                    let z = f32::from(center.z) * 0.1;
                    let r = f32::from(radius.min(38)) * 0.1;
                    match zone {
                        Zone::Bloom => self.flowering(x, z, r),
                        Zone::Frost if radius < 20 => self.fir(x, z, r),
                        Zone::Gorge if radius < 20 => self.palm(x, z, r),
                        Zone::Summit if radius < 20 => self.basalt(x, z, r),
                        _ => self.spire(x, z, r, zone),
                    }
                }
            }
        }
    }

    fn lagoon(&mut self, Site { x, z, width, depth }: Site, water: u32) {
        for (inset, tone) in [(0., 0.34), (0.32, 1.42), (1., 0.83), (2., 0.59)] {
            self.block(
                x,
                z,
                (width - inset).max(0.),
                (depth - inset).max(0.),
                tint(water, tone),
            );
        }
        for _ in 0..92 {
            let at = x + self.jitter(width * 0.42);
            let edge = z + self.jitter(depth * 0.45);
            let glint = tint(water, 1.12 + self.jitter(0.36));
            self.block(at, edge, width * 0.12, 0.17, glint);
        }
    }

    fn rampart(&mut self, Site { x, z, width, depth }: Site) {
        self.block(x + 0.3, z + 0.5, width, depth, INK);
        self.block(x, z, width, depth, 0x68_75_83);
        self.block(x, z - depth * 0.37, width, 0.23, 0xa0_ef_ed);
        let along_x = width > depth;
        for i in -4..=4_i16 {
            let offset = f32::from(i) * 0.11;
            let dx = if along_x { width * offset } else { 0. };
            let dz = if along_x { 0. } else { depth * offset };
            self.block(x + dx, z + dz, 0.41, 0.41, 0x3d_4c_61);
        }
    }

    fn fir(&mut self, x: f32, z: f32, r: f32) {
        for (shift, size, hue) in [
            (0.25, 1.3, 0x48_6c_7b),
            (0., 1.15, INK),
            (-0.2, 0.94, 0x25_66_77),
            (-0.4, 0.64, 0xce_f4_ff),
            (-0.56, 0.33, 0xff_ff_ff),
        ] {
            self.pool(x, z + shift * r, size * r, hue);
        }
    }

    fn palm(&mut self, x: f32, z: f32, r: f32) {
        self.pool(x, z + 0.3, 0.74 * r, INK);
        for side in 0..7_i16 {
            let (sin, cos) = (f32::from(side) * 0.9).sin_cos();
            for j in 0..10_i16 {
                let along = f32::from(j) * 0.16 * r;
                let tone = if side % 2 == 0 {
                    0x61_a4_55
                } else {
                    0x37_7c_58
                };
                self.pool(
                    x + sin * along,
                    z + cos * along,
                    r * 0.35 - along * 0.15,
                    tone,
                );
            }
        }
        self.pool(x, z, r * 0.33, BRASS);
    }

    fn flowering(&mut self, x: f32, z: f32, r: f32) {
        self.pool(x + 0.21, z + 0.45, r * 1.35, INK);
        for i in 0..17_i16 {
            let (sin, cos) = (f32::from(i) * 2.4).sin_cos();
            let distance = 1. - f32::from(i) / 17.;
            let cx = x + r * distance * sin;
            let cz = z + r * distance * cos;
            let color = tint(0xcf_79_ed, 1.08 - distance * 0.41 + self.jitter(0.14));
            self.pool(cx, cz, r * 0.57, color);
            self.pool(cx - r * 0.16, cz - r * 0.2, r * 0.19, 0xff_ba_ee);
        }
        if r > 2.5 {
            self.pool(x, z, r * 0.29, LIGHT);
        }
    }

    fn spire(&mut self, x: f32, z: f32, r: f32, zone: Zone) {
        let tone = match zone {
            Zone::Frost => 0x91_d8_f4,
            Zone::Gorge => 0xf2_88_44,
            _ => 0x4d_d6_d7,
        };
        self.pool(x + 0.21, z + 0.31, r * 1.12, INK);
        for (ratio, light) in [(1., 0.55), (0.85, 1.), (0.63, 0.66), (0.44, 1.38)] {
            self.pool(
                x - r * (1. - ratio) * 0.35,
                z - r * (1. - ratio) * 0.35,
                r * ratio,
                tint(tone, light),
            );
        }
        if r >= 3. {
            self.pool(x, z, 0.47 * r, INK);
            self.pool(x, z, 0.37 * r, BRASS);
            self.pool(x, z, 0.23 * r, LIGHT);
            for (dx, dz) in [(-1., 0.), (1., 0.), (0., -1.), (0., 1.)] {
                self.pool(x + r * dx, z + r * dz, r * 0.18, LIGHT);
            }
        }
    }
}
