//! A wooden fingerpost marks each walkable crossing. The lane through
//! the arrival point stays clear, even when approaching from the far side.
use super::{BRONZE, GOLD, INK, IVORY, Painter, Patch, TEAL};
use baylee_world_protocol::{Exit, Point};
use bevy::prelude::*;

/// Keep hit testing and rendering aligned. Older realms give the trail
/// no separate boundary crossing, so point away from the map centre.
pub(crate) fn posts(gate: &Exit, waypoint: Point) -> impl Iterator<Item = Transform> {
    let at = crate::ground(gate.at);
    let forward = (crate::ground(gate.edge) - at)
        .try_normalize()
        .or_else(|| at.try_normalize())
        .unwrap_or(Vec3::NEG_Z);
    // At some entrances the portal stands on one shoulder of this road.
    // Reserve that side for the vortex and keep both click targets distinct.
    let side = Vec3::Y.cross(forward);
    let offset = if (crate::ground(waypoint) - at).dot(side) > 0. {
        -1.65
    } else {
        1.65
    };
    let post = Transform::from_translation(at + side * offset)
        .with_rotation(Quat::from_rotation_y((-forward.z).atan2(forward.x)));
    // On extended roads confirm the same direction just before the boundary.
    let end = gate.trail_end();
    std::iter::once(post).chain(
        (end != gate.at)
            .then(|| post.with_translation(crate::ground(end) - forward * 2. + side * offset)),
    )
}

pub(super) fn paint(draw: &mut Painter, exits: &[Exit], waypoint: Point) {
    let mut sign = Patch::default();
    sign.stem(Vec3::NEG_Y * 0.09, Vec3::Y * 1.68, 0.105, 0.072, 7, BRONZE);
    sign.column(Vec3::ZERO, 0.21, 0.16, 8, INK);
    for (y, radius) in [(0.19, 0.17), (1.05, 0.104), (1.62, 0.094)] {
        sign.column(Vec3::Y * y, 0.045, radius, 8, GOLD);
    }
    sign.stem(Vec3::Y * 1.67, Vec3::Y * 1.81, 0.108, 0., 8, TEAL);
    let board = Vec3::new(0.06, 1.36, 0.);
    sign.block(board, Vec3::new(1.02, 0.32, 0.20), 0x93_52_2b);
    for side in [-1., 1.] {
        let face = board + Vec3::Z * (side * 0.1);
        let end = face + Vec3::X * 0.51;
        let point = end + Vec3::X * 0.28;
        let rise = Vec3::Y * (side * 0.16);
        sign.tri(end - rise, point, end + rise, 0x93_52_2b);
        let back = Vec3::Z * (side * 0.20);
        sign.quad(end + rise, point, point - back, end + rise - back, BRONZE);
        sign.block(face, Vec3::new(0.94, 0.23, 0.016), TEAL);
        // Twin bone inlays remain legible on either face of the board.
        for x in [0.09, 0.29] {
            let tip = face + Vec3::new(x, 0., side * 0.012);
            for h in [-0.085, 0.085] {
                let tail = tip + Vec3::new(-0.115, h, 0.);
                sign.stem(tail, tip, 0.021, 0.027, 5, IVORY);
            }
        }
        sign.bud(face - Vec3::X * 0.32, Vec3::splat(0.055), GOLD);
    }
    let mesh = draw.meshes.add(sign.mesh());
    for pose in exits.iter().flat_map(|gate| posts(gate, waypoint)) {
        draw.building(mesh.clone(), pose, 0.45, 1.81);
    }
}
