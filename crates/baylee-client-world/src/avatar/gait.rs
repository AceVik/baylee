//! Step timing is in cycles of distance travelled. Each leg has a fixed
//! reach. Solve the pelvis against both planted feet before bending the knees.

use std::f32::consts::{PI, TAU};

use bevy::prelude::*;

use super::motion::Build;
use super::{SIDES, cycle_metres};
use crate::ActorMotion;

pub(super) struct Leg {
    pub thigh: Transform,
    pub shin: Transform,
    pub shoe: Transform,
}

pub(super) struct Gait {
    pub legs: [Leg; 2],
    pub pelvis: Vec3,
    pub stride: f32,
    pub run: f32,
    pub lead: f32,
    pub sway: f32,
    pub rebound: f32,
}

impl Gait {
    pub fn sample(build: Build, motion: &ActorMotion, reduced: bool) -> Self {
        let speed = if reduced { 0. } else { motion.speed };
        let phase = if reduced { 0. } else { motion.phase };
        let stride = (speed / 1.05).clamp(0., 1.);
        let run = ((speed - 1.6) / 3.4).clamp(0., 1.);
        // A shorter leg leaves the ground earlier, preserving both the
        // world-space speed of the planted shoe and a natural hip height.
        let stance = (0.51 - 0.21 * run) * (build.bone / 0.425).min(1.);
        let arc = phase - PI * stance;
        let lead = -arc.sin() * stride;
        let sway = arc.cos() * stride;
        let rebound = (2. * arc).cos() * stride;
        let mut pelvis = vec3(
            sway * (0.036 - 0.02 * run),
            0.1 + build.bone * 2. - 0.015 - stride * (0.044 + 0.036 * run)
                + rebound * (0.033 - 0.066 * run),
            -0.02 - 0.018 * run,
        );
        let hips = SIDES.map(|s| vec3(0.096 * build.torso.x * s, 0., 0.019 * lead * s));
        let shoes = SIDES.map(|s| {
            let time = (phase / TAU + if s < 0. { 0.5 } else { 0. }).rem_euclid(1.);
            let mut foot = foot_path(time, stance, cycle_metres(speed), run);
            foot.translation.x = s * build.torso.x * (0.127 - 0.063 * stride);
            foot.translation.z = foot.translation.z * stride + 0.062 * s * (1. - stride);
            foot.translation.y = 0.1 + foot.translation.y * stride;
            foot.rotation = Quat::from_rotation_y(s * (0.14 - 0.11 * stride))
                * Quat::IDENTITY.slerp(foot.rotation, stride);
            foot.scale = vec3(build.limb.x, 1., 0.91);
            foot
        });
        for (hip, shoe) in hips.into_iter().zip(shoes) {
            let reach = 2. * build.bone - 0.003;
            let horizontal = (pelvis + hip - shoe.translation).xz().length_squared();
            let limit = shoe.translation.y + (reach * reach - horizontal).max(0.).sqrt();
            pelvis.y = pelvis.y.min(limit);
        }
        let legs = std::array::from_fn(|i| {
            let hip = pelvis + hips[i];
            let shoe = shoes[i];
            let knee = knee(hip, shoe.translation, build.bone, SIDES[i]);
            Leg {
                thigh: segment(hip, knee, build),
                shin: segment(knee, shoe.translation, build),
                shoe,
            }
        });
        Self {
            legs,
            pelvis,
            stride,
            run,
            lead,
            sway,
            rebound,
        }
    }
}

/// During stance the sole moves backwards at exactly the actor's speed.
/// A cubic Hermite return matches both the position and the velocity at
/// toe-off and heel strike, including the brief backswing before recovery.
fn foot_path(t: f32, stance: f32, cycle: f32, run: f32) -> Transform {
    let flight = ((t - stance) / (1. - stance)).max(0.);
    let smooth = flight * flight * (3. - 2. * flight);
    let z = cycle * (0.5 * stance - t + smooth);
    let arc = flight * PI;
    let pitch = (2. * arc).sin() * (0.22 + 0.53 * run) * (1. - 0.56 * flight);
    let clear = (0.22 * pitch).max(-0.1 * pitch);
    let lift = clear + arc.sin().powi(2) * (0.092 + 0.16 * run);
    Transform::from_xyz(0., lift, z).with_rotation(Quat::from_rotation_x(pitch))
}

fn knee(hip: Vec3, ankle: Vec3, bone: f32, side: f32) -> Vec3 {
    let half = (ankle - hip) * 0.5;
    let rise = (bone * bone - half.length_squared()).max(0.).sqrt();
    let pole = vec3(0.09 * side, 0., 1.)
        .reject_from(half)
        .normalize_or_zero();
    hip + half + pole * rise
}

fn segment(from: Vec3, to: Vec3, build: Build) -> Transform {
    Transform::from_translation(from)
        .with_rotation(Quat::from_rotation_arc(
            Vec3::NEG_Y,
            (to - from).normalize(),
        ))
        .with_scale(vec3(build.limb.x, build.bone / 0.366, build.limb.z))
}
