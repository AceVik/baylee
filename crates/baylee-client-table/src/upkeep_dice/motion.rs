//! Sample the throw backwards from the two prescribed faces. The presentation
//! never decides a result, integrates a frame delta or snaps a die into place.

use super::BEVEL;
use bevy::prelude::{Quat, Vec3};
use std::f32::consts::TAU;

pub(super) const DURATION: f32 = 1.84;
pub(super) const LANE: f32 = 1.67;
const CORE: f32 = 1.0 - BEVEL;

pub(super) struct Pose {
    pub position: Vec3,
    pub rotation: Quat,
}

/// Variation only affects the throw, never the chosen face. Three independent
/// fractions keep adjacent previews from following the same path.
fn variation(side: usize, variant: u32) -> Vec3 {
    let seed = if side == 0 {
        variant
    } else {
        variant ^ 0x85eb_ca6b
    };
    let [a, b, c, _] = seed.wrapping_mul(0x9e37_79b9).rotate_right(5).to_le_bytes();
    Vec3::new(f32::from(a), f32::from(b), f32::from(c)) / 255.0
}

/// The same clock drives contact sounds and the animation, even when a frame
/// spans several impacts. Stagger the pair and alternate which die lands first.
pub(super) fn impacts(side: usize, variant: u32) -> [f32; 5] {
    let v = variation(side, variant);
    let lag = if (variant & 1 == 0) == (side == 0) {
        0.0
    } else {
        0.078
    };
    // Vary absolute times so jitter cannot accumulate into overlapping clicks.
    [
        0.53 + 0.032 * v.x + lag,
        0.93 + 0.030 * v.y + lag,
        1.19 + 0.025 * v.z + lag,
        1.45 + 0.032 * v.x + lag,
        1.62 + 0.032 * v.y + lag,
    ]
}

// For each opposite pair of tips, the upper tip projects towards the midpoint
// of the edge opposite the lower one on the bottom face. Roll in from outside
// so the two dice stay apart, even when both outcomes are identical.
fn edge_direction(target: Quat, approach: Vec3) -> Vec3 {
    let mut best = Vec3::ZERO;
    for axis in [Vec3::X, Vec3::Y, Vec3::Z] {
        let tip = target * axis;
        let direction = tip.with_y(0.0) * tip.y.signum();
        if direction.dot(approach) > best.dot(approach) {
            best = direction;
        }
    }
    best.normalize()
}

impl Pose {
    // The rounded solid is the sum of an octahedron and a sphere. Its lowest
    // tip (among ±X, ±Y, ±Z) determines the centre height at every contact.
    fn support(rotation: Quat) -> f32 {
        (rotation.inverse() * Vec3::Y).abs().max_element() * CORE + BEVEL
    }

    pub(super) fn clearance(&self) -> f32 {
        (self.position.y - Self::support(self.rotation)).max(0.)
    }

    fn contact(heading: Vec3, rotation: Quat) -> Self {
        let support = Self::support(rotation);
        Self {
            position: heading.with_y(support),
            rotation,
        }
    }

    fn pivot(target: Quat, direction: Vec3, angle: f32) -> Self {
        let rotation = Quat::from_axis_angle(Vec3::Y.cross(direction), angle) * target;
        // Rotate about the core edge at (inradius of the face, -inradius
        // of the solid), adding the distance rolled on the rounded fillet.
        let (sin, cos) = angle.sin_cos();
        let travel = CORE * (sin / 3.0_f32.sqrt() + (1.0 - cos) / 6.0_f32.sqrt()) + BEVEL * angle;
        Self::contact(direction * travel, rotation)
    }

    // Times count backwards from this impact. In flight the die spins around
    // a fixed axis and follows a parabola between the two support heights.
    // An octahedron has isotropic inertia. An impulse changes the axis only
    // on contact. Scaled axes preserve whole revolutions unlike shortest slerp.
    fn flight(self, travel: Vec3, spin: Vec3, before: f32, duration: f32) -> Self {
        let mut start = Self::contact(
            self.position + travel,
            Quat::from_scaled_axis(spin) * self.rotation,
        );
        start.position.y += travel.y;
        if before >= duration {
            return start;
        }
        let t = before / duration;
        let rise = 31.0 * before * (duration - before);
        Self {
            position: self.position.lerp(start.position, t) + Vec3::Y * rise,
            rotation: Quat::from_scaled_axis(spin * t) * self.rotation,
        }
    }
}

/// Local space in units of one die radius. The origin is the point on the
/// table under the resting die. `target` has the selected face pointing up.
pub(super) fn sample(side: usize, variant: u32, target: Quat, seconds: f32) -> Pose {
    let [first, bounce, edge, face, rest] = impacts(side, variant);
    if seconds >= rest {
        return Pose::contact(Vec3::ZERO, target);
    }
    let v = variation(side, variant);
    let sign = if side == 0 { -1.0 } else { 1.0 };
    let outside = Vec3::X * sign;
    let direction = edge_direction(target, outside + Vec3::Z * (0.13 + v.y * 0.35));
    if seconds >= face {
        // A final rock onto a different edge, too weak to tip the die over.
        let t = (seconds - face) / (rest - face);
        let next = Quat::from_rotation_y(sign * TAU / 3.0) * direction;
        return Pose::pivot(target, next, (0.44 + 0.12 * v.z) * t * (1.0 - t));
    }

    // The last bounce lands astride an edge. Slow at the crest then fall
    // onto the final face, keeping that edge in contact throughout.
    let t = ((face - seconds) / (face - edge)).min(1.0);
    let angle = (1.0 + v.x * 0.1) * (t + 0.055 * (TAU * t).sin());
    let pose = Pose::pivot(target, direction, angle);
    if seconds >= edge {
        return pose;
    }
    let roll = Vec3::Y.cross(direction);
    let pose = pose.flight(
        direction * (0.42 + v.x * 0.11) + Vec3::Z * 0.23,
        (roll + Vec3::Y * sign * (v.z - 0.5)).normalize() * (1.3 + 0.25 * v.y),
        edge - seconds,
        edge - bounce,
    );
    if seconds >= bounce {
        return pose;
    }
    let pose = pose.flight(
        outside * 0.27 + Vec3::Z * 0.86 + direction * 0.09,
        (roll + Vec3::X * 0.5 + Vec3::Y * sign * (v.x - 0.75)).normalize() * (4.3 + 0.55 * v.z),
        bounce - seconds,
        bounce - first,
    );
    if seconds >= first {
        return pose;
    }
    let release = outside * (1.43 + v.y * 0.24) + Vec3::Z * (3.05 + v.z * 0.36);
    let travel = (release - pose.position).with_y(0.65);
    let axis = Vec3::Y.cross(travel) + Vec3::Y * sign * (1.9 * v.z - 0.9);
    pose.flight(
        travel,
        axis.normalize() * (9.3 + v.x),
        first - seconds,
        first,
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    fn landing(face: u8, yaw: f32) -> Quat {
        let signs = [1, 2, 4].map(|bit| if face & bit == 0 { 1.0 } else { -1.0 });
        Quat::from_rotation_y(yaw)
            * Quat::from_rotation_arc(Vec3::from_array(signs).normalize(), Vec3::Y)
    }

    // Measure the six tips in world space independently of the calculation
    // that placed the body.
    fn clearance(pose: &Pose) -> f32 {
        let low = [Vec3::X, Vec3::Y, Vec3::Z]
            .map(|axis| (pose.rotation * axis).y.abs())
            .into_iter()
            .fold(0.0, f32::max);
        pose.position.y - low * CORE - BEVEL
    }

    #[test]
    fn both_dice_can_be_heard_as_separate_impacts() {
        for variant in 0..512 {
            let left = impacts(0, variant);
            let right = impacts(1, variant);
            for hit in left {
                assert!(right.iter().all(|other| (hit - other).abs() > 0.04));
            }
        }
    }

    #[test]
    fn all_eight_results_reach_the_table_without_snapping_at_an_impact() {
        for side in 0..2 {
            for face in 0..8 {
                let target = landing(face, -0.15);
                let variant = u32::from(face);
                let times = impacts(side, variant);
                assert!(times.is_sorted() && times[4] < DURATION);
                for t in times {
                    let hit = sample(side, variant, target, t);
                    assert!(clearance(&hit).abs() < 0.00001);
                    for near in [t - 0.0001, t + 0.0001] {
                        let other = sample(side, variant, target, near);
                        assert!(hit.position.distance(other.position) < 0.003);
                        assert!(hit.rotation.angle_between(other.rotation) < 0.004);
                    }
                }
                let rest = sample(side, variant, target, DURATION);
                let late = sample(side, variant, target, 4.0);
                assert_eq!(rest.rotation, target);
                assert_eq!(late.position, rest.position);
                assert_eq!(late.rotation, target);
                assert!(rest.position.with_y(0.0).length() < f32::EPSILON);
            }
        }
    }

    #[test]
    fn airborne_then_rolling_on_the_felt_in_separate_lanes() {
        for side in 0..2 {
            let sign = if side == 0 { -1.0 } else { 1.0 };
            for variant in 0_u8..64 {
                let target = landing(variant % 8, f32::from(variant) * 0.37);
                let variant = u32::from(variant);
                let times = impacts(side, variant);
                for frame in 0..=240_u16 {
                    let t = f32::from(frame) * DURATION / 240.0;
                    let pose = sample(side, variant, target, t);
                    assert!(pose.rotation.is_normalized());
                    let distance = LANE + sign * pose.position.x;
                    assert!((1.0..3.55).contains(&distance));
                    assert!(pose.position.z.abs() < 3.42);
                    if t >= times[2] {
                        assert!(clearance(&pose).abs() < 0.00001);
                    } else if times.iter().all(|hit| (t - hit).abs() > 0.00001) {
                        assert!(clearance(&pose) > 0.0);
                    }
                }
            }
        }
    }
}
