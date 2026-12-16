//! Two angular springs per actor. Meshes and materials remain shareable,
//! even when one twin comes to a stop and the other is still running.

use super::{Avatar, Fit, SIDES, fit, lengths};
use crate::avatar::gait::Gait;
use bevy::prelude::*;

/// Equilibrium angles for the current stride. The editor can bake these
/// directly. Live rigs first integrate their response to the moving target.
#[derive(Default)]
pub(in crate::avatar) struct Locks {
    root: Vec3,
    flex: f32,
    angles: [Vec2; 2],
}

impl Locks {
    pub(in crate::avatar) fn sample(avatar: Avatar, gait: &Gait, t: f32) -> Self {
        let Some(cut) = fit(avatar) else {
            return default();
        };
        let (root, flex) = match avatar.appearance.style {
            1 => (vec3(0.12, 0.12, -0.12), 0.52),
            3 => (vec3(0.215, 0.05, -0.13), 1.),
            4 | 5 => (vec3(0.2, 0.12, 0.1), 0.22),
            7 if matches!(cut, Fit::Open) => {
                (lengths::anchor(avatar.appearance.gender) * 0.01, 0.93)
            }
            8 => (vec3(0.14, 0.13, -0.09), 0.61),
            _ => (vec3(0.2, 0.12, 0.06), 0.43),
        };
        let lag = 0.084 * gait.lead - 0.048 * gait.sway;
        let trail = 0.082 * gait.stride + 0.19 * gait.run - 0.051 * gait.rebound;
        let angles = SIDES.map(|s| {
            let flutter = 0.014 * (t * (2.24 + 0.23 * s)).sin();
            vec2(
                trail + flutter + 0.34 * s * lag,
                lag + s * (0.052 * gait.run + flutter),
            ) * flex
        });
        Self { root, flex, angles }
    }

    fn anchor(&self, i: usize) -> Vec3 {
        self.root * vec3(SIDES[i], 1., 1.)
    }

    pub(in crate::avatar) fn at(&self, head: Transform, i: usize) -> Transform {
        let angle = self.angles[i];
        let anchor = self.anchor(i);
        let rotation =
            head.rotation * Quat::from_rotation_z(angle.y) * Quat::from_rotation_x(angle.x);
        Transform {
            translation: head.transform_point(anchor) - rotation * (head.scale * anchor),
            rotation,
            scale: head.scale,
        }
    }
}

#[derive(Default)]
struct Spring {
    angle: Vec2,
    rate: Vec2,
    velocity: Vec3,
}

impl Spring {
    /// Exact underdamped oscillator for a fixed target during this frame.
    /// Decay and frequency are in inverse seconds, independent of frame rate.
    fn integrate(&mut self, target: Vec2, frequency: f32, dt: f32) {
        let decay = 0.6 * frequency;
        let oscillation = 0.8 * frequency;
        let (sin, cos) = (oscillation * dt).sin_cos();
        let envelope = (-decay * dt).exp();
        let offset = self.angle - target;
        let auxiliary = (self.rate + offset * decay) / oscillation;
        let next = (offset * cos + auxiliary * sin) * envelope;
        self.angle = target + next;
        self.rate = (auxiliary * cos - offset * sin) * (oscillation * envelope) - next * decay;
    }
}

#[derive(Default)]
pub(in crate::avatar) struct Dynamics {
    previous: Option<Transform>,
    locks: [Spring; 2],
}

impl Dynamics {
    pub(in crate::avatar) fn advance(
        &mut self,
        hair: &mut Locks,
        head: Transform,
        time: &Time,
        outdoors: bool,
        reduced: bool,
    ) {
        if reduced || hair.flex == 0. {
            self.previous = None;
            return;
        }
        let dt = time.delta_secs();
        let previous = self.previous.replace(head);
        // A zone correction, suspension or freshly equipped look starts a
        // new trajectory. Do not interpret that jump as a physical impulse.
        let Some(previous) = previous
            .filter(|old| dt <= 0.2 && old.translation.distance_squared(head.translation) <= 1.)
        else {
            self.locks = hair.angles.map(|angle| Spring { angle, ..default() });
            return;
        };
        if dt < 1e-5 {
            hair.angles = self.locks.each_ref().map(|spring| spring.angle);
            return;
        }
        let local = head.rotation.inverse();
        let wind = if outdoors {
            local * gust(head.translation, time.elapsed_secs_wrapped())
        } else {
            Vec3::ZERO
        };
        for (i, spring) in self.locks.iter_mut().enumerate() {
            // Sample a point down each resting lock. The offset captures a
            // turn or nod even if the actor's feet stay in the same place.
            let probe = hair.anchor(i) - Vec3::Y * (0.26 * hair.flex);
            let velocity = ((head.transform_point(probe) - previous.transform_point(probe)) / dt)
                .clamp_length_max(8.);
            let impulse = local * (velocity - spring.velocity);
            spring.velocity = velocity;
            // Positive pitch pulls a hanging tip backwards, positive roll
            // moves it to the right. Acceleration opposes the motion of air.
            spring.rate += vec2(impulse.z, -impulse.x) * (1.14 * hair.flex);
            let target = hair.angles[i] + vec2(-wind.z, wind.x) * (0.15 * hair.flex);
            spring.integrate(target, 26. - 11. * hair.flex + SIDES[i] * 0.45, dt);
            // Limit the reaction to abrupt reversals before it can carry the
            // ends through the cheeks. Short cuts have less room to swing.
            spring.angle = spring
                .angle
                .clamp(vec2(-0.15, -0.23) * hair.flex, vec2(0.49, 0.23) * hair.flex);
            hair.angles[i] = spring.angle;
        }
    }
}

/// Horizontal displacement field from scene/garden/wind.wesl. Sample with
/// the shared scene clock, never the offset used for individual idle poses.
fn gust(p: Vec3, t: f32) -> Vec3 {
    let long = (1.1 * t + 0.27 * p.x + 0.18 * p.z).sin();
    let wave = (2.7 * t + 0.5 * p.z).sin();
    let rustle = (5.3 * t + 3.3 * p.x + 2.4 * p.y - p.z).sin();
    vec3(
        0.21 + 0.3 * long + 0.15 * wave,
        0.,
        0.23 * long + 0.1 * rustle,
    )
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::time::Duration;

    fn braid() -> Locks {
        Locks {
            root: vec3(0.215, 0.05, -0.13),
            flex: 1.,
            ..default()
        }
    }

    #[test]
    fn fixed_force_reaches_the_same_angle_at_different_frame_rates() {
        let run = |hz: u16| {
            let mut spring = Spring {
                rate: vec2(-0.74, 2.1),
                ..default()
            };
            for _ in 0..hz / 10 {
                spring.integrate(vec2(0.15, 0.23), 15., 1. / f32::from(hz));
            }
            spring
        };
        let slow = run(30);
        let fast = run(240);
        assert!(slow.angle.distance(fast.angle) < 1e-5);
        assert!(slow.rate.distance(fast.rate) < 1e-4);
    }

    #[test]
    fn motion_lags_a_start_and_settles_without_crossing_a_teleport() {
        let mut state = Dynamics::default();
        let mut time = Time::default();
        let mut frame = |z, reduced| {
            let mut hair = braid();
            time.advance_by(Duration::from_secs_f32(1. / 60.));
            state.advance(
                &mut hair,
                Transform::from_xyz(0., 0., z),
                &time,
                false,
                reduced,
            );
            hair.angles[0]
        };
        assert_eq!(frame(0., false), Vec2::ZERO);
        let start = frame(0.08, false);
        assert!(start.x > 0.01);
        assert!(frame(0.16, false).x > start.x);
        for _ in 0..90 {
            frame(0.16, false);
        }
        assert!(frame(0.16, false).length() < 1e-5);
        assert_eq!(frame(5., false), Vec2::ZERO);
        assert!(frame(5.08, false).x > 0.01);
        assert_eq!(frame(5.16, true), Vec2::ZERO);
        assert_eq!(frame(5.16, false), Vec2::ZERO);
    }

    #[test]
    fn each_anchor_feels_the_turn_and_only_exposed_hair_catches_the_wind() {
        let mut time = Time::default();
        time.advance_by(Duration::from_millis(16));
        let sample = |outdoors, yaw| {
            let mut hair = braid();
            let mut state = Dynamics::default();
            state.advance(&mut hair, Transform::IDENTITY, &time, outdoors, false);
            let head = Transform::from_rotation(Quat::from_rotation_y(yaw));
            state.advance(&mut hair, head, &time, outdoors, false);
            hair.angles
        };
        let [left, right] = sample(false, 0.08);
        assert!(left.x > 0. && right.x < 0.);
        assert_eq!(sample(false, 0.), [Vec2::ZERO; 2]);
        assert!(sample(true, 0.)[0].y > 0.);
    }
}
