//! A few tapered ribbons on each opaque lock. These share the lock's draw
//! call, cast shadows and have no alpha sorting or per-frame mesh uploads.

use super::super::gait::Gait;
use super::{Avatar, Fit, Palette, SIDES, Sculpt, fit, lengths};
use bevy::prelude::*;
use std::f32::consts::{PI, TAU};

/// Trace a glint along the direction of growth. Keep both ends narrow but
/// nonzero so even a short strand has a normal at the tip.
fn strand(m: &mut Sculpt, p: &Palette, width: f32, sample: impl Fn(f32) -> (Vec3, Vec3)) {
    m.painted_panel(7, |t| {
        let (point, across) = sample(t);
        let arc = (PI * t).sin();
        let half = across * width * (0.09 + 0.91 * arc);
        let pigment = p.hair.mix(p.ivory, 0.049 * arc * arc);
        [
            (point - half, p.hair.tone(0.52 + 0.22 * arc)),
            (point + half, pigment.tone(0.78 + 0.68 * arc)),
        ]
    });
}

pub(super) fn crown(m: &mut Sculpt, p: &Palette, style: u8) {
    // Interleaved pairs follow a common parting but split just over the ear.
    for i in 0..16_u8 {
        let a = TAU * f32::from(i) / 16.;
        let twist = match style {
            1 | 8 => 0.24 * a.sin(),
            2 | 7 => -0.66 * a.sin(),
            3 | 9 => 0.48 * (a * 2.).sin(),
            _ => 0.61,
        };
        for dir in SIDES {
            strand(m, p, 0.57 + 0.18 * dir, |t| {
                let angle = a + twist * (1. - t) + dir * (0.024 + 0.083 * t);
                let (s, c) = angle.sin_cos();
                let front = c.max(0.);
                let descent = 1.65 - front * 0.59 + 0.26 * (-c).max(0.);
                let (r, h) = (0.13 + t * descent).sin_cos();
                let bulge = (PI * t).sin();
                let radius = r * (24. + 2.4 * bulge + dir * 0.4);
                let point = vec3(s * radius, h * (26. + 2.8 * bulge), c * radius - 2.);
                (point, vec3(c, 0., -s))
            });
        }
    }
}

pub(super) fn temple(m: &mut Sculpt, p: &Palette, side: f32, end: f32) {
    for i in -2_i8..=2 {
        let f = f32::from(i);
        strand(m, p, 0.68, |t| {
            let arch = (PI * t).sin();
            let point = vec3(
                side * (19. + 5.7 * arch + 2. * t + f * 1.1),
                14. + (end - 15. + f * 1.25) * t,
                6. + 5.8 * arch + t * (4. - f),
            );
            (point, vec3(0.72, 0., -0.69 * side))
        });
    }
}

pub(super) fn curl(m: &mut Sculpt, p: &Palette, angle: f32, end: f32) {
    for dir in SIDES {
        strand(m, p, 0.87, |t| {
            let (s, c) = (angle + dir * (0.042 + t * 0.096)).sin_cos();
            let r = 20. + 5.8 * t + 4.1 * (PI * t).sin();
            let point = vec3(r * s, 12. + (end - 12. + dir * 2.) * t, -r * c);
            (point, vec3(-c, 0., -s))
        });
    }
}

/// The roots live inside the scalp. Rotate around each root in head space
/// after scaling, so a broad face moves neither pivot. Gait quadrature gives
/// the tips a delayed swing without keeping history on a shared costume.
pub(in crate::avatar) fn pose(
    avatar: Avatar,
    head: Transform,
    gait: &Gait,
    t: f32,
) -> [Transform; 2] {
    let Some(cut) = fit(avatar) else {
        return [head; 2];
    };
    let (root, flex) = match avatar.appearance.style {
        1 => (vec3(0.12, 0.12, -0.12), 0.52),
        3 => (vec3(0.215, 0.05, -0.13), 1.),
        4 | 5 => (vec3(0.2, 0.12, 0.1), 0.22),
        7 if matches!(cut, Fit::Open) => (lengths::anchor(avatar.appearance.gender) * 0.01, 0.93),
        8 => (vec3(0.14, 0.13, -0.09), 0.61),
        _ => (vec3(0.2, 0.12, 0.06), 0.43),
    };
    let lag = 0.084 * gait.lead - 0.048 * gait.sway;
    let trail = 0.082 * gait.stride + 0.19 * gait.run - 0.051 * gait.rebound;
    let breeze = 0.042 * (1.74 * t).sin() + 0.017 * (3.31 * t).sin();
    SIDES.map(|s| {
        let anchor = root * vec3(s, 1., 1.);
        let flutter = 0.017 * (t * (2.24 + 0.23 * s)).sin();
        let pitch = flex * (trail + flutter + 0.34 * s * lag);
        let roll = flex * (lag + breeze + s * (0.052 * gait.run + flutter));
        let rotation = head.rotation * Quat::from_rotation_z(roll) * Quat::from_rotation_x(pitch);
        Transform {
            translation: head.transform_point(anchor) - rotation * (head.scale * anchor),
            rotation,
            scale: head.scale,
        }
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::ActorMotion;
    use crate::avatar::{Joint, Pose};
    use baylee_world_protocol::{Appearance, Item};

    #[test]
    fn running_braids_trail_the_head_but_stay_attached_at_the_root() {
        let avatar = Avatar::player(Appearance {
            style: 3,
            ..default()
        });
        let motion = ActorMotion {
            speed: 5.,
            phase: 1.4,
        };
        let running = Pose::sample(avatar, &motion, 2., false);
        let reduced = Pose::sample(avatar, &motion, 2., true);
        let head = running.at(Joint::Head);
        for (i, s) in SIDES.into_iter().enumerate() {
            let lock = running.at(Joint::Locks(i));
            let root = vec3(s * 0.215, 0.05, -0.13);
            assert!(
                lock.transform_point(root)
                    .distance(head.transform_point(root))
                    < 1e-5
            );
            let tip = vec3(s * 0.28, -0.44, -0.18);
            assert!(lock.transform_point(tip).z < head.transform_point(tip).z - 0.025);
            let still = reduced.at(Joint::Locks(i));
            assert!(
                still
                    .transform_point(tip)
                    .distance(reduced.at(Joint::Head).transform_point(tip))
                    < 1e-5
            );
        }
    }

    #[test]
    fn a_hood_covers_both_moving_sections_of_every_cut() {
        for style in 0..Appearance::STYLES {
            let avatar = Avatar::player(Appearance { style, ..default() });
            let p = Palette::new(avatar.appearance);
            let mut parts = Vec::new();
            super::super::append(&mut parts, &p, avatar.equipped(&[Item::Hood]));
            assert!(parts.is_empty());
            super::super::append(&mut parts, &p, avatar);
            assert_eq!(parts.len(), 2);
        }
    }
}
