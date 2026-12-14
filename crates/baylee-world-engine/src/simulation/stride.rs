//! The wire's decimetres and the circular step limit allow only a few
//! velocities. Diffuse the sideways rounding error over future ticks so a
//! shallow bearing survives steering, even with a new target every tick.

use crate::ZoneSpec;
use baylee_world_protocol::Point;

const UNIT: i64 = 1024;

#[derive(Clone, Copy, Default)]
pub(super) struct Remainder {
    x: i64,
    z: i64,
}

impl Remainder {
    /// A held direction never queues a path around the far side of a wall.
    /// Try the requested step first, then slide along the collision boundary
    /// by minimizing velocity error over the small legal disk. Staying put
    /// wins ties, so a head-on collision cannot produce sideways drift.
    pub(super) fn steer(
        self,
        zone: &ZoneSpec,
        from: Point,
        heading: Point,
        speed: u16,
    ) -> (Point, Self) {
        let goal = Point {
            x: from.x + heading.x,
            z: from.z + heading.z,
        };
        let (desired, remainder) = self.step(from, goal, speed);
        if zone.traversable(from, desired) {
            return (desired, remainder);
        }
        let radius = speed as i16;
        let mut best = from;
        let mut error = from.distance_squared(desired);
        for dx in -radius..=radius {
            for dz in -radius..=radius {
                let candidate = Point {
                    x: from.x + dx,
                    z: from.z + dz,
                };
                let score = candidate.distance_squared(desired);
                if score < error
                    && from.distance_squared(candidate) <= i64::from(speed).pow(2)
                    && zone.traversable(from, candidate)
                {
                    best = candidate;
                    error = score;
                }
            }
        }
        (best, remainder)
    }

    /// Carry only the component normal to the current course. Speed lost to
    /// integer rounding must never accumulate into a burst of forward speed.
    fn across(self, x: i64, z: i64) -> Self {
        let signed_area = x * self.z - z * self.x;
        let length2 = x * x + z * z;
        Self {
            x: (-z * signed_area / length2).clamp(-UNIT, UNIT),
            z: (x * signed_area / length2).clamp(-UNIT, UNIT),
        }
    }

    pub(super) fn step(self, from: Point, to: Point, speed: u16) -> (Point, Self) {
        let x = i64::from(to.x - from.x);
        let z = i64::from(to.z - from.z);
        let speed = i64::from(speed);
        let length = ((x * x + z * z) * UNIT * UNIT).isqrt();
        let carry = self.across(x, z);
        let want_x = x * speed * UNIT * UNIT / length + carry.x;
        let want_z = z * speed * UNIT * UNIT / length + carry.z;

        // For each legal x component the closest z is just a clamped round.
        // Ties prefer the first x, independent of host or floating point.
        let mut best = i64::MAX;
        let mut step = Point::default();
        for dx in 0..=speed.min(x.abs()) {
            let bound = (speed * speed - dx * dx).isqrt().min(z.abs());
            let dz = ((want_z * z.signum() + UNIT / 2) / UNIT).clamp(0, bound);
            if dx == 0 && dz == 0 {
                continue;
            }
            let dx = dx * x.signum();
            let dz = dz * z.signum();
            let error = (want_x - dx * UNIT).pow(2) + (want_z - dz * UNIT).pow(2);
            if error < best {
                best = error;
                step = Point {
                    x: dx as i16,
                    z: dz as i16,
                };
            }
        }
        let remainder = Self {
            x: want_x - i64::from(step.x) * UNIT,
            z: want_z - i64::from(step.z) * UNIT,
        };
        let next = Point {
            x: from.x + step.x,
            z: from.z + step.z,
        };
        (next, remainder.across(x, z))
    }
}
