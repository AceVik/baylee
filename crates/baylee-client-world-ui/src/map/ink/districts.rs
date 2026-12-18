//! The twin districts use the same stone paving and turquoise roofs. Draw
//! the negative space between harbour piers directly from the water bounds.

use super::{BRASS, Brush, Footprint, INK, JADE, LIGHT, Site, Zone, tint};

impl Brush {
    pub(super) fn district(&mut self, zone: Zone, solids: &[Footprint]) {
        let docks = zone == Zone::Harbor;
        self.block(0., 0., 56., 56., 0x56_5f_5c);
        for i in -55..=55_i16 {
            let z = f32::from(i) * 0.52;
            for j in -35..=35_i16 {
                let x = f32::from(j) * 0.87 + if i % 2 == 0 { 0. } else { 0.43 };
                let stone = if x.abs() < 1.8 || z.abs() < 1.9 {
                    0xc3_a0_72
                } else {
                    0x92_88_72
                };
                let color = tint(stone, 1. + self.jitter(0.13));
                self.block(x, z, 0.82, 0.48, color);
            }
        }
        for center in [-12., 0., 12.] {
            for side in [-1., 1.] {
                self.block(center + side * 2.2, 0., 0.16, 54., BRASS);
                self.block(0., center + side * 2.2, 54., 0.16, BRASS);
            }
        }
        if docks {
            self.moorings();
        } else {
            self.rose(0., 5.6);
        }
        for &shape in solids {
            match shape {
                Footprint::Rect { min, max } => {
                    let site = Site::rect(min, max);
                    if docks && min.z >= 40 {
                        self.water(site);
                    } else {
                        self.tiled_roof(site);
                    }
                }
                Footprint::Disc { center, radius } => {
                    let x = f32::from(center.x) * 0.1;
                    let z = f32::from(center.z) * 0.1;
                    let r = f32::from(radius).min(30.) * 0.1;
                    self.dome(x, z, r, if docks { 0xbd_5e_41 } else { JADE });
                }
            }
        }
        if docks {
            for x in [-6.5, 6.5] {
                self.sloop(x, 11.);
            }
        }
    }

    fn tiled_roof(&mut self, Site { x, z, width, depth }: Site) {
        self.block(x + 0.27, z + 0.3, width, depth, 0x41_38_30);
        self.block(x, z, width, depth, INK);
        if depth <= 2. {
            for i in -4..=4_i16 {
                let at = x + f32::from(i) * width / 9.;
                let color = if i % 2 == 0 { JADE } else { LIGHT };
                self.block(at, z, width * 0.11, depth * 0.87, color);
            }
            return;
        }
        let color = if self.roll(1.) < 0.74 {
            JADE
        } else {
            0x98_4b_36
        };
        for i in -8..=8_i16 {
            for j in -7..=7_i16 {
                let value = if i < 0 { 1.36 } else { 0.82 };
                let tone = tint(color, value + self.jitter(0.18));
                self.block(
                    x + f32::from(i) * width / 18.,
                    z + f32::from(j) * depth / 16.,
                    width * 0.053,
                    depth * 0.06,
                    tone,
                );
            }
        }
        self.block(x, z, 0.18, depth, BRASS);
        for side in [-1., 1.] {
            self.block(x, z + depth * 0.47 * side, width, 0.1, LIGHT);
        }
        if depth > 6. {
            self.dome(x, z, width.min(depth) * 0.35, color);
        }
    }

    fn dome(&mut self, x: f32, z: f32, r: f32, color: u32) {
        self.pool(x, z, r, INK);
        self.pool(x, z, r * 0.92, BRASS);
        for i in 0..15_i16 {
            let t = f32::from(i) / 15.;
            self.pool(
                x - t * r * 0.42,
                z - t * r * 0.47,
                (1. - t) * 0.84 * r,
                tint(color, 0.68 + t * 1.42),
            );
        }
        self.pool(x, z, 0.37 * r, INK);
        self.pool(x, z, 0.3 * r, BRASS);
        self.pool(x - 0.1, z - 0.1, 0.16 * r, LIGHT);
    }

    fn moorings(&mut self) {
        self.block(0., 16., 56., 24., 0x13_38_4c);
        for x in [-12., 0., 12.] {
            self.block(x, 10., 4., 12., INK);
            for j in 0..30_i16 {
                let z = 4.2 + 0.4 * f32::from(j);
                let tone = tint(0xa6_78_4b, 1. + self.jitter(0.18));
                self.block(x, z, 3.92, 0.34, tone);
                if j % 4 == 0 {
                    for side in [-1., 1.] {
                        self.pool(x + side * 1.79, z, 0.26, INK);
                        self.pool(x + side * 1.79, z, 0.16, LIGHT);
                    }
                }
            }
        }
    }

    fn water(&mut self, Site { x, z, width, depth }: Site) {
        for i in 0..70_i16 {
            let t = (f32::from(i) + 0.5) / 70. - 0.5;
            let at = z + t * depth;
            let tone = tint(0x24_76_8f, (1.64 - at * 0.049).clamp(0.48, 1.5));
            self.block(x, at, width, depth / 69., tone);
            for _ in 0..4 {
                let edge = x + self.jitter(width * 0.44);
                let glint = tint(tone, 0.72 + self.roll(1.05));
                self.block(edge, at, width * 0.08, 0.08, glint);
            }
        }
    }

    fn sloop(&mut self, x: f32, z: f32) {
        for i in -36..=36_i16 {
            let at = f32::from(i) / 36.;
            let span = 3.33 * (1. - at.powi(2));
            self.block(x, z + 4.1 * at, span + 0.22, 0.13, INK);
            self.block(x, z + 4.1 * at, span, 0.12, 0x89_58_36);
            if i.abs() < 14 {
                self.block(x, z + 4.1 * at, span * 0.86, 0.11, LIGHT);
            }
        }
        self.block(x, z, 4.5, 0.26, INK);
        self.pool(x, z, 0.32, BRASS);
    }
}
