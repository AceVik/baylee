//! All collision checks use integer decimetres and swept line segments.

use baylee_world_protocol::Point;
use serde::Deserialize;

use crate::ZoneSpec;

/// Pedestrian radius. Rectangles have conservative square corners.
const BODY: i16 = 3;

/// Closed footprint of a solid piece of scenery.
#[derive(Clone, Copy, Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub enum Obstacle {
    /// Axis-aligned building, river bank or grove.
    Rect {
        /// North-west extent.
        min: Point,
        /// South-east extent.
        max: Point,
    },
    /// Fountain or other round fixture.
    Disc {
        /// Centre.
        center: Point,
        /// Positive radius in decimetres.
        radius: i16,
    },
}

impl Obstacle {
    pub(crate) fn valid(self) -> bool {
        match self {
            Self::Rect { min, max } => {
                min.in_bounds() && max.in_bounds() && min.x < max.x && min.z < max.z
            }
            Self::Disc { center, radius } => center.in_bounds() && (1..=240).contains(&radius),
        }
    }

    /// Candidate detours, just beyond the pedestrian footprint. A disc gets
    /// an octagon with enough slack for chords and integer rounding.
    pub(crate) fn corners(self, out: &mut Vec<Point>) {
        const MARGIN: i16 = BODY + 2;
        match self {
            Self::Rect { min, max } => {
                for x in [min.x - MARGIN, max.x + MARGIN] {
                    for z in [min.z - MARGIN, max.z + MARGIN] {
                        out.push(Point { x, z });
                    }
                }
            }
            Self::Disc { center, radius } => {
                let axis = (radius + MARGIN) * 11 / 10 + 1;
                let diagonal = (axis * 71 + 99) / 100;
                for (dx, dz) in [
                    (axis, 0),
                    (diagonal, diagonal),
                    (0, axis),
                    (-diagonal, diagonal),
                    (-axis, 0),
                    (-diagonal, -diagonal),
                    (0, -axis),
                    (diagonal, -diagonal),
                ] {
                    out.push(Point {
                        x: center.x + dx,
                        z: center.z + dz,
                    });
                }
            }
        }
    }

    fn blocks(self, a: Point, b: Point, padding: i16) -> bool {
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

impl ZoneSpec {
    /// A click inside scenery aims at its near edge. Preserve an open goal on
    /// the far side so the worker can still route around the obstacle. Only
    /// in-bounds clicks are projected, with at most 480 one-decimetre probes.
    pub fn approach(&self, from: Point, to: Point) -> Option<Point> {
        if !from.in_bounds() || !to.in_bounds() {
            return None;
        }
        let line = Line::new(to, from);
        (0..=line.length)
            .map(|sample| line.at(sample))
            .find(|at| self.walkable(*at))
    }

    /// Is this position legal for a character, including body clearance?
    pub fn walkable(&self, at: Point) -> bool {
        self.traversable(at, at)
    }

    /// Can an actor take this step without crossing a barrier?
    pub fn traversable(&self, a: Point, b: Point) -> bool {
        a.in_bounds()
            && b.in_bounds()
            && self
                .obstacles
                .iter()
                .all(|block| block.valid() && !block.blocks(a, b, BODY))
    }

    /// Exact straight-line visibility including intermediate rounding. Most
    /// lines avoid even the extra decimetre. Near a tangent, check every
    /// rounded microstep, so a moving actor can always advance by one sample.
    pub(crate) fn visible(&self, a: Point, b: Point) -> bool {
        let line = Line::new(a, b);
        self.obstacles.iter().all(|block| {
            !block.blocks(a, b, BODY + 1)
                || (!block.blocks(a, b, BODY)
                    && (1..=line.length).all(|n| !block.blocks(line.at(n - 1), line.at(n), BODY)))
        })
    }
}

/// Integer digital line. The dominant axis advances one decimetre per
/// sample. Interpolation uses the fixed endpoints so rounding cannot drift.
#[derive(Clone, Copy)]
pub(crate) struct Line {
    start: Point,
    pub(crate) end: Point,
    pub(crate) length: u16,
}

impl Line {
    pub(crate) fn new(start: Point, end: Point) -> Self {
        let length = start.x.abs_diff(end.x).max(start.z.abs_diff(end.z));
        Self { start, end, length }
    }

    pub(crate) fn at(&self, sample: u16) -> Point {
        if sample >= self.length {
            return self.end;
        }
        let d = i32::from(self.length);
        let t = i32::from(sample);
        let axis = |a, b| (i32::from(a) * (d - t) + i32::from(b) * t + d / 2).div_euclid(d) as i16;
        Point {
            x: axis(self.start.x, self.end.x),
            z: axis(self.start.z, self.end.z),
        }
    }
}
