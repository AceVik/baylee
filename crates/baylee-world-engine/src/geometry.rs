//! All collision checks use integer decimetres and swept line segments.

pub use baylee_world_protocol::Footprint as Obstacle;
use baylee_world_protocol::Point;

use crate::ZoneSpec;

/// Candidate detours, just beyond the pedestrian footprint. A disc gets
/// an octagon with enough slack for chords and integer rounding.
pub(crate) fn corners(obstacle: Obstacle, out: &mut Vec<Point>) {
    const MARGIN: i16 = Obstacle::CLEARANCE + 2;
    match obstacle {
        Obstacle::Rect { min, max } => {
            for x in [min.x - MARGIN, max.x + MARGIN] {
                for z in [min.z - MARGIN, max.z + MARGIN] {
                    out.push(Point { x, z });
                }
            }
        }
        Obstacle::Disc { center, radius } => {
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

impl ZoneSpec {
    /// A click inside scenery aims at its near edge. Preserve an open goal on
    /// the far side so the worker can still route around the obstacle. Only
    /// in-bounds clicks are projected, advancing by at most one map width.
    pub fn approach(&self, from: Point, to: Point) -> Option<Point> {
        if !from.within(self.radius()) || !to.within(self.radius()) {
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
        a.within(self.radius())
            && b.within(self.radius())
            && self.obstacles.iter().all(|block| !block.blocks(a, b, 0))
    }

    /// Exact straight-line visibility including intermediate rounding. Most
    /// lines avoid even the extra decimetre. Near a tangent, check every
    /// rounded microstep, so a moving actor can always advance by one sample.
    pub(crate) fn visible(&self, a: Point, b: Point) -> bool {
        let line = Line::new(a, b);
        self.obstacles.iter().all(|block| {
            !block.blocks(a, b, 1)
                || (!block.blocks(a, b, 0)
                    && (1..=line.length).all(|n| !block.blocks(line.at(n - 1), line.at(n), 0)))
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
