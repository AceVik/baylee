//! Rigid joint animation in the actor's local space. The root alone follows
//! network movement. A gait sample repositions every mesh absolutely, so
//! stopping, changing a coat or entering the editor cannot accumulate drift.

use std::f32::consts::{PI, TAU};

use bevy::prelude::*;

use super::SIDES;
use crate::ActorMotion;

#[derive(Clone, Copy)]
pub(super) enum Joint {
    Body,
    Hem,
    Head,
    Eyes,
    Mantle,
    Tail,
    Sleeve(usize),
    Wrist(usize),
    Thigh(usize),
    Shin(usize),
    Shoe(usize),
}

struct Limbs {
    sleeve: Transform,
    wrist: Transform,
    thigh: Transform,
    shin: Transform,
    shoe: Transform,
}

pub(super) struct Pose {
    body: Transform,
    hem: Transform,
    head: Transform,
    eyes: Transform,
    mantle: Transform,
    tail: Transform,
    limbs: [Limbs; 2],
}

impl Pose {
    pub fn sample(motion: &ActorMotion, seconds: f32, reduced: bool) -> Self {
        let t = if reduced { 0. } else { seconds };
        let stride = if reduced {
            0.
        } else {
            (motion.speed / 2.45).clamp(0., 1.)
        };
        let phase = motion.phase;
        let gait = (phase - PI / 3.).sin() * stride;
        let breath = (2.1 * t).sin() * (1. - stride);
        let pelvis = vec3(
            (phase - PI / 3.).cos() * stride * 0.024,
            0.816 - 0.076 * gait.abs() + 0.003 * breath,
            0.,
        );
        let body = Transform::from_translation(pelvis).with_rotation(
            Quat::from_rotation_y(-0.15 * gait + 0.025 * (t * 1.6).sin())
                * Quat::from_rotation_x(0.103 * stride - 0.025 * breath)
                * Quat::from_rotation_z(-0.035 * gait),
        );
        let head = Transform::from_translation(body.transform_point(vec3(0., 0.722, 0.024)))
            .with_rotation(
                Quat::from_rotation_y(0.11 * (t * 1.32).sin() - 0.07 * gait)
                    * Quat::from_rotation_x(-0.066 + 0.03 * (t * 2.1).sin())
                    * Quat::from_rotation_z(0.03 * (t * 0.81).sin()),
            );
        let mut eyes = head;
        eyes.scale.y = ((t.rem_euclid(4.72) - 3.51).abs() * 10.1).clamp(0.086, 1.);
        let mantle = body.mul_transform(Transform::from_xyz(0., 0.46, -0.109).with_rotation(
            Quat::from_rotation_x(0.07 + 0.26 * stride + 0.045 * (t * 2.85).sin())
                * Quat::from_rotation_z(0.057 * (t * 1.4).sin()),
        ));
        let tail = Transform::from_translation(pelvis + vec3(0., 0.016, -0.109)).with_rotation(
            Quat::from_rotation_y((t * 1.54).sin() * 0.38 + gait * 0.28)
                * Quat::from_rotation_x((t * 1.89).sin() * 0.18 + 0.26 * stride),
        );
        let limbs = SIDES.map(|s| {
            let sleeve =
                body.mul_transform(Transform::from_xyz(0.243 * s, 0.412, 0.).with_rotation(
                    Quat::from_rotation_z(s * (0.19 + breath * 0.017))
                        * Quat::from_rotation_x(0.06 - s * gait * 0.64),
                ));
            let wrist = sleeve.mul_transform(
                Transform::from_xyz(0., -0.246, 0.)
                    .with_rotation(Quat::from_rotation_x(-0.36 - stride * 0.29)),
            );
            let hip = pelvis + vec3(0.096 * s, 0., 0.);
            let shoe = foot(s, phase, stride);
            let knee = knee(hip, shoe.translation);
            let thigh = segment(hip, knee);
            let shin = segment(knee, shoe.translation);
            Limbs {
                sleeve,
                wrist,
                thigh,
                shin,
                shoe,
            }
        });
        // The leading thigh lifts the hem about the waist. Fit the swing to
        // the actual knee position, including the player's transition to idle.
        let forward = limbs[0].shin.translation.z.max(limbs[1].shin.translation.z);
        let lift = ((forward - 0.125) * 4.9).clamp(0., 1.);
        let hem = Transform::from_translation(body.transform_point(vec3(0., 0.07, -0.022 * lift)))
            .with_rotation(Quat::from_rotation_x(-0.22 * lift))
            .with_scale(vec3(1., 1. - 0.44 * lift, 1.));
        Self {
            body,
            hem,
            head,
            eyes,
            mantle,
            tail,
            limbs,
        }
    }

    pub fn at(&self, joint: Joint) -> Transform {
        match joint {
            Joint::Body => self.body,
            Joint::Hem => self.hem,
            Joint::Head => self.head,
            Joint::Eyes => self.eyes,
            Joint::Mantle => self.mantle,
            Joint::Tail => self.tail,
            Joint::Sleeve(i) => self.limbs[i].sleeve,
            Joint::Wrist(i) => self.limbs[i].wrist,
            Joint::Thigh(i) => self.limbs[i].thigh,
            Joint::Shin(i) => self.limbs[i].shin,
            Joint::Shoe(i) => self.limbs[i].shoe,
        }
    }
}

/// One 1.8 metre cycle. The first third plants the sole in the world while
/// the actor travels 60 cm past it. During recovery the toe clears the ground.
fn foot(side: f32, phase: f32, stride: f32) -> Transform {
    let time = (phase / TAU + if side < 0. { 0.5 } else { 0. }).rem_euclid(1.);
    let (reach, lift, pitch) = if time <= 1. / 3. {
        (0.3 - 1.8 * time, 0., 0.)
    } else {
        let angle = (time * 1.5 - 0.5) * PI;
        (
            -0.3 * angle.cos(),
            0.186 * angle.sin(),
            0.26 * (2. * angle).sin(),
        )
    };
    Transform::from_xyz(
        side * (0.135 - 0.035 * stride),
        0.1 + stride * lift,
        (1. - stride) * 0.041 * side + stride * reach,
    )
    .with_rotation(
        Quat::from_rotation_y(side * (0.165 - 0.125 * stride))
            * Quat::from_rotation_x(pitch * stride),
    )
}

const BONE: f32 = 0.366;

/// The two equal-length leg bones form an isosceles triangle. The knee is on
/// the forward-facing side of its base, half way from the hip to the ankle.
fn knee(hip: Vec3, ankle: Vec3) -> Vec3 {
    let half = (ankle - hip) * 0.5;
    let rise = (BONE * BONE - half.length_squared()).max(0.).sqrt();
    let forward = Vec3::Z.reject_from(half).normalize_or_zero();
    hip + half + forward * rise
}

fn segment(from: Vec3, to: Vec3) -> Transform {
    Transform::from_translation(from).with_rotation(Quat::from_rotation_arc(
        Vec3::NEG_Y,
        (to - from).normalize(),
    ))
}
