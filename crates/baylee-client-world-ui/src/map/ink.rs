//! A small, original relief drawing in metres. Only the landscape is baked.
//! Never mix inhabitants, waypoints or ownership into a shared image.

mod districts;
mod dungeon;
mod fields;
mod highlands;
mod scenery;

use std::f32::consts::TAU;

use baylee_world_protocol::{Exit, Footprint, Point, Prop, Zone};

/// Same texture budget and 1/14 margin per edge for legacy and large zones.
pub(super) const SIZE: usize = 896;
pub(super) fn span(radius: i16) -> f32 {
    f32::from(radius) * (56. / f32::from(Point::COMPACT))
}
const INK: u32 = 0x16_21_24;
const BRASS: u32 = 0xcd_a7_60;
const LIGHT: u32 = 0xf3_d8_98;
const JADE: u32 = 0x36_73_72;

struct Brush {
    pixels: Vec<[u8; 4]>,
    seed: u32,
    metres: f32,
    scale: f32,
}

// Convert a checked movement rectangle once. Art and the terrain both use
// metres, with positive z pointing towards the bottom of the atlas.
#[derive(Clone, Copy)]
struct Site {
    x: f32,
    z: f32,
    width: f32,
    depth: f32,
}

impl Site {
    fn rect(min: baylee_world_protocol::Point, max: baylee_world_protocol::Point) -> Self {
        Self {
            x: f32::from(min.x + max.x) * 0.05,
            z: f32::from(min.z + max.z) * 0.05,
            width: f32::from(max.x - min.x) * 0.1,
            depth: f32::from(max.z - min.z) * 0.1,
        }
    }
}

fn tint(rgb: u32, strength: f32) -> u32 {
    let [_, r, g, b] = rgb.to_be_bytes();
    let channel = |v| (f32::from(v) * strength) as u8;
    u32::from_be_bytes([0, channel(r), channel(g), channel(b)])
}

impl Brush {
    fn pixel(&self, v: f32) -> i32 {
        ((v + self.metres / 2.) * self.scale).round() as i32
    }

    fn roll(&mut self, extent: f32) -> f32 {
        self.seed = self
            .seed
            .wrapping_mul(1_664_525)
            .wrapping_add(1_013_904_223);
        f32::from((self.seed >> 16) as u16) / 65_536. * extent
    }

    fn jitter(&mut self, r: f32) -> f32 {
        self.roll(2. * r) - r
    }

    fn stripe(&mut self, y: i32, from: i32, to: i32, rgb: u32) {
        if !(0..(self.pixels.len() / SIZE) as i32).contains(&y) {
            return;
        }
        let edge = |v: i32| y as usize * SIZE + v.clamp(0, SIZE as i32) as usize;
        let [_, r, g, b] = rgb.to_be_bytes();
        self.pixels[edge(from)..edge(to)].fill([r, g, b, 255]);
    }

    fn block(&mut self, x: f32, z: f32, w: f32, h: f32, rgb: u32) {
        let left = self.pixel(x - w * 0.5);
        let right = self.pixel(x + w * 0.5).max(left + 1);
        let top = self.pixel(z - h * 0.5);
        for row in top..self.pixel(z + h * 0.5).max(top + 1) {
            self.stripe(row, left, right, rgb);
        }
    }

    fn pool(&mut self, x: f32, z: f32, radius: f32, rgb: u32) {
        let (cx, cy) = (self.pixel(x), self.pixel(z));
        let r = (radius * self.scale).round() as i16;
        let radius_sq = f32::from(r).powi(2);
        for dy in -r..=r {
            let dx = (radius_sq - f32::from(dy).powi(2)).sqrt().round() as i32;
            self.stripe(cy + i32::from(dy), cx - dx, cx + dx + 1, rgb);
        }
    }

    // Graded washes, flecks of dried pigment and the darker side of the trees.
    fn heath(&mut self, ground: u32, grass: u32) {
        let half = self.metres * 0.5;
        let ratio = self.metres / 56.;
        for i in 0..7_000 {
            let x = self.jitter(half);
            let z = self.jitter(half);
            let size = ratio * if i < 1_000 { 2.3 } else { 0.41 };
            let shade = tint(ground, 0.79 + self.roll(0.39));
            let r = size * (0.32 + self.roll(0.7));
            self.pool(x, z, r, shade);
        }
        for _ in 0..6_800 {
            let x = self.jitter(half);
            let z = self.jitter(half);
            let shade = tint(grass, 0.31 + self.roll(0.74));
            let h = self.roll(0.25);
            self.block(x, z, 0.075, h, shade);
        }
    }

    fn crown(&mut self, x: f32, z: f32, r: f32) {
        self.pool(x + r * 0.26, z + r * 0.32, r, 0x22_2e_29);
        let hue = if self.roll(1.) < 0.73 {
            0x33_58_4d
        } else {
            0x65_68_3d
        };
        let paint = tint(hue, 0.74 + self.roll(0.48));
        for (dy, radius, value) in [(0., 0.94, 0.52), (-0.08, 0.8, 0.84), (-0.2, 0.6, 1.12)] {
            let shift = self.roll(TAU);
            for i in 0..12_i16 {
                let a = shift + f32::from(i) * TAU / 12.;
                let cx = x + r * (dy + a.cos() * radius * 0.53);
                let cz = z + r * (dy + a.sin() * radius * 0.53);
                let size = r * radius * (0.28 + self.roll(0.28));
                let color = tint(paint, value * (1. - 0.22 * a.sin()) + self.jitter(0.1));
                self.pool(cx, cz, size * 1.12, tint(color, 0.68));
                self.pool(cx - size * 0.2, cz - size * 0.12, size, color);
                for _ in 0..5 {
                    let leaf = 0.06 + self.roll(0.13);
                    let px = cx + size * (self.jitter(0.75) - 0.23);
                    let pz = cz + size * (self.jitter(0.68) - 0.42);
                    let pigment = tint(color, 1.25 + self.roll(0.52));
                    self.pool(px, pz, size * leaf, pigment);
                }
            }
        }
    }

    fn rose(&mut self, z: f32, r: f32) {
        for (ratio, color) in [
            (1., INK),
            (0.982, BRASS),
            (0.95, 0x33_3e_3d),
            (0.91, 0x83_76_5a),
            (0.89, 0x4c_55_50),
            (0.64, BRASS),
            (0.62, 0x2a_40_42),
            (0.38, INK),
            (0.36, LIGHT),
            (0.32, JADE),
            (0.22, 0x5c_a8_99),
            (0.11, INK),
            (0.07, BRASS),
        ] {
            self.pool(0., z, ratio * r, color);
        }
        for i in 0..32_i16 {
            let angle = f32::from(i) * TAU / 32.;
            let (dx, dz) = angle.sin_cos();
            let reach = if i % 4 == 0 { 0.51 } else { 0.22 };
            self.pool(dx * r * 0.93, z + dz * r * 0.93, 0.045, LIGHT);
            for j in 0..36_i16 {
                let t = f32::from(j) / 36.;
                let distance = r * (0.39 + t * reach);
                self.pool(
                    dx * distance,
                    z + dz * distance,
                    r * 0.025 * (1. - t),
                    BRASS,
                );
            }
        }
    }

    fn forest(&mut self) {
        for row in [-20.3, -6.5, 6.5, 20.3] {
            for i in -90..90_i16 {
                let x = f32::from(i) * 0.3;
                let z = row - 0.51 * (x * 0.52).sin();
                let r = 0.48 + self.jitter(0.13);
                self.pool(x, z, r, 0x6a_60_44);
            }
        }
        for (width, color) in [(2.6, 0x67_60_44), (1.9, 0x91_73_4e), (1.22, 0xbc_92_60)] {
            for i in -90..90_i16 {
                let z = f32::from(i) * 0.3;
                let x = (z * 0.32).sin() * 1.6 + (z * 0.68).cos() * 0.61;
                let r = width + self.jitter(0.14);
                self.pool(x, z, r, color);
            }
        }
        for _ in 0..680 {
            let z = self.jitter(25.);
            let x = (z * 0.32).sin() * 1.6 + (z * 0.68).cos() * 0.61 + self.jitter(2.);
            let size = 0.04 + self.roll(0.15);
            let color = tint(0xac_84_56, 1. + self.jitter(0.4));
            self.pool(x, z, size, color);
        }
        self.rose(-14., 6.14);
        self.rose(20., 2.85);
        for side in [-1., 1.] {
            for row in [-13., 0., 13.] {
                for j in 0..6_i16 {
                    for i in 0..7_i16 {
                        let x = side * (8.95 + f32::from(i) * 1.68 + self.jitter(0.64));
                        let z = row - 4.1 + f32::from(j) * 1.65 + self.jitter(0.58);
                        let r = 0.95 + self.roll(0.91);
                        self.crown(x, z, r);
                    }
                }
            }
            for z in [-18.2, -15.7, -13.1, -10.6] {
                let x = side * 5.1;
                self.pool(x + 0.21, z + 0.25, 0.86, INK);
                self.block(x, z, 1.45, 1.45, 0x58_67_60);
                self.block(x - 0.1, z - 0.1, 1.22, 1.22, 0xb3_b3_86);
                self.pool(x, z, 0.48, INK);
                self.pool(x, z, 0.36, JADE);
            }
        }
    }

    fn roof(&mut self, x: f32, z: f32, hue: u32) {
        self.block(x + 0.38, z + 0.46, 6.4, 5.45, 0x27_2d_28);
        self.block(x, z, 6.14, 5.14, INK);
        for side in [-1., 1.] {
            let lit = if side < 0. { 1.25 } else { 0.79 };
            for i in 0..10_i16 {
                let at = x + (2.84 - 0.29 * f32::from(i)) * side;
                for j in 0..14_i16 {
                    let row = z + (f32::from(j) - 6.5) * 0.35;
                    let color = tint(hue, lit + self.jitter(0.18));
                    self.block(at, row, 0.26, 0.34, color);
                    self.block(at - 0.1, row - 0.1, 0.05, 0.13, tint(color, 1.42));
                }
            }
            self.block(x + side * 2.94, z, 0.1, 4.88, BRASS);
            self.block(x, z + side * 2.42, 5.95, 0.09, BRASS);
        }
        self.block(x, z, 0.38, 5., INK);
        self.block(x - 0.06, z, 0.2, 5., LIGHT);
        self.block(x + 1.64, z - 1.27, 0.83, 0.86, 0x45_3c_34);
        self.block(x + 1.54, z - 1.37, 0.75, 0.75, 0xc7_a7_76);
        self.block(x + 1.54, z - 1.37, 0.39, 0.39, INK);
    }

    fn town(&mut self) {
        for x in [-17.2, 17.2] {
            self.block(x, 0., 3., 54., 0x89_7b_60);
        }
        for z in [-22.7, -14.1, -8.13, 0.98, 9.79] {
            self.block(0., z, 56., 2.18, 0x89_7b_60);
        }
        self.block(0., -7., 13., 35., 0x70_5e_4d);
        self.block(0., 18., 5.6, 16., 0xa2_90_6b);
        for _ in 0..16_000 {
            let x = self.jitter(28.);
            let z = self.jitter(27.);
            let street = (x.abs() - 17.2).abs() < 1.46
                || [-22.7, -14.1, -8.13, 0.98, 9.79]
                    .iter()
                    .any(|row| (z - row).abs() < 1.07);
            if street || (x.abs() < 2.8 && z > 10.) {
                let glint = tint(0xa2_90_6b, 0.88 + self.jitter(0.26));
                let width = 0.11 + self.roll(0.41);
                self.block(x, z, width, 0.17, glint);
            }
        }
        for row in -48..21_i16 {
            for col in -8..8_i16 {
                let x = f32::from(col) * 0.77 + if row % 2 == 0 { 0. } else { 0.38 };
                let color = tint(0xad_97_70, 1. + self.jitter(0.12));
                self.block(x, f32::from(row) * 0.5, 0.73, 0.46, color);
            }
        }
        self.rose(0., 5.28);
        self.block(0., -11., 56., 4.36, INK);
        // A deep central channel and a band of reflected sky at the quay.
        for (height, paint) in [
            (3.95, 0x68_b6_ab),
            (3.62, 0x24_88_88),
            (3.12, 0x16_60_76),
            (2.3, 0x17_45_61),
        ] {
            self.block(0., -11., 56., height, paint);
        }
        for _ in 0..630 {
            let x = self.jitter(28.);
            let z = -11. + self.jitter(1.82);
            let w = 0.25 + self.roll(1.62);
            let color = tint(0x30_93_a2, 1. + self.jitter(0.47));
            self.block(x, z, w, 0.08, color);
        }
        self.block(0., -11., 5.4, 4.4, 0x62_4d_38);
        for j in -5..=5_i16 {
            self.block(0., -11. + f32::from(j) * 0.4, 5., 0.34, BRASS);
        }
        for s in [-1., 1.] {
            self.block(s * 2.59, -11., 0.2, 4.6, LIGHT);
            for z in [-13., -9.] {
                for i in 0..30_i16 {
                    let x = (f32::from(i) * 0.81 + 3.19) * s;
                    self.block(x, z, 0.75, 0.28, 0xb9_a1_78);
                    if i % 3 == 0 {
                        self.pool(x, z, 0.24, INK);
                        self.pool(x, z, 0.13, BRASS);
                    }
                }
                self.pool(s * 2.59, z, 0.32, INK);
                self.pool(s * 2.59, z, 0.23, LIGHT);
            }
            self.block(s * 4., -7.2, 3.2, 2.2, INK);
            for i in -3..=3_i16 {
                let color = if i % 2 == 0 { JADE } else { LIGHT };
                self.block(s * 4. + f32::from(i) * 0.42, -7.2, 0.43, 1.9, color);
            }
            for (row, hue) in [(-18., 0x50_72_70), (-4., 0x98_54_36), (6., 0x80_49_36)] {
                self.roof(s * 9., row, hue);
            }
            for z in [-21.2, -15., -0.8, 2.8, 9.] {
                for _ in 0..50 {
                    let x = s * (9. + self.jitter(3.));
                    let at = z + self.jitter(0.23);
                    let paint = tint(0x5d_69_3c, 1. + self.jitter(0.34));
                    self.pool(x, at, 0.26, paint);
                    self.pool(x - 0.1, at - 0.1, 0.08, BRASS);
                }
            }
            for x in [13.66, 21.15] {
                for z in [-20.3, -6.5, 5.9, 15.4, 21.] {
                    let r = 1.17 + self.roll(0.45);
                    self.crown(s * x, z, r);
                }
            }
        }
    }

    fn finish(&mut self) {
        // Two opposing taps in a shallow relief plate suggest the same
        // north-west light on the paving, roof tiles and tree crowns.
        // Sample before washing so each pixel is independent of scan order.
        let value: Vec<u8> = self
            .pixels
            .iter()
            .map(|&[r, g, b, _]| ((u16::from(r) + 2 * u16::from(g) + u16::from(b)) / 4) as u8)
            .collect();
        // The soft falloff outside the walkable area joins the glass surround.
        for row in 0..SIZE {
            for col in 0..SIZE {
                let edge = row.min(col).min(SIZE - 1 - row.max(col));
                let wash = 0.19 + 0.81 * f32::from(edge.min(90) as u16) / 90.;
                let i = row * SIZE + col;
                let relief = if edge >= 2 {
                    let delta = 2 * SIZE + 1;
                    (f32::from(value[i + delta]) - f32::from(value[i - delta])).clamp(-68., 68.)
                        * 0.23
                } else {
                    0.
                };
                let grain = self.jitter(6.) + relief;
                let channels = &mut self.pixels[i][..3];
                for value in channels {
                    *value = (f32::from(*value) * wash + grain) as u8;
                }
            }
        }
    }
}

pub(super) fn landscape(
    zone: Zone,
    radius: i16,
    solids: &[Footprint],
    props: &[Prop],
    exits: &[Exit],
) -> Vec<u8> {
    let metres = span(radius);
    let mut brush = Brush {
        pixels: vec![[52, 69, 54, 255]; SIZE * SIZE],
        seed: 0xb7bd_5919,
        metres,
        scale: f32::from(SIZE as u16) / metres,
    };
    match zone {
        Zone::Town | Zone::Forest => {
            brush.heath(0x43_50_40, 0x86_84_51);
            if zone == Zone::Forest {
                brush.forest();
                if radius > Point::COMPACT {
                    brush.woodland(solids);
                }
            } else {
                brush.town();
            }
        }
        Zone::Dungeon => brush.dungeon(solids),
        Zone::Meadow | Zone::Fen | Zone::Ridge => brush.fields(zone, solids),
        Zone::Capital | Zone::Harbor => brush.district(zone, solids),
        Zone::Frost | Zone::Gorge | Zone::Bloom | Zone::Summit => brush.highlands(zone, solids),
    }
    brush.scenery(props);
    for gate in exits {
        brush.trail(gate);
    }
    brush.finish();
    brush.pixels.into_flattened()
}

// Two-by-two reduction keeps the tiles and fine ink from shimmering during
// travel. Outside the walkable square the ink dissolves into the panel. The
// frame in the margin belongs only to the full chart.
pub(super) fn miniature(full: &[u8]) -> Vec<u8> {
    let pixels = full.as_chunks::<4>().0;
    let side = SIZE / 2;
    let mut art = Vec::with_capacity(side * side * 4);
    for row in 0..side {
        for col in 0..side {
            let i = (row * SIZE + col) * 2;
            for channel in 0..3 {
                let sum = u16::from(pixels[i][channel])
                    + u16::from(pixels[i + 1][channel])
                    + u16::from(pixels[i + SIZE][channel])
                    + u16::from(pixels[i + SIZE + 1][channel]);
                art.push(((sum + 2) / 4) as u8);
            }
            let distance = row.min(col).min(side - 1 - row.max(col));
            let t = f32::from(distance.saturating_sub(10).min(30) as u16) / 30.;
            art.push((255. * t * t * (3. - 2. * t)) as u8);
        }
    }
    art
}
