//! Reconstruct continuous motion from the worker's ten positions per second.
//! The guide traces a segment between accepted positions. A short damping
//! pass removes the remaining quantisation without predicting through walls.

use std::f32::consts::TAU;

use bevy::prelude::*;

use crate::{ActorMotion, avatar::cycle_metres};

const TICK: f32 = 0.1;
const RESPONSE: f32 = 0.048;
const CORRECTION: f32 = 3.0;

#[derive(Component)]
pub(crate) struct Travel {
    guide: Vec3,
    target: Vec3,
    remaining: f32,
}

impl Travel {
    pub(super) fn new(at: Vec3) -> Self {
        Self {
            guide: at,
            target: at,
            remaining: 0.0,
        }
    }

    pub(super) fn is_pending(&self, target: Vec3) -> bool {
        self.target != target || self.remaining > 0.0
    }

    pub(super) fn walk(
        &mut self,
        pose: &mut Transform,
        gait: &mut ActorMotion,
        target: Vec3,
        dt: f32,
        stature: f32,
    ) {
        if self.target != target {
            let distance = self.guide.distance(target);
            if distance > CORRECTION {
                // A new checkpoint can be on the other side of a building.
                *self = Self::new(target);
                pose.translation = target;
                gait.speed = 0.0;
                return;
            }
            self.target = target;
            // Keep the unspent time on an early packet. Once under way,
            // one display frame of headroom absorbs ordinary 60 Hz jitter.
            // Cap the backlog so a burst still catches up promptly.
            let margin = if self.remaining > f32::EPSILON {
                self.remaining.min(0.06)
            } else if gait.speed > 0.18 {
                1.0 / 60.0
            } else {
                0.0
            };
            self.remaining = (distance / 6.5).clamp(TICK + margin, 3.0 * TICK);
        }

        // Bound phase integration error at low frame rates and split exactly
        // at the end of a segment. A stopped guide still eases the body home.
        let mut elapsed = dt.min(0.5);
        while elapsed > 0.0 {
            let step = elapsed.min(1.0 / 120.0);
            let step = if self.remaining > 0.0 {
                step.min(self.remaining)
            } else {
                step
            };
            self.integrate(pose, gait, step, stature);
            elapsed -= step;
        }
    }

    fn integrate(&mut self, pose: &mut Transform, gait: &mut ActorMotion, dt: f32, stature: f32) {
        let start = self.guide;
        if self.remaining > 0.0 {
            self.guide = if dt >= self.remaining {
                self.target
            } else {
                start.lerp(self.target, dt / self.remaining)
            };
            self.remaining -= dt;
        }
        let previous = pose.translation;
        // Exact solution of p' = (guide - p) / response for a linearly
        // moving guide. The body keeps a continuous velocity at packet edges.
        let delta = self.guide - start;
        let weight = -(-dt / RESPONSE).exp_m1();
        let displacement = (start - previous) * weight + delta * (1.0 - RESPONSE * weight / dt);
        pose.translation += displacement;
        let velocity = (self.guide - pose.translation) / RESPONSE;
        if self.remaining <= 0.0 && velocity.length_squared() < 0.0004 {
            pose.translation = self.target;
            gait.speed = 0.0;
            return;
        }
        gait.speed = velocity.length().min(6.5);
        // A taller actor travels further per stride. Only cadence changes,
        // never the position or the speed reported by the world.
        let cycle = cycle_metres(gait.speed) * stature;
        gait.phase = (gait.phase + displacement.length() * TAU / cycle) % TAU;
        if gait.speed > 0.18 {
            pose.rotation = facing(pose.rotation, velocity, dt);
        }
    }
}

pub(super) fn facing(previous: Quat, direction: Vec3, dt: f32) -> Quat {
    if direction.length_squared() < 0.0001 {
        return previous;
    }
    let yaw = Quat::from_rotation_y(direction.x.atan2(direction.z));
    if previous.dot(yaw).abs() > 0.999_999 {
        yaw
    } else {
        previous.slerp(yaw, 1.0 - (-16.0 * dt).exp())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn stature_changes_cadence_without_changing_travel() {
        let advance = |stature| {
            let mut travel = Travel::new(Vec3::ZERO);
            let mut pose = Transform::default();
            let mut gait = ActorMotion::default();
            travel.walk(&mut pose, &mut gait, Vec3::Z * 0.4, 0.1, stature);
            (pose, gait.speed, gait.phase * stature)
        };
        let (pose, speed, phase) = advance(1.);
        for scale in [0.75, 1.25] {
            let (at, velocity, cadence) = advance(scale);
            assert_eq!(pose, at);
            assert!((velocity - speed).abs() < 1e-5);
            assert!((cadence - phase).abs() < 1e-5);
        }
    }

    #[test]
    fn ten_hertz_samples_keep_a_constant_stride_between_packets() {
        let mut track = Travel::new(Vec3::ZERO);
        let mut pose = Transform::default();
        let mut gait = ActorMotion::default();
        for tick in 1..=15 {
            let target = Vec3::X * (tick as f32 * 0.5);
            for _ in 0..6 {
                let last = pose.translation.x;
                track.walk(&mut pose, &mut gait, target, 1.0 / 60.0, 1.);
                assert!(pose.translation.x >= last && pose.translation.x <= target.x);
                if tick >= 5 {
                    let speed = (pose.translation.x - last) * 60.0;
                    assert!((speed - 5.0).abs() < 0.03, "{speed}");
                    assert!((gait.speed - 5.0).abs() < 0.03);
                }
            }
        }
        let target = Vec3::X * 7.5;
        track.walk(&mut pose, &mut gait, target, 0.4, 1.);
        assert_eq!(pose.translation, target);
        assert!(gait.speed.abs() < f32::EPSILON);
        assert!((pose.rotation * Vec3::Z).dot(Vec3::X) > 0.999);
    }

    #[test]
    fn one_frame_of_packet_jitter_does_not_pump_running_speed() {
        let mut track = Travel::new(Vec3::ZERO);
        let mut pose = Transform::default();
        let mut gait = ActorMotion::default();
        for tick in 1..=16 {
            let target = Vec3::X * (tick as f32 * 0.5);
            for _ in 0..if tick % 2 == 0 { 5 } else { 7 } {
                track.walk(&mut pose, &mut gait, target, 1.0 / 60.0, 1.);
                if tick >= 6 {
                    assert!((gait.speed - 5.0).abs() < 0.1, "speed {}", gait.speed);
                }
            }
        }
    }

    #[test]
    fn jitter_never_extrapolates_and_fresh_checkpoints_reset_the_track() {
        let mut track = Travel::new(Vec3::ZERO);
        let mut pose = Transform::default();
        let mut gait = ActorMotion::default();
        for (x, gap) in [(0.5, 0.061), (1.0, 0.139), (1.5, 0.06), (2.5, 0.32)] {
            let last = pose.translation.x;
            track.walk(&mut pose, &mut gait, Vec3::X * x, gap, 1.);
            assert!((last..=x).contains(&pose.translation.x));
        }
        let checkpoint = Vec3::NEG_Z * 8.0;
        track.walk(&mut pose, &mut gait, checkpoint, 0.016, 1.);
        assert_eq!(pose.translation, checkpoint);
        assert!(gait.speed.abs() < f32::EPSILON);
    }
}
