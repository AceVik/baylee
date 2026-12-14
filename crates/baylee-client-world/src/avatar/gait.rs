//! Step timing is in cycles of distance travelled. Each leg has a fixed
//! reach. Solve the pelvis against both planted feet before bending the knees.

use std::f32::consts::{PI, TAU};

use bevy::prelude::*;

use super::motion::Build;
use super::{SIDES, cycle_metres};
use crate::ActorMotion;

/// Heel and toe offsets of the sole, after the shoe's local depth scale.
const HEEL: f32 = -0.10 * 0.91;
const TOE: f32 = 0.22 * 0.91;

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
    /// Fraction of a cycle from heel contact to toe lift. A shorter
    /// leg leaves the ground earlier at the same world-space speed.
    pub fn support_fraction(build: Build, speed: f32) -> f32 {
        (0.56 - 0.285 * run_weight(speed)) * (build.bone / 0.425).min(1.)
    }

    pub fn sample(build: Build, motion: &ActorMotion, reduced: bool, seconds: f32) -> Self {
        let speed = if reduced { 0. } else { motion.speed };
        let phase = if reduced { 0. } else { motion.phase };
        let stride = ease(speed / 0.92);
        let run = run_weight(speed);
        let stance = Self::support_fraction(build, speed);
        let arc = phase - PI * stance;
        let lead = -arc.sin() * stride;
        let sway = arc.cos() * stride;
        let rebound = (2. * arc).cos() * stride;
        // Settle onto one hip between steps. Move the hips before solving
        // knees, so that a shift of weight never drags a planted sole.
        let rest = (seconds * 0.87).sin() * (1. - stride);
        let mut pelvis = vec3(
            sway * (0.037 - 0.022 * run) + 0.023 * rest,
            0.1 + build.bone * 2. - 0.019 - stride * (0.041 + 0.039 * run)
                + rebound * (0.026 - 0.057 * run)
                - 0.004 * rest.powi(2),
            -0.02 - 0.018 * run + 0.005 * rest,
        );
        let hips = SIDES.map(|s| {
            vec3(
                0.096 * build.hips * s,
                (0.009 * sway + 0.004 * rest) * s,
                (0.013 + 0.012 * run) * lead * s,
            )
        });
        let shoes = SIDES.map(|s| {
            let time = (phase / TAU + if s < 0. { 0.5 } else { 0. }).rem_euclid(1.);
            let turn = Quat::from_rotation_y(s * (0.14 - 0.094 * stride));
            let path = foot_path(time, stance, cycle_metres(speed), run);
            let pitch = Quat::from_rotation_x(path.pitch * stride);
            // The heel receives the load, then the ball of the foot drives
            // off the ground. Rotate around the contact instead of the ankle.
            let pivot = vec3(0., -0.1, if path.pitch > 0. { TOE } else { HEEL });
            let ankle = vec3(
                s * build.hips * (0.124 - 0.058 * stride),
                0.1 + path.lift * stride,
                path.forward * ease(speed / 0.32) + 0.056 * s * (1. - stride),
            );
            Transform::from_translation(ankle + turn * (pivot - pitch * pivot))
                .with_rotation(turn * pitch)
                .with_scale(vec3(build.limb.x, 1., 0.91))
        });
        for (hip, shoe) in hips.into_iter().zip(shoes) {
            let reach = 2. * build.bone - 0.003;
            let horizontal = (pelvis + hip - shoe.translation).xz().length_squared();
            let limit = shoe.translation.y - hip.y + (reach * reach - horizontal).max(0.).sqrt();
            // Round the last two centimetres of extension to avoid an
            // abrupt change in vertical velocity when the planted leg locks.
            let blend = (0.02 - (pelvis.y - limit).abs()).max(0.);
            pelvis.y = pelvis.y.min(limit) - blend.powi(2) / 0.08;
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

fn run_weight(speed: f32) -> f32 {
    ease((speed - 1.55) / 3.45)
}

fn ease(t: f32) -> f32 {
    let progress = t.clamp(0., 1.);
    progress * progress * (3. - 2. * progress)
}

struct FootPath {
    forward: f32,
    lift: f32,
    pitch: f32,
}

/// During stance the contact moves backwards at the actor's speed. A cubic
/// return preserves velocity at both ends, with an earlier peak in lift
/// during the run to fold the shin under the thigh before reaching forward.
fn foot_path(t: f32, stance: f32, cycle: f32, run: f32) -> FootPath {
    let flight = ((t - stance) / (1. - stance)).max(0.);
    let forward = cycle * (0.5 * stance - t + ease(flight));
    let landing = 0.19 - 0.065 * run;
    let launch = 0.32 + 0.25 * run;
    let pitch = if t < stance {
        let support = t / stance;
        launch * ease((support - 0.64) / 0.36) - landing * ease(1. - support / 0.22)
    } else {
        let fold = ease(flight / 0.67);
        let flex = (0.15 + 0.42 * run) * (PI * fold).sin().powi(2);
        launch * (1. - fold) + flex - landing * ease((flight - 0.67) / 0.33)
    };
    let rise = (flight * PI).sin().powi(2);
    let lift = rise * (0.066 + 0.17 * run) * (1. + run * (0.34 - 0.68 * flight));
    FootPath {
        forward,
        lift,
        pitch,
    }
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
