//! The developer editor and player agree on ground-level anchors in metres.
//! Placed pieces have no hidden collision or scripts.
use super::{
    BRONZE, GOLD, INK, Landmark, Painter, Patch, Scatter, dungeon, fire, garden, market, wood,
};
use baylee_world_protocol::{Model, Prop};
use bevy::prelude::*;

pub(super) fn paint(draw: &mut Painter, props: &[Prop]) {
    for &p in props {
        let at = crate::ground(p.at);
        let turn = Quat::from_rotation_y(f32::from(p.yaw).to_radians());
        let scale = f32::from(p.scale) * 0.01;
        let [x_low, x_high] = p.at.x.to_le_bytes();
        let [z_low, z_high] = p.at.z.to_le_bytes();
        let mut rng = Scatter(u32::from_le_bytes([x_low, x_high, z_low, z_high]));
        let mut art = Patch::default();
        let (r, h) = match p.model {
            Model::Brazier => {
                fire::prop(draw, at, scale);
                continue;
            }
            Model::Tree | Model::Pine => {
                let mut leaves = garden::Planting::default();
                rng.0 = rng.0.wrapping_add(u32::from(p.yaw));
                let height = if p.model == Model::Pine {
                    garden::pine(&mut leaves, Vec3::ZERO, scale, &mut rng);
                    6.2
                } else {
                    garden::tree(
                        &mut leaves,
                        Vec3::ZERO,
                        scale,
                        [0x19_32_2c, 0x38_62_47, 0x98_a7_55],
                        &mut rng,
                    );
                    4.3
                };
                garden::canopy(draw, leaves, at, 1.86 * scale, height * scale);
                continue;
            }
            Model::House => {
                draw.scaled_house(at, turn, scale);
                continue;
            }
            Model::Wall => {
                art = dungeon::wall(3., 0.44, &mut rng);
                (1.6, 2.)
            }
            Model::Pillar => {
                art = dungeon::column(0.52);
                (0.55, 3.8)
            }
            Model::Stall => {
                art = market::booth(&mut rng);
                (2.15, 3.5)
            }
            Model::Arch | Model::Door => {
                gateway(&mut art, p.model == Model::Door);
                (1.65, 3.)
            }
            Model::Boulder => {
                wood::slate(&mut art, Vec3::ZERO, Vec3::new(1.36, 1.3, 1.14), &mut rng);
                (1.4, 1.45)
            }
            Model::Crate => {
                crate_box(&mut art);
                (0.72, 1.)
            }
            Model::Fence => {
                fence(&mut art);
                (1.6, 1.16)
            }
            Model::Roof => {
                gable(&mut art, &mut rng);
                (2.5, 3.55)
            }
        };
        let mesh = draw.meshes.add(art.mesh());
        let pose = Transform::from_translation(at)
            .with_rotation(turn)
            .with_scale(Vec3::splat(scale));
        draw.building(mesh, pose, r * scale, h * scale);
    }
}

impl Painter<'_, '_, '_> {
    fn scaled_house(&mut self, at: Vec3, turn: Quat, scale: f32) {
        let index = Landmark::House as usize;
        if self.models[index].is_none() {
            let Some(patch) = Patch::from_blender(super::MODELS[index]) else {
                return;
            };
            self.models[index] = Some(self.meshes.add(patch.mesh()));
        }
        let Some(mesh) = self.models[index].clone() else {
            return;
        };
        let pose = Transform::from_translation(at)
            .with_rotation(turn)
            .with_scale(Vec3::splat(scale));
        self.building(mesh, pose, 3.8 * scale, 6.25 * scale);
    }
}

fn fence(a: &mut Patch) {
    for x in [-1.4, 0., 1.4] {
        let at = Vec3::X * x;
        a.block(at + Vec3::Y * 0.52, Vec3::new(0.16, 1.04, 0.16), BRONZE);
        a.column(at + Vec3::Y, 0.08, 0.15, 8, INK);
        a.bud(at + Vec3::Y * 1.09, Vec3::splat(0.09), GOLD);
    }
    for y in [0.29, 0.78] {
        a.block(Vec3::Y * y, Vec3::new(2.86, 0.14, 0.095), 0x92_54_31);
    }
}

fn crate_box(a: &mut Patch) {
    for i in -2..=2 {
        a.block(
            Vec3::new(i as f32 * 0.182, 0.44, 0.),
            Vec3::new(0.176, 0.84, 0.89),
            if i % 2 == 0 { 0x9d_60_34 } else { 0x7d_4d_30 },
        );
    }
    for x in [-0.38, 0.38] {
        a.block(Vec3::new(x, 0.45, 0.), Vec3::new(0.082, 0.89, 0.96), INK);
        for z in [-0.49, 0.49] {
            for y in [0.11, 0.78] {
                a.bud(Vec3::new(x, y, z), Vec3::splat(0.028), GOLD);
            }
        }
    }
}

fn gateway(a: &mut Patch, door: bool) {
    if door {
        for i in -4..=4 {
            let x = i as f32 * 0.218;
            let h = 1.65 + (1.02 - x * x).sqrt();
            a.block(Vec3::new(x, h * 0.5, 0.), Vec3::new(0.211, h, 0.14), BRONZE);
        }
        for y in [0.42, 1.64] {
            a.block(Vec3::Y * y, Vec3::new(2., 0.08, 0.18), INK);
        }
        a.bud(Vec3::new(0.73, 1.09, 0.14), Vec3::splat(0.106), GOLD);
    }
    for sign in [-1., 1.] {
        let p = Vec3::X * 1.22 * sign;
        a.block(p + Vec3::Y * 0.84, Vec3::new(0.44, 1.68, 0.52), 0x67_66_60);
        for y in [0.14, 1.60] {
            a.block(p + Vec3::Y * y, Vec3::new(0.53, 0.17, 0.65), INK);
        }
    }
    let point = |i: f32, r: f32| {
        let (s, c) = (std::f32::consts::PI * i / 13.).sin_cos();
        Vec3::new(c * r, 1.68 + s * r, 0.)
    };
    for i in 0..13 {
        let p = point(i as f32, 1.22);
        let q = point(i as f32 + 0.98, 1.22);
        a.stem(
            p,
            q,
            0.285,
            0.285,
            8,
            if i == 6 { GOLD } else { 0x99_91_80 },
        );
    }
}

/// A three-metre shingled gable. Its origin stays at ground level so four
/// wall pieces at matching scale can frame it without hidden Y offsets.
fn gable(a: &mut Patch, rng: &mut Scatter) {
    for s in [-1., 1.] {
        for row in 0..8 {
            let step = Vec3::new(0., -0.18, s * 0.225);
            for tile in 0..10 {
                let p = Vec3::new(tile as f32 * 0.352 - 1.76, 3.4, 0.) + step * row as f32;
                let x = Vec3::X * 0.351;
                let tip = step * 1.09;
                a.quad(
                    p,
                    p + x,
                    p + x + tip,
                    p + tip,
                    rng.pick(&[0x38_52_69, 0x4b_5d_71, 0x44_46_68, 0x30_39_52]),
                );
                a.stem(p + tip, p + tip + x, 0.018, 0.018, 4, INK);
            }
        }
    }
    a.stem(
        Vec3::new(-1.88, 3.41, 0.),
        Vec3::new(1.88, 3.41, 0.),
        0.110,
        0.11,
        8,
        GOLD,
    );
}
