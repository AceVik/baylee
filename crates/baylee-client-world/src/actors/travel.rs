//! Play confirmed segments at the simulation's cadence. Buffer only the next
//! corner and never extrapolate past an accepted position. The visible actor
//! follows the guide continuously, even as the guide changes direction.

use std::f32::consts::TAU;

use bevy::prelude::*;

use crate::{ActorMotion, avatar::cycle_metres};

const TICK: f32 = 0.1;
// Spend this once per start, in seconds rather than display frames. A
// packet can land one 30 Hz frame late without slowing the next stride.
const RESERVE: f32 = 0.035;
const RESPONSE: f32 = 0.048;
pub(crate) const CORRECTION: f32 = 3.0;

/// Exact first-order response to a target that moves from start to end
/// during this frame. Sampling just its endpoint makes both the actor and
/// its tracking camera pull ahead on a long frame.
pub(crate) fn follow_segment(
    position: Vec3,
    start: Vec3,
    end: Vec3,
    dt: f32,
    response: f32,
) -> Vec3 {
    if dt <= 0. {
        return position;
    }
    let time = dt / response;
    let weight = -(-time).exp_m1();
    position + (start - position) * weight + (end - start) * (1. - weight / time)
}

#[derive(Component)]
pub(crate) struct Travel {
    guide: Vec3,
    target: Vec3,
    next: Option<Vec3>,
    remaining: f32,
}

impl Travel {
    pub(super) fn new(at: Vec3) -> Self {
        Self {
            guide: at,
            target: at,
            next: None,
            remaining: 0.0,
        }
    }

    pub(super) fn is_pending(&self, target: Vec3) -> bool {
        self.destination() != target || self.remaining > 0.0
    }

    fn destination(&self) -> Vec3 {
        self.next.unwrap_or(self.target)
    }

    fn start(&mut self, to: Vec3, reserve: f32) {
        self.target = to;
        // A missed update can make a single segment longer. Bound catch-up
        // both in speed on an ordinary gap and in time on a large correction.
        self.remaining = (self.guide.distance(to) / 6.5).clamp(TICK + reserve, 3. * TICK);
    }

    pub(super) fn walk(
        &mut self,
        pose: &mut Transform,
        gait: &mut ActorMotion,
        target: Vec3,
        dt: f32,
        stature: f32,
    ) {
        if self.destination() != target {
            if self.guide.distance_squared(target) > CORRECTION * CORRECTION {
                // A new checkpoint can be on the other side of a building.
                *self = Self::new(target);
                pose.translation = target;
                gait.speed = 0.0;
                return;
            }
            if self.remaining > 0. {
                // Preserve the approved corner instead of aiming diagonally
                // across it. Coalesce bursts rather than accumulating lag.
                self.next = Some(target);
            } else {
                self.start(target, RESERVE);
            }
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
            if self.remaining <= f32::EPSILON {
                self.guide = self.target;
                self.remaining = 0.;
                if let Some(next) = self.next.take() {
                    self.start(next, 0.);
                }
            }
        }
        let previous = pose.translation;
        pose.translation = follow_segment(previous, start, self.guide, dt, RESPONSE);
        let velocity = (self.guide - pose.translation) / RESPONSE;
        if self.remaining <= 0.0 && velocity.length_squared() < 0.0004 {
            pose.translation = self.target;
            gait.speed = 0.0;
            return;
        }
        let speed = velocity.length().min(6.5);
        // Rounded diagonal steps vary slightly in length. Keep that 10 Hz
        // variation out of stride length and upper-body lean. Acceleration
        // from rest and braking still follow actual ground speed.
        gait.speed = if speed > 1.05 && gait.speed > 1.05 {
            gait.speed + (speed - gait.speed) * -(-dt / 0.035).exp_m1()
        } else {
            speed
        };
        // A taller actor travels further per stride. Only cadence changes,
        // never the position or the speed reported by the world.
        let cycle = cycle_metres(gait.speed) * stature;
        gait.phase = (gait.phase + previous.distance(pose.translation) * TAU / cycle) % TAU;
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
    fn an_early_packet_does_not_cut_the_confirmed_corner() {
        let mut track = Travel::new(Vec3::ZERO);
        let mut pose = Transform::default();
        let mut gait = ActorMotion::default();
        let corner = Vec3::X * 0.5;
        let beyond = corner + Vec3::Z * 0.5;
        track.walk(&mut pose, &mut gait, corner, 0.07, 1.);
        track.walk(&mut pose, &mut gait, beyond, TICK + RESERVE - 0.07, 1.);
        assert!(track.guide.distance(corner) < 1e-5);
        assert!(pose.translation.z.abs() < 1e-5);
        track.walk(&mut pose, &mut gait, beyond, 0.45, 1.);
        assert_eq!(pose.translation, beyond);
        assert!(!track.is_pending(beyond));
    }

    #[test]
    fn irregular_display_intervals_keep_the_same_player_and_patrol_stride() {
        for step in [0.2, 0.5] {
            let mut irregular = Travel::new(Vec3::ZERO);
            let mut steady = Travel::new(Vec3::ZERO);
            let (mut a, mut b) = (Transform::default(), Transform::default());
            let (mut left, mut right) = (ActorMotion::default(), ActorMotion::default());
            for tick in 1..=16 {
                let target = Vec3::X * (tick as f32 * step);
                for dt in [0.013, 0.005, 0.037, 0.019, 0.026] {
                    irregular.walk(&mut a, &mut left, target, dt, 1.);
                }
                for _ in 0..3 {
                    steady.walk(&mut b, &mut right, target, 1. / 30., 1.);
                }
                assert!(a.translation.distance(b.translation) < 0.0001);
                assert!(a.rotation.dot(b.rotation).abs() > 0.999);
                assert!((left.speed - right.speed).abs() < 0.05);
                assert!((left.phase - right.phase).cos() > 0.999);
            }
        }
    }

    #[test]
    fn a_late_30_hz_frame_never_interrupts_a_running_stride() {
        let mut track = Travel::new(Vec3::ZERO);
        let mut pose = Transform::default();
        let mut gait = ActorMotion::default();
        for tick in 1..=14 {
            let target = Vec3::X * (tick as f32 * 0.5);
            for _ in 0..if tick % 2 == 0 { 2 } else { 4 } {
                let previous = pose.translation.x;
                track.walk(&mut pose, &mut gait, target, 1. / 30., 1.);
                if tick >= 6 {
                    let speed = (pose.translation.x - previous) * 30.;
                    assert!((speed - 5.).abs() < 0.02, "speed {speed}");
                }
            }
        }
    }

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
