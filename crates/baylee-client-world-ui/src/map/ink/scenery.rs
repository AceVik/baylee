//! Cartographic signs for the realm's modular scenery. Orient the roof
//! ridges, lintels and fence rails along the same local X axis as the scene.

use baylee_world_protocol::{Exit, Model};

use super::{BRASS, Brush, INK, JADE, LIGHT, Prop, tint};

impl Brush {
    // The compass pin marks explicit travel. Inlaid arrowheads beyond
    // the pin show where one may simply continue walking instead.
    pub(super) fn trail(&mut self, gate: &Exit) {
        let dx = f32::from(gate.edge.x - gate.at.x);
        let dz = f32::from(gate.edge.z - gate.at.z);
        let length = dx.hypot(dz);
        if length == 0. {
            return;
        }
        let reach = length * 0.1;
        let spacing = (reach / 6.).max(0.87);
        for step in 0..(reach / spacing) as u16 {
            let along = reach - f32::from(step) * spacing;
            let x = f32::from(gate.at.x) * 0.1 + along * dx / length;
            let z = f32::from(gate.at.z) * 0.1 + along * dz / length;
            for (size, colour) in [(0.23, INK), (0.12, LIGHT)] {
                for i in -10..=10_i16 {
                    let t = f32::from(i) * 0.54 / length;
                    self.pool(
                        x + t * dz - t.abs() * dx,
                        z - t * dx - t.abs() * dz,
                        size,
                        colour,
                    );
                }
            }
        }
    }

    pub(super) fn scenery(&mut self, props: &[Prop]) {
        for prop in props {
            let x = f32::from(prop.at.x) * 0.1;
            let z = f32::from(prop.at.z) * 0.1;
            let s = f32::from(prop.scale) * 0.01;
            let (sin, cos) = f32::from(prop.yaw).to_radians().sin_cos();
            let at =
                |dx: f32, dz: f32| (x + s * (dx * cos + dz * sin), z + s * (dz * cos - dx * sin));
            match prop.model {
                Model::House | Model::Roof | Model::Stall => {
                    let stall = prop.model == Model::Stall;
                    let (width, depth) = match prop.model {
                        Model::Stall => (1.9, 0.9),
                        Model::Roof => (1.7, 1.7),
                        _ => (2.9, 2.35),
                    };
                    for row in -10..=10_i16 {
                        let color = match (stall, row) {
                            (true, _) if row % 3 == 0 => LIGHT,
                            (true, _) => JADE,
                            (_, 0) => BRASS,
                            (_, _) => 0x9b_5b_3d,
                        };
                        for col in -14..=14_i16 {
                            let (px, pz) =
                                at(width * f32::from(col) / 14., depth * f32::from(row) / 10.);
                            let tone = if row < 0 { 1.21 } else { 0.95 };
                            let paint = tint(color, tone + self.jitter(0.13));
                            self.pool(px, pz, 0.18 * s, INK);
                            self.pool(px, pz, 0.13 * s, paint);
                        }
                    }
                }
                Model::Tree => self.crown(x, z, s * 1.72),
                Model::Pine => {
                    for (dy, r, color) in [
                        (0.23, 1.12, INK),
                        (0., 1., 0x21_46_44),
                        (-0.2, 0.68, 0x39_66_51),
                        (-0.4, 0.34, 0x6a_88_59),
                    ] {
                        self.pool(x, z + dy * s, r * s * 1.6, color);
                    }
                }
                Model::Pillar => self.column(x, z, s * 0.52),
                Model::Brazier => self.brazier(x, z, s),
                Model::Boulder => {
                    for (dx, dz, r, color) in [
                        (0.2, 0.25, 1., INK),
                        (0., 0., 0.9, 0x5c_68_68),
                        (-0.26, -0.3, 0.44, 0x98_a1_9a),
                    ] {
                        self.pool(x + dx * s, z + dz * s, r * s, color);
                    }
                }
                Model::Crate => {
                    self.block(x, z, s, s, INK);
                    self.block(x, z, 0.86 * s, 0.86 * s, 0x86_5d_39);
                    self.block(x, z, 0.12 * s, 0.86 * s, BRASS);
                }
                Model::Arch | Model::Door | Model::Wall | Model::Fence => {
                    let (span, radius, paint) = match prop.model {
                        Model::Door => (0.79, 0.24, BRASS),
                        Model::Arch => (1.42, 0.27, LIGHT),
                        Model::Fence => (1.5, 0.08, 0x9f_73_47),
                        _ => (1.5, 0.21, 0x73_80_90),
                    };
                    for (r, color) in [(radius + 0.09, INK), (radius, paint)] {
                        for i in -18..=18_i16 {
                            let (px, pz) = at(f32::from(i) * span / 18., 0.);
                            self.pool(px, pz, r * s, color);
                        }
                    }
                    for end in [-span, span] {
                        let (px, pz) = at(end, 0.);
                        self.pool(px, pz, 0.36 * s, INK);
                        self.pool(px, pz, 0.23 * s, BRASS);
                    }
                }
            }
        }
    }
}
