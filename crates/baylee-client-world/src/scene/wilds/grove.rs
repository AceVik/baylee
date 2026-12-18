//! Apple trees and willows keep their different habits above a shared
//! fluted bole. Each crown springs from the end of an actual branch.
//! Fork weights favour one side and leave skylight between the arms.

use super::{Scatter, garden, radial, tint};
use bevy::prelude::*;
use garden::{Planting, Print};

#[derive(Clone, Copy)]
pub(super) enum Kind {
    Apple,
    Willow,
}

pub(super) struct Tree {
    pub(super) mesh: Planting,
    pub(super) height: f32,
    pub(super) radius: f32,
}

impl Kind {
    fn palette(self, rng: &mut Scatter) -> [Vec3; 3] {
        if matches!(self, Self::Willow) {
            rng.pick(&[
                [0x10_2c_2c, 0x3f_82_64u32, 0xb5_d9_73],
                [0x16_3d_39, 0x51_8d_69, 0xcd_dc_89],
                [0x10_26_35, 0x32_77_69, 0x9f_ce_96],
            ])
        } else {
            rng.pick(&[
                [0x2d_3a_1c, 0x7d_8d_1d, 0xe7_dd_68],
                [0x27_3e_21, 0x4c_80_2e, 0xce_d3_4d],
                [0x53_3d_1b, 0xb5_66_1c, 0xff_cc_55],
                [0x21_46_31, 0x5b_94_42, 0xce_df_5f],
            ])
        }
        .map(tint)
    }
}

impl Tree {
    pub(super) fn grow(kind: Kind, size: f32, rng: &mut Scatter) -> Self {
        let mut mesh = Planting::default();
        let willow = matches!(kind, Kind::Willow);
        let shade = kind.palette(rng);
        let phase = rng.0 % 89;
        let lean = radial(phase, 89);
        let lean_factor = rng.range(0.13, 0.42);
        let fork_height = if willow { 1.57 } else { 1.09 } * size;
        let fork = Vec3::Y * fork_height + lean * lean_factor * size;
        let offset = lean.cross(Vec3::Y) * size * 0.16;
        let width = size * (0.17 + lean_factor * 0.21);
        garden::limb::<12>(
            &mut mesh,
            &[
                (-Vec3::Y * 0.08, width * 1.72),
                (fork * 0.33 - offset * 0.42, width * 1.21),
                (fork * 0.76 + offset, width * 0.92),
                (fork, width),
                (fork + Vec3::Y * size * 0.39 - lean * 0.07, width * 0.42),
            ],
        );
        for i in 0..7 {
            let v = radial(phase + i * 13, 89);
            let d = v * size * rng.range(0.56, 1.08);
            garden::limb::<5>(
                &mut mesh,
                &[
                    (fork * 0.39, width * 0.69),
                    (d * 0.31 + Vec3::Y * size * 0.15, width * 0.54),
                    (d * 0.69 + offset * 0.51, width * 0.29),
                    (d - Vec3::Y * 0.09, 0.018),
                ],
            );
        }
        let mut height = 0_f32;
        let mut radius = 0_f32;
        let arms = rng.pick(&[5, 6, 7]);
        for i in 0..arms {
            let v = radial((phase + i * 34) % 89, 89);
            let side = v.cross(Vec3::Y) * rng.pick(&[-1., 1.]);
            let t = i as f32 / arms as f32;
            let reach = (1.51 - t * 0.85 + 0.39 * v.dot(lean)) * rng.range(0.86, 1.14);
            let rise = rng.range(0.78, 1.45) + t * 1.77;
            let tip = fork + size * (v * reach + Vec3::Y * rise);
            let elbow = fork.lerp(tip, 0.39) + size * (v * 0.32 - side * 0.12);
            let joint = elbow.lerp(tip, 0.52) + size * side * 0.15;
            let twig = joint + (side * 0.77 + v * 0.42 + Vec3::Y * rng.range(0.15, 0.69)) * size;
            garden::limb::<7>(
                &mut mesh,
                &[
                    (fork, width * 0.64),
                    (elbow, width * 0.46),
                    (joint, width * 0.31),
                    (tip, width * 0.1),
                ],
            );
            garden::limb::<5>(
                &mut mesh,
                &[
                    (joint, width * 0.32),
                    (joint.lerp(twig, 0.56) - Vec3::Y * size * 0.11, width * 0.19),
                    (twig, width * 0.07),
                ],
            );
            for (p, r) in [(tip, 0.91), (twig, 0.72)] {
                let spread = r * size * rng.range(0.81, 1.21);
                let mut colors = shade;
                colors[1] *= rng.range(0.79, 1.29);
                colors[2] *= 0.68 + 0.58 * t;
                crown(&mut mesh, p, spread, colors, rng);
                if willow {
                    streamers(&mut mesh, p, v, spread, colors, rng);
                } else {
                    mesh.nearby(|mesh| apples(mesh, p, spread, rng));
                }
                height = height.max(p.y + spread);
                radius = radius.max(p.xz().length() + spread * 1.16);
            }
        }
        Self {
            mesh,
            height,
            radius,
        }
    }
}

fn crown(mesh: &mut Planting, p: Vec3, scale: f32, colors: [Vec3; 3], rng: &mut Scatter) {
    let [base, mid, tip] = colors;
    let phase = rng.0 % 47;
    for i in 0..16 {
        let dir = radial((phase + i * 18) % 47, 47);
        let y = rng.range(-0.49, 0.82);
        let span = (dir * (1. - 0.51 * y * y) + Vec3::Y * y) * rng.range(0.64, 1.09) * scale;
        let rim = mid.lerp(tip, (0.39 + y * 0.73 - dir.x * 0.23).clamp(0., 1.));
        let print = if i % 4 == 0 {
            Print::Birch
        } else if mid.x > mid.y {
            Print::Copper
        } else {
            Print::Oak
        };
        garden::spray(
            mesh,
            print,
            p,
            span,
            scale * rng.range(0.17, 0.32),
            [base, base.lerp(mid, 0.66 + y * 0.37), rim],
            rng,
        );
        // A shorter, lighter side shoot interrupts the radial silhouette.
        // It is close-view detail. The longer parent stays in the proxy.
        mesh.nearby(|tree| {
            let side = Vec3::Y.cross(dir) * rng.range(-0.49, 0.49);
            let reach = span * 0.42 + (side + Vec3::Y * rng.range(-0.14, 0.32)) * scale;
            let bend = (p.y * 0.014 + 0.052).min(0.15);
            tree.leaf(
                Print::Birch,
                p + span * 0.59,
                reach,
                scale * rng.range(0.09, 0.19),
                [base.lerp(mid, 0.46), rim, rim * 1.25],
                [bend, bend + 0.037],
            );
        });
    }
}

fn apples(mesh: &mut Planting, p: Vec3, spread: f32, rng: &mut Scatter) {
    for i in 0..4 {
        let v = radial(i, 4);
        let fruit = p + (v * rng.range(0.42, 0.68) - Vec3::Y * rng.range(0.24, 0.48)) * spread;
        let ripeness = tint(rng.pick(&[0xbf_2d_16u32, 0xfc_5f_21, 0xe9_2c_0c]));
        let d = rng.range(0.13, 0.21) * spread;
        let bend = (p.y * 0.014).min(0.082);
        mesh.stem(p, fruit, 0.012, tint(0x5e_42_21), [bend, bend + 0.03]);
        for axis in [Vec3::X, Vec3::Z] {
            mesh.leaf(
                Print::Petal,
                fruit,
                (-Vec3::Y + axis * 0.19) * d,
                0.56 * d,
                [ripeness * 1.25, ripeness, ripeness * 0.41],
                [bend + 0.03, bend + 0.034],
            );
        }
    }
}

fn streamers(
    mesh: &mut Planting,
    origin: Vec3,
    direction: Vec3,
    spread: f32,
    colors: [Vec3; 3],
    rng: &mut Scatter,
) {
    let [base, mid, light] = colors;
    let side = direction.cross(Vec3::Y);
    let sweep = direction * rng.range(0.48, 0.79) + Vec3::X * 0.17;
    let length = (origin.y * rng.range(0.57, 0.92)).min(3.21);
    for _ in 0..5 {
        let travel = (sweep + side * rng.range(-0.59, 0.59)) * spread;
        let drop = length * rng.range(0.55, 1.0);
        let path = |t: f32| origin + travel * (1. - (1. - t).powi(5)) - Vec3::Y * drop * t * t;
        let spring = |t: f32| (origin.y * 0.014).min(0.072) + 0.147 * t;
        let hue = mid.lerp(light, rng.range(0.12, 0.75));
        for j in 0..4 {
            let t = j as f32 * 0.25;
            let a = path(t);
            let b = path(t + 0.25);
            let bend = [spring(t), spring(t + 0.25)];
            mesh.nearby(|mesh| mesh.stem(a, b, 0.012, mid, bend));
            for sign in [-1., 1.] {
                let leaf = b - a + side * sign * spread * rng.range(0.07, 0.19);
                mesh.leaf(
                    Print::Copper,
                    a,
                    leaf,
                    rng.range(0.052, 0.11) * spread,
                    [base, hue * 0.83, hue * 1.18],
                    bend,
                );
            }
        }
    }
}
