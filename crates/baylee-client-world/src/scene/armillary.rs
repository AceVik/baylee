//! Starhaven keeps time by a brass solar instrument. The plinth and the
//! two nested frames use one finish, so all three fade as one occluder.

use super::{BRONZE, Cover, Drift, GOLD, INK, IVORY, Painter, Patch, TEAL, matte, radial};
use bevy::prelude::*;

const HUB: Vec3 = Vec3::new(0., 2.71, 0.);
const GILT: u32 = 0xff_d8_76;
const PATINA: u32 = 0x28_76_76;
const STONE: u32 = 0xb9_93_68;

pub(super) fn paint(draw: &mut Painter) {
    let finish = draw.materials.add(StandardMaterial {
        metallic: 0.39,
        reflectance: 0.52,
        perceptual_roughness: 0.39,
        ..matte()
    });
    let base = draw.meshes.add(plinth().mesh());
    let support = draw.prop(base, finish.clone(), Transform::IDENTITY);
    draw.commands.entity(support).insert(Cover {
        radius: 1.68,
        height: 4.46,
        transparent: false,
    });
    for (wheel, spin) in [(ecliptic(), 0.105), (meridian(), -0.155)] {
        let mesh = draw.meshes.add(wheel.mesh());
        let id = draw.prop(mesh, finish.clone(), Transform::from_translation(HUB));
        draw.commands.entity(id).insert(Drift {
            origin: HUB,
            swing: Vec3::ZERO,
            speed: spin,
            spin: 1.,
        });
    }
    draw.commands.spawn((
        ChildOf(draw.parent),
        PointLight {
            color: Color::srgb(1., 0.76, 0.28),
            intensity: 1_680.,
            radius: 0.36,
            range: 4.8,
            ..default()
        },
        Transform::from_translation(HUB + Vec3::new(0.35, 0.44, 0.37)),
    ));
}

fn plinth() -> Patch {
    let mut art = Patch::default();
    for (at, height, radius, sides, paint) in [
        (-0.06, 0.22, 2.22, 48, STONE),
        (0.16, 0.12, 2.06, 48, IVORY),
        (0.28, 0.06, 1.96, 48, BRONZE),
        (0.34, 0.14, 1.89, 48, INK),
        (0.48, 0.04, 1.93, 48, GOLD),
        (0.52, 0.24, 1.68, 16, TEAL),
        (0.76, 0.08, 1.76, 48, BRONZE),
        (0.84, 0.04, 1.75, 48, GILT),
        (0.88, 0.05, 1.61, 48, INK),
        (0.93, 0.28, 0.54, 16, PATINA),
        (1.21, 0.11, 0.59, 32, GOLD),
    ] {
        art.column(Vec3::Y * at, height, radius, sides, paint);
    }
    art.band(Vec3::Y * 0.934, 1.18, 1.22, 64, GILT);
    for i in 0..32 {
        let dir = radial(i, 32);
        let at = dir * 1.41 + Vec3::Y * 0.936;
        art.band(at, 0., if i % 4 == 0 { 0.142 } else { 0.044 }, 4, GOLD);
        let nail = dir * 1.89 + Vec3::Y * 0.41;
        art.bud(nail, Vec3::splat(0.053), GILT);
    }
    for i in 0..4 {
        let dir = radial(i, 4);
        let foot = dir * 1.58 + Vec3::Y * 0.84;
        let knee = dir * 1.96 + Vec3::Y * 1.43;
        let hand = dir * 1.76 + Vec3::Y * 2.08;
        art.stem(foot, knee, 0.21, 0.115, 8, BRONZE);
        art.stem(knee, hand, 0.115, 0.064, 8, GOLD);
        art.bud(knee, Vec3::splat(0.17), PATINA);
        art.bud(hand, Vec3::splat(0.11), GILT);
    }
    hoop(&mut art, Vec3::Y * 2.08, Quat::IDENTITY, 1.75, 0.069, true);
    art.stem(Vec3::Y * 1.30, Vec3::Y * 4.44, 0.058, 0.023, 12, GOLD);
    art.bud(Vec3::Y * 4.4, Vec3::new(0.08, 0.16, 0.08), GILT);
    art
}

/// Rectangular cross sections give a continuous highlight along each edge.
/// The enamel face is split into twelve hours by chased brass marks.
fn hoop(art: &mut Patch, at: Vec3, tilt: Quat, radius: f32, gauge: f32, dial: bool) {
    let up = tilt * Vec3::Y;
    let section = |i| {
        let v = tilt * radial(i, 96);
        let centre = at + v * radius;
        let h = up * gauge;
        let w = v * (gauge * 0.55);
        [
            centre - h - w,
            centre - h + w,
            centre + h + w,
            centre + h - w,
        ]
    };
    for i in 0..96 {
        let start = section(i);
        let end = section(i + 1);
        for (face, paint) in [BRONZE, if dial { PATINA } else { GOLD }, GILT, BRONZE]
            .into_iter()
            .enumerate()
        {
            let next = (face + 1) % 4;
            art.quad(start[face], end[face], end[next], start[next], paint);
        }
        if dial {
            let v = tilt * radial(i, 96);
            let across = up.cross(v);
            let tip = at + v * (radius + gauge * 0.56);
            let h = if i % 8 == 0 {
                gauge * 1.57
            } else {
                gauge * 0.71
            };
            let w = if i % 8 == 0 { 0.068 } else { 0.016 };
            art.quad(
                tip + up * h,
                tip - across * w,
                tip - up * h,
                tip + across * w,
                GILT,
            );
        }
    }
}

fn ecliptic() -> Patch {
    let mut art = Patch::default();
    let tilt = Quat::from_rotation_z(0.39) * Quat::from_rotation_x(0.31);
    hoop(&mut art, Vec3::ZERO, tilt, 1.46, 0.094, true);
    hoop(
        &mut art,
        Vec3::ZERO,
        Quat::from_rotation_x(1.57),
        1.52,
        0.047,
        false,
    );
    for i in 0..12 {
        let dir = tilt * radial(i, 12);
        let sphere = dir * 1.56;
        art.bud(
            sphere,
            Vec3::splat(if i % 3 == 0 { 0.111 } else { 0.058 }),
            if i % 3 == 0 { IVORY } else { GOLD },
        );
    }
    art
}

fn meridian() -> Patch {
    let mut art = Patch::default();
    for (radius, pitch) in [(1.18, -0.73), (0.96, 1.28), (0.69, 0.44)] {
        let tilt = Quat::from_rotation_x(pitch);
        hoop(&mut art, Vec3::ZERO, tilt, radius, 0.037, false);
        for sign in [-1., 1.] {
            art.bud(tilt * Vec3::Z * radius * sign, Vec3::splat(0.092), IVORY);
        }
    }
    art.bud(Vec3::ZERO, Vec3::splat(0.43), GILT);
    for i in 0..12 {
        let dir = radial(i, 12);
        art.stem(dir * 0.32, dir * 0.61, 0.082, 0.006, 5, GOLD);
    }
    art
}

#[cfg(test)]
mod tests {
    use super::*;
    use bevy::mesh::VertexAttributeValues;
    #[test]
    fn instrument_keeps_clear_of_the_pedestrian_ring_during_rotation() {
        for (part, offset) in [(plinth(), Vec3::ZERO), (ecliptic(), HUB), (meridian(), HUB)] {
            let mesh = part.mesh();
            let Some(VertexAttributeValues::Float32x3(vertices)) =
                mesh.attribute(Mesh::ATTRIBUTE_POSITION)
            else {
                panic!("missing positions")
            };
            assert!((1200..30000).contains(&vertices.len()));
            for &v in vertices {
                let p = Vec3::from(v) + offset;
                assert!(p.xz().length() < 2.3 && (-0.07..4.6).contains(&p.y));
            }
        }
    }
}
