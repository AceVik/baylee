//! Bellfounders' masonry. Reuse the floor's stone grain along each face,
//! including vertical surfaces, with teal enamel and bright bronze relief.
use bevy::mesh::VertexAttributeValues::Float32x3;
use bevy::prelude::*;

use super::{GILT, IRON, Painter, Patch, radial};
use crate::scene::{Cover, matte};

const RECESS: u32 = 0x15_20_2b;
const ENAMEL: u32 = 0x24_79_7a;
const VERDIGRIS: u32 = 0x66_a9_9e;
const BRONZE: u32 = 0x9a_61_35;
const GOLD: u32 = 0xff_cc_72;

fn dressed(art: Patch, pose: Transform) -> Mesh {
    let mesh = art.mesh();
    let (Some(Float32x3(points)), Some(Float32x3(normals))) = (
        mesh.attribute(Mesh::ATTRIBUTE_POSITION),
        mesh.attribute(Mesh::ATTRIBUTE_NORMAL),
    ) else {
        return mesh;
    };
    let uv: Vec<_> = points
        .iter()
        .zip(normals)
        .map(|(&point, &normal)| {
            let p = pose.transform_point(Vec3::from(point));
            let n = (pose.rotation * Vec3::from(normal)).abs();
            let face = if n.y > n.x.max(n.z) {
                p.xz()
            } else if n.x > n.z {
                p.zy()
            } else {
                p.xy()
            };
            (face * Vec2::new(0.237, 0.368)).to_array()
        })
        .collect();
    mesh.with_inserted_attribute(Mesh::ATTRIBUTE_UV_0, uv)
}

pub(super) fn mount(
    draw: &mut Painter,
    art: Patch,
    pose: Transform,
    radius: f32,
    height: f32,
) -> Entity {
    // Copies of the material fade independently. Only the image is shared.
    let mut surface = draw
        .inlay
        .as_ref()
        .and_then(|id| draw.materials.get(id))
        .cloned()
        .unwrap_or_else(matte);
    surface.perceptual_roughness = 0.74;
    surface.metallic = 0.07;
    let finish = draw.materials.add(surface);
    let mesh = draw.meshes.add(dressed(art, pose));
    let id = draw.prop(mesh, finish, pose);
    draw.commands.entity(id).insert(Cover {
        radius,
        height,
        transparent: false,
    });
    id
}

/// A brass spine with lozenge-shaped emerald inserts runs along the cap.
pub(super) fn frieze(art: &mut Patch, length: f32, depth: f32) {
    if length < 1.5 || depth < 0.45 {
        return;
    }
    let top = Vec3::Y * 1.928;
    let edge = f32::midpoint(depth, 0.21);
    for sign in [-1.0, 1.0] {
        for (inset, width, tint) in [(0.088, 0.095, IRON), (0.157, 0.019, GILT)] {
            let at = top + Vec3::Z * (sign * (edge - inset));
            art.block(at, Vec3::new(length, 0.021, width), tint);
        }
        niche(art, Vec3::Z * sign, depth * 0.5);
    }
    let centre = top + Vec3::Y * 0.013;
    let size = (depth * 0.32).min(0.385);
    for (level, width, shade) in [(0.0, 1.0, IRON), (0.005, 0.86, GILT), (0.009, 0.73, ENAMEL)] {
        let axis = Vec3::X * (size * width * 1.64);
        let cross = Vec3::Z * (size * width);
        let middle = centre + Vec3::Y * level;
        art.quad(
            middle - axis,
            middle + cross,
            middle + axis,
            middle - cross,
            shade,
        );
    }
    art.bud(
        centre + Vec3::Y * 0.014,
        Vec3::new(0.19, 0.044, 0.10),
        VERDIGRIS,
    );
}

fn niche(art: &mut Patch, normal: Vec3, face: f32) {
    let origin = normal * (face + 0.032) + Vec3::Y * 0.44;
    let lintel = origin + Vec3::Y * 0.62;
    art.block(
        origin + Vec3::Y * 0.31,
        Vec3::new(0.816, 0.62, 0.043),
        RECESS,
    );
    for side in [-1.0, 1.0] {
        let foot = origin + Vec3::X * side * 0.404;
        art.column(foot, 0.62, 0.054, 6, BRONZE);
        art.column(foot, 0.066, 0.075, 6, GILT);
    }
    let arch = |index: u32| {
        let (sin, cos) = (index as f32 * std::f32::consts::PI / 10.0).sin_cos();
        lintel + Vec3::new(cos * 0.404, sin * 0.393, 0.0)
    };
    for i in 0..10 {
        let a = arch(i);
        let b = arch(i + 1);
        art.tri(lintel, a, b, RECESS);
        art.stem(
            a,
            b,
            0.043,
            0.043,
            5,
            if i % 2 == 0 { GILT } else { BRONZE },
        );
    }
    let bell = origin + normal * 0.079 + Vec3::Y * 0.238;
    art.block(origin, Vec3::new(0.984, 0.064, 0.15), IRON);
    art.column(bell - Vec3::Y * 0.105, 0.79, 0.04, 6, BRONZE);
    art.bud(bell - Vec3::Y * 0.09, Vec3::splat(0.072), GOLD);
    art.column(bell, 0.052, 0.24, 10, GILT);
    art.stem(
        bell + Vec3::Y * 0.05,
        bell + Vec3::Y * 0.158,
        0.218,
        0.146,
        10,
        BRONZE,
    );
    art.stem(
        bell + Vec3::Y * 0.158,
        bell + Vec3::Y * 0.38,
        0.146,
        0.13,
        10,
        ENAMEL,
    );
    art.stem(
        bell + Vec3::Y * 0.38,
        bell + Vec3::Y * 0.451,
        0.132,
        0.062,
        10,
        GOLD,
    );
}

/// Fluted resonators and a star of brass petals around a cut-glass crown.
pub(super) fn crown(art: &mut Patch, radius: f32) {
    let summit = Vec3::Y * 3.59;
    art.band(summit, radius * 0.73, radius * 0.79, 32, GILT);
    for i in 0..12 {
        let arm = radial(i, 12) * radius;
        let edge = Vec3::Y.cross(arm) * 0.103;
        let root = summit + arm * 0.23;
        let tip = summit + arm * 0.7;
        let heart = summit + arm * 0.43 + Vec3::Y * 0.017;
        art.tri(root, heart - edge, tip, BRONZE);
        art.tri(root, tip, heart + edge, GOLD);
        let hanger = arm * 0.862;
        let at = hanger + Vec3::Y * (2.03 + (i % 3) as f32 * 0.17);
        let width = radius * 0.063;
        art.column(hanger + Vec3::Y * 2.8, 0.465, width * 0.4, 5, GILT);
        art.column(
            at,
            2.81 - at.y,
            width,
            6,
            if i % 2 == 0 { GILT } else { VERDIGRIS },
        );
        art.column(at, 0.052, width * 1.3, 6, BRONZE);
        art.bud(at - Vec3::Y * 0.058, Vec3::splat(width * 0.82), GOLD);
    }
    art.column(summit, 0.052, radius * 0.28, 12, BRONZE);
    art.bud(
        summit + Vec3::Y * 0.058,
        Vec3::new(0.24 * radius, 0.154, 0.24 * radius),
        0x5d_de_d1,
    );
}

#[cfg(test)]
mod tests {
    use super::*;
    use bevy::mesh::VertexAttributeValues::Float32x2;

    #[test]
    fn every_wall_face_and_recess_has_two_dimensional_stone_grain() {
        let mut section = super::super::wall(3.9, 1.2, &mut crate::scene::Scatter(161));
        frieze(&mut section, 3.9, 1.2);
        let pose = Transform::from_rotation(Quat::from_rotation_y(std::f32::consts::FRAC_PI_2));
        let mesh = dressed(section, pose);
        let Some(Float32x2(uv)) = mesh.attribute(Mesh::ATTRIBUTE_UV_0) else {
            panic!("missing grain coordinates");
        };
        assert_eq!(uv.len(), mesh.count_vertices());
        assert!(uv.len() < 7_000);
        for &face in uv.as_chunks::<3>().0 {
            let [a, b, c] = face.map(Vec2::from);
            assert!((b - a).perp_dot(c - a).abs() > 0.0);
        }
    }
}
