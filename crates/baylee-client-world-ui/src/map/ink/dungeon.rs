//! Echo Vault. Chiselled stone, worn inlaid floors, a few cold reflections.
//! The dark, raised silhouettes use the very same solids as pathfinding.

use super::{BRASS, Brush, Footprint, LIGHT, SIZE, tint};

const SHADE: u32 = 0x0d_16_25;
const SLATE: u32 = 0x29_3b_53;
const SILVER: u32 = 0x95_bc_ce;

impl Brush {
    pub(super) fn dungeon(&mut self, solids: &[Footprint]) {
        self.paving();
        for (z, radius) in [(-17.5, 4.35), (-5., 1.72), (5., 1.72), (20., 2.85)] {
            self.rose(z, radius);
        }
        for &shape in solids {
            match shape {
                Footprint::Rect { min, max } => {
                    let x = f32::from(min.x + max.x) * 0.05;
                    let z = f32::from(min.z + max.z) * 0.05;
                    let w = f32::from(max.x - min.x) * 0.1;
                    let h = f32::from(max.z - min.z) * 0.1;
                    self.masonry(x, z, w, h);
                }
                Footprint::Disc { center, radius } => {
                    self.column(
                        f32::from(center.x) * 0.1,
                        f32::from(center.z) * 0.1,
                        f32::from(radius) * 0.1,
                    );
                }
            }
        }
        for mount in baylee_client_world::sconces(solids).into_iter().flatten() {
            self.brazier(mount.x, mount.z + 0.44, 1.);
        }
    }

    fn paving(&mut self) {
        self.block(0., 0., 56., 56., SHADE);
        for row in -27..27_i16 {
            for col in -22..22_i16 {
                let x = f32::from(col) * 1.32 + if row % 2 == 0 { 0. } else { 0.66 };
                let z = f32::from(row);
                let frost = (x * 0.54 + z).sin() * 0.05 + (z * 0.38).cos() * 0.07;
                let stone = tint(0x56_74_82, 0.97 + self.jitter(0.13) + frost);
                self.block(x, z, 1.26, 0.94, stone);
                self.block(x, z - 0.43, 1.2, 0.08, tint(stone, 1.21));
                self.block(x, z + 0.37, 1.2, 0.12, tint(stone, 0.86));
                if self.roll(1.) < 0.18 {
                    let start = x + self.jitter(0.38);
                    for i in 0..6_i16 {
                        let dx = f32::from(i) * 0.04 + self.jitter(0.04);
                        self.block(start + dx, z - 0.43 + f32::from(i) * 0.1, 0.08, 0.13, SLATE);
                    }
                }
            }
        }
        // A gilt and turquoise border worn thin around the four halls.
        for (z, depth) in [(-16., 9.), (-5., 6.6), (5., 6.6), (16., 9.)] {
            for side in [-1., 1.] {
                for (inset, pigment) in [(0., SLATE), (0.18, BRASS), (0.39, SLATE)] {
                    self.block(0., z + side * (depth * 0.5 - inset), 41., 0.12, pigment);
                    self.block(side * (20.5 - inset), z, 0.12, depth, pigment);
                }
                for x in [-20.25, 20.25] {
                    self.pool(x, z + side * (depth * 0.5 - 0.19), 0.39, SHADE);
                    self.pool(x, z + side * (depth * 0.5 - 0.19), 0.22, BRASS);
                }
            }
        }
        for _ in 0..3_400 {
            let x = self.jitter(24.);
            let z = self.jitter(24.);
            let color = tint(SILVER, 0.58 + self.jitter(0.39));
            let w = self.roll(0.4);
            self.block(x, z, w, 0.08, color);
        }
    }

    // Deep cool shadows along the south side. A thin warm edge and evenly
    // spaced capstones make narrow partitions distinct even on the minimap.
    fn masonry(&mut self, x: f32, z: f32, w: f32, h: f32) {
        self.block(x + 0.25, z + 0.33, w + 0.43, h + 0.42, 0x20_33_45);
        self.block(x, z, w + 0.22, h + 0.22, SHADE);
        self.block(x, z, w, h, SILVER);
        self.block(x, z, (w - 0.14).max(0.), (h - 0.14).max(0.), SLATE);
        self.block(x, z, (w - 0.37).max(0.), (h - 0.37).max(0.), SHADE);
        let (long, short) = (w.max(h), w.min(h));
        let steps = (long / 1.2).round().max(1.) as u16;
        let length = long / f32::from(steps);
        for i in 0..steps {
            let pos = (f32::from(i) + 0.5) * length - long * 0.5;
            let (cx, cz, width, height) = if w > h {
                (x + pos, z, length, short)
            } else {
                (x, z + pos, short, length)
            };
            if i == 0 || i + 1 == steps || i % 5 == 0 {
                let size = width.min(height).min(1.35);
                self.block(cx, cz, size, size, BRASS);
                self.block(cx, cz, size * 0.8, size * 0.8, SHADE);
                self.pool(cx, cz, size * 0.21, SLATE);
                self.pool(cx, cz, size * 0.11, LIGHT);
            } else {
                let color = tint(SLATE, 0.9 + self.jitter(0.22));
                self.block(
                    cx,
                    cz,
                    (width - 0.34).max(0.),
                    (height - 0.34).max(0.),
                    color,
                );
                self.block(
                    cx,
                    cz - height * 0.3,
                    (width - 0.4).max(0.),
                    0.07,
                    0x4a_63_7a,
                );
            }
        }
    }

    pub(super) fn column(&mut self, x: f32, z: f32, radius: f32) {
        self.pool(x + 0.33, z + 0.42, radius * 1.13, SLATE);
        for (ratio, color) in [
            (1.1, SHADE),
            (0.98, BRASS),
            (0.85, SHADE),
            (0.7, SILVER),
            (0.61, SLATE),
            (0.33, SHADE),
            (0.21, LIGHT),
        ] {
            self.pool(x, z, ratio * radius, color);
        }
    }

    pub(super) fn brazier(&mut self, x: f32, z: f32, scale: f32) {
        let reach = 2.9 * scale;
        let (cx, cz) = (self.pixel(x), self.pixel(z));
        let radius = self.pixel(reach) - self.pixel(0.);
        for row in (cz - radius).max(0)..(cz + radius).min(SIZE as i32) {
            for col in (cx - radius).max(0)..(cx + radius).min(SIZE as i32) {
                let d = f32::from((col - cx) as i16).hypot(f32::from((row - cz) as i16));
                let heat = (1. - d / f32::from(radius as i16)).max(0.).powi(2);
                let pixel = &mut self.pixels[row as usize * SIZE + col as usize];
                for (c, glow) in pixel.iter_mut().zip([217., 94., 13.]) {
                    *c = (f32::from(*c) + heat * glow) as u8;
                }
            }
        }
        for (r, color) in [
            (0.51, SHADE),
            (0.4, 0xff_85_1c),
            (0.25, 0xff_e8_68),
            (0.14, 0xff_ff_db),
        ] {
            self.pool(x, z, r * scale, color);
        }
    }
}
