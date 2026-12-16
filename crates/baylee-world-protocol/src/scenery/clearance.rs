//! Client interaction hints use the worker's swept pedestrian footprint.
//! Routing and movement remain authoritative on the worker.

use crate::{Footprint, Point, Snapshot, near};

impl Snapshot {
    /// The personal portal can be reached from farther away with training.
    #[must_use]
    pub fn can_reach_portal(&self, point: Point) -> bool {
        self.me.near_portal(point)
            && self
                .obstacles
                .iter()
                .all(|o| !o.blocks(self.me.at, point, 0))
    }

    /// Is the projected target within speaking distance on this side of a
    /// wall? The realm repeats this check using the latest accepted positions.
    #[must_use]
    pub fn can_reach(&self, at: Point) -> bool {
        near(self.me.at, at) && self.obstacles.iter().all(|o| !o.blocks(self.me.at, at, 0))
    }
}

impl Footprint {
    /// Pedestrian radius in decimetres. Rectangles have conservative square corners.
    pub const CLEARANCE: i16 = 3;

    /// A closed footprint includes the pedestrian radius. The path planner
    /// may reserve an additional decimetre to account for rounded substeps.
    #[must_use]
    pub fn blocks(self, a: Point, b: Point, extra: u8) -> bool {
        if !self.valid() || !a.in_bounds() || !b.in_bounds() {
            return true;
        }
        let padding = Self::CLEARANCE + i16::from(extra);
        match self {
            Self::Rect { min, max } => {
                // Separating axes are the two map axes and the segment normal.
                let (left, right) = (min.x - padding, max.x + padding);
                let (top, bottom) = (min.z - padding, max.z + padding);
                if a.x.max(b.x) < left
                    || a.x.min(b.x) > right
                    || a.z.max(b.z) < top
                    || a.z.min(b.z) > bottom
                {
                    return false;
                }
                let signs = [(left, top), (left, bottom), (right, top), (right, bottom)]
                    .map(|(x, z)| side(a, b, Point { x, z }));
                signs.iter().any(|&v| v <= 0) && signs.iter().any(|&v| v >= 0)
            }
            Self::Disc { center, radius } => {
                let r2 = i64::from(radius + padding).pow(2);
                let len2 = a.distance_squared(b);
                let projected = i64::from(center.x - a.x) * i64::from(b.x - a.x)
                    + i64::from(center.z - a.z) * i64::from(b.z - a.z);
                if projected <= 0 {
                    a.distance_squared(center) <= r2
                } else if projected >= len2 {
                    b.distance_squared(center) <= r2
                } else {
                    side(a, b, center).pow(2) <= r2 * len2
                }
            }
        }
    }
}

// Inputs are clipped to the content bounds before any i16 subtraction.
fn side(a: Point, b: Point, p: Point) -> i64 {
    i64::from(b.x - a.x) * i64::from(p.z - a.z) - i64::from(b.z - a.z) * i64::from(p.x - a.x)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn both_shapes_block_tangents_and_invalid_positions_in_either_direction() {
        for solid in [
            Footprint::Rect {
                min: Point { x: -3, z: -3 },
                max: Point { x: 3, z: 3 },
            },
            Footprint::Disc {
                center: Point::default(),
                radius: 3,
            },
        ] {
            for x in [-12, 12] {
                let a = Point { x, z: 6 };
                let b = Point { x: -x, z: 6 };
                assert!(solid.blocks(a, b, 0));
                let a = Point { z: 7, ..a };
                let b = Point { z: 7, ..b };
                assert!(!solid.blocks(a, b, 0));
                assert!(solid.blocks(a, b, 1));
                assert!(solid.blocks(
                    Point {
                        x: i16::MIN,
                        z: i16::MAX
                    },
                    b,
                    u8::MAX
                ));
            }
        }
    }
}
