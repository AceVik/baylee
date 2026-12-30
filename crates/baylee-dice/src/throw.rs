//! One die's way to a given result, computed backwards from it.
//!
//! The die lies there at the end, turned as the result asks. Before that it
//! rocked once on another edge; before that it rolled over an edge or a few
//! from the faces beside; before that it bounced twice, spinning, off the
//! first place it hit. Each piece ends in the pose the next begins with, so
//! nothing is ever turned into place, and at every contact the body touches
//! the felt and does not enter it.
//!
//! The same contacts are the sound's clock ([`Path::contacts`]).

use crate::{
    skin::{around, coin_edge, core},
    solid::{Shape, Solid},
};
use glam::{Quat, Vec3};
use std::f32::consts::{PI, TAU};

/// How long the longest throw takes, from the hand to the last rock.
pub const DURATION: f32 = 1.84;

/// Where a die is.
#[derive(Clone, Copy, Debug)]
pub struct Pose {
    /// Its middle, in radii, from the place where it comes to rest.
    pub position: Vec3,
    /// How it is turned.
    pub rotation: Quat,
}

/// A finished body as the felt meets it: a solid and the ball its edges are
/// rounded with.
#[derive(Clone, Debug)]
pub struct Body {
    solid: Solid,
    /// The solid's corners, drawn in by the rounding.
    corners: Vec<Vec3>,
    rounding: f32,
}

/// One edge of the face a body lies on, seen from the foot of its middle.
#[derive(Clone, Copy, Debug)]
struct Brink {
    /// Outwards over the edge, level.
    out: Vec3,
    /// How far the edge is.
    away: f32,
    /// How high the middle stands over it.
    high: f32,
    /// How far to turn about it to lie on the next face.
    turn: f32,
}

impl Body {
    /// The body of `solid` with its edges rounded by `rounding` radii.
    #[must_use]
    pub fn new(solid: Solid, rounding: f32) -> Self {
        let corners = if solid.shape == Shape::Coin {
            // It rolls round its rim, which is round and has no corners.
            let (out, high) = coin_edge(&solid, rounding);
            around()
                .skip(1)
                .flat_map(|(_, away)| [1.0, -1.0].map(|side| away * out + Vec3::Y * high * side))
                .collect()
        } else {
            solid.corners.iter().map(|&c| c * core(rounding)).collect()
        };
        Self {
            solid,
            corners,
            rounding,
        }
    }

    /// Its solid.
    #[must_use]
    pub const fn solid(&self) -> &Solid {
        &self.solid
    }

    /// How far its edges are rounded.
    #[must_use]
    pub const fn rounding(&self) -> f32 {
        self.rounding
    }

    /// How high its middle is when it touches the felt.
    #[must_use]
    pub fn support(&self, rotation: Quat) -> f32 {
        let down = rotation.inverse() * Vec3::NEG_Y;
        let lowest = self.corners.iter().map(|c| c.dot(down));
        lowest.fold(f32::NEG_INFINITY, f32::max) + self.rounding
    }

    /// How far it is above the felt.
    #[must_use]
    pub fn clearance(&self, pose: &Pose) -> f32 {
        (pose.position.y - self.support(pose.rotation)).max(0.0)
    }

    /// How far its shadow reaches from the middle in 24 directions, a full
    /// turn of X towards Z in steps of 15 degrees, when the light falls
    /// along `ray` (level, for a drop of one).
    #[must_use]
    pub fn outline(&self, rotation: Quat, ray: Vec3) -> [f32; 24] {
        let mut reach = [f32::NEG_INFINITY; 24];
        for corner in &self.corners {
            let at = rotation * *corner;
            let (x, z) = (at.x + ray.x * at.y, at.z + ray.z * at.y);
            for (k, reach) in reach.iter_mut().enumerate() {
                let (sin, cos) = (k as f32 * (TAU / 24.0)).sin_cos();
                *reach = reach.max(x * cos + z * sin);
            }
        }
        reach
    }

    fn touching(&self, level: Vec3, rotation: Quat) -> Pose {
        Pose {
            position: level.with_y(self.support(rotation)),
            rotation,
        }
    }

    /// The edge of the face below that lies most nearly towards `towards`.
    fn brink(&self, rotation: Quat, towards: Vec3) -> Brink {
        let index = self.solid.lies_on(rotation);
        let face = &self.solid.faces[index];
        let shrink = core(self.rounding);
        let mut best: Option<(f32, Brink)> = None;
        for edge in &self.solid.edges {
            if !edge.faces.contains(&(index as u8)) {
                continue;
            }
            let across = usize::from(edge.faces[usize::from(usize::from(edge.faces[0]) == index)]);
            let next = self.solid.faces[across].normal;
            let out = (next - face.normal * next.dot(face.normal)).normalize();
            let level = (rotation * out).with_y(0.0).normalize();
            let brink = Brink {
                out: level,
                away: self.solid.corner(edge.ends[0]).dot(out) * shrink,
                high: face.offset * shrink,
                turn: face.normal.dot(next).clamp(-1.0, 1.0).acos(),
            };
            let fit = level.dot(towards);
            if best.is_none_or(|(known, _)| fit > known) {
                best = Some((fit, brink));
            }
        }
        best.map_or(
            Brink {
                out: Vec3::Z,
                away: 0.0,
                high: face.offset,
                turn: PI,
            },
            |(_, brink)| brink,
        )
    }

    /// `rest`, leaning over `brink` by `angle`. It turns about the edge and
    /// rolls on the edge's rounding.
    fn leaning(&self, rest: &Pose, brink: &Brink, angle: f32) -> Pose {
        let rotation = Quat::from_axis_angle(Vec3::Y.cross(brink.out), angle) * rest.rotation;
        let (sin, cos) = angle.sin_cos();
        let along = brink.high * sin + brink.away * (1.0 - cos) + self.rounding * angle;
        self.touching(rest.position + brink.out * along, rotation)
    }
}

/// What a throw is asked for.
#[derive(Clone, Copy, Debug)]
pub struct Ask {
    /// The rotation it ends with, the result on top.
    pub target: Quat,
    /// Which side of the throw's middle it flies on: -1 or 1. Dice thrown
    /// together keep apart by it.
    pub side: f32,
    /// Which of the throws with this result it is.
    pub variant: u32,
    /// How much later than the others it hits, in seconds.
    pub late: f32,
}

/// A contact with the felt.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Contact {
    /// When, in seconds from the start.
    pub at: f32,
    /// How hard, from 0 to 1.
    pub force: f32,
    /// Whether it falls on a face, which is a fuller sound than a corner.
    pub flat: bool,
}

/// A piece of the way. Times are the path's.
#[derive(Clone, Copy, Debug)]
enum Leg {
    /// In the air, spinning about one axis, along a parabola that ends in
    /// `to` and began `from` it.
    Flight {
        to: Pose,
        from: Vec3,
        spin: Vec3,
        lift: f32,
    },
    /// Over an edge from `angle` down onto the face it lies on in `onto`.
    Over {
        onto: Pose,
        brink: Brink,
        angle: f32,
    },
    /// Up on another edge and back.
    Rock {
        onto: Pose,
        brink: Brink,
        angle: f32,
    },
    /// A coin rolling round its rim, lower and lower, faster and faster.
    Ring {
        onto: Pose,
        lean: f32,
        turns: f32,
        from: f32,
    },
}

/// A die's whole way, ready to be asked for any moment of it.
#[derive(Clone, Debug)]
pub struct Path {
    legs: Vec<(f32, f32, Leg)>,
    contacts: Vec<Contact>,
    rest: Pose,
}

/// Three fractions out of a variant. They shape the throw, never its result.
fn fractions(ask: &Ask) -> Vec3 {
    let seed = if ask.side < 0.0 {
        ask.variant
    } else {
        ask.variant ^ 0x85eb_ca6b
    };
    let [a, b, c, _] = seed.wrapping_mul(0x9e37_79b9).rotate_right(5).to_le_bytes();
    Vec3::new(f32::from(a), f32::from(b), f32::from(c)) / 255.0
}

/// How many edges a shape rolls over before it lies: the rounder, the more.
const fn rolls(shape: Shape) -> usize {
    match shape {
        Shape::Coin => 0,
        Shape::D4 | Shape::D6 | Shape::D8 => 1,
        Shape::D3 | Shape::D10 | Shape::D12 => 2,
        Shape::D20 => 3,
    }
}

impl Path {
    /// The way of `body` to what `ask` names. It comes in from +Z.
    #[must_use]
    pub fn new(body: &Body, ask: &Ask) -> Self {
        if body.solid.shape == Shape::Coin {
            return Self::coin(body, ask);
        }
        let v = fractions(ask);
        let outside = Vec3::X * ask.side;
        let towards = outside + Vec3::Z * (0.13 + v.y * 0.35);
        let rest = body.touching(Vec3::ZERO, ask.target);

        // The contacts, each varied by itself so that the variation does not
        // add up and two clicks never fall together.
        let count = rolls(body.solid.shape);
        let spare = 0.10 * (count - 1) as f32;
        let first = 0.53 - spare * 0.35 + 0.032 * v.x + ask.late;
        let bounce = 0.93 - spare * 0.55 + 0.030 * v.y + ask.late;
        let edge = 1.19 - spare * 0.75 + 0.025 * v.z + ask.late;
        let flat = 1.45 + spare * 0.20 + 0.032 * v.x + ask.late;
        let still = 1.62 + spare * 0.20 + 0.032 * v.y + ask.late;

        let mut legs = Vec::new();
        let mut contacts = vec![Contact {
            at: still,
            force: 0.19,
            flat: false,
        }];

        // The last rock, too weak to tip it over.
        let brink = body.brink(ask.target, towards);
        let other = body.brink(
            ask.target,
            Quat::from_rotation_y(ask.side * TAU / 3.0) * brink.out,
        );
        legs.push((
            flat,
            still,
            Leg::Rock {
                onto: rest,
                brink: other,
                angle: 0.44 + 0.12 * v.z,
            },
        ));

        // Over the edges, from the last back to the first. Each takes a
        // little longer than the one before it.
        let share = |k: usize| (1.0 + 0.55 * (count - 1 - k) as f32) / Self::shares(count);
        let mut onto = rest;
        let mut until = flat;
        let mut over = brink;
        for k in 0..count {
            over = body.brink(onto.rotation, towards);
            let begins = if k + 1 == count {
                edge
            } else {
                until - (flat - edge) * share(k)
            };
            contacts.push(Contact {
                at: until,
                force: if k == 0 { 0.37 } else { 0.30 - 0.03 * k as f32 },
                flat: true,
            });
            // The first of them only falls: the bounce ends astride the
            // edge, most of the way over.
            let angle = if k + 1 == count {
                over.turn * (0.8123 + 0.0812 * v.x)
            } else {
                over.turn
            };
            legs.push((
                begins,
                until,
                Leg::Over {
                    onto,
                    brink: over,
                    angle,
                },
            ));
            onto = body.leaning(&onto, &over, angle);
            until = begins;
        }
        contacts.push(Contact {
            at: edge,
            force: 0.47,
            flat: false,
        });

        Self::thrown(
            body,
            v,
            ask.side,
            &over,
            onto,
            [first, bounce, edge],
            &mut legs,
            &mut contacts,
        );
        legs.reverse();
        contacts.reverse();
        Self {
            legs,
            contacts,
            rest,
        }
    }

    /// The throw and its two bounces, down to where the die first stands
    /// astride an edge.
    #[allow(clippy::too_many_arguments)]
    fn thrown(
        body: &Body,
        v: Vec3,
        side: f32,
        over: &Brink,
        astride: Pose,
        [first, bounce, edge]: [f32; 3],
        legs: &mut Vec<(f32, f32, Leg)>,
        contacts: &mut Vec<Contact>,
    ) {
        let outside = Vec3::X * side;
        let along = over.out;
        let roll = Vec3::Y.cross(along);
        let turn = Vec3::Y * side;
        let hop = Leg::Flight {
            to: astride,
            from: along * (0.42 + v.x * 0.11) + Vec3::Z * 0.23,
            spin: (roll + turn * (v.z - 0.5)).normalize() * (1.3 + 0.25 * v.y),
            lift: 31.0,
        };
        let before = Self::begin(body, &hop);
        legs.push((bounce, edge, hop));
        contacts.push(Contact {
            at: bounce,
            force: 0.64,
            flat: false,
        });
        let leap = Leg::Flight {
            to: before,
            from: outside * 0.27 + Vec3::Z * 0.86 + along * 0.09,
            spin: (roll + Vec3::X * 0.5 + turn * (v.x - 0.75)).normalize() * (4.3 + 0.55 * v.z),
            lift: 31.0,
        };
        let before = Self::begin(body, &leap);
        legs.push((first, bounce, leap));
        contacts.push(Contact {
            at: first,
            force: 1.0,
            flat: true,
        });
        let release = outside * (1.43 + v.y * 0.24) + Vec3::Z * (3.05 + v.z * 0.36);
        let from = (release - before.position).with_y(0.65);
        let spin = Vec3::Y.cross(from) + turn * (1.9 * v.z - 0.9);
        legs.push((
            0.0,
            first,
            Leg::Flight {
                to: before,
                from,
                spin: spin.normalize() * (9.3 + v.x),
                lift: 31.0,
            },
        ));
    }

    fn shares(count: usize) -> f32 {
        (0..count)
            .map(|k| 1.0 + 0.55 * (count - 1 - k) as f32)
            .sum()
    }

    /// A coin goes up and turns over many times, strikes the felt leaning,
    /// hops once and rings out on its rim.
    fn coin(body: &Body, ask: &Ask) -> Self {
        let v = fractions(ask);
        let rest = body.touching(Vec3::ZERO, ask.target);
        let strike = 0.92 + 0.03 * v.x + ask.late;
        let settle = 1.13 + 0.02 * v.y + ask.late;
        let still = 1.70 + 0.03 * v.z + ask.late;
        let turns = 2.3 + 0.7 * v.x;
        let from = TAU * v.y;
        let lean = 0.34 + 0.05 * v.z;
        let ring = Leg::Ring {
            onto: rest,
            lean,
            turns: turns * ask.side,
            from,
        };
        let up = Self::pose(body, &ring, settle, still, settle);
        let across = Vec3::X * ask.side;
        let hop = Leg::Flight {
            to: up,
            from: across * 0.12 + Vec3::Z * 0.42,
            spin: Vec3::X * (0.55 + 0.2 * v.y) + Vec3::Y * ask.side * 0.4,
            lift: 31.0,
        };
        let struck = Self::begin(body, &hop);
        let toss = Leg::Flight {
            to: struck,
            from: (across * (0.55 + 0.3 * v.z) + Vec3::Z * (2.6 + 0.4 * v.y)).with_y(0.5),
            // Whole turns over, end over end, with a little of the wrist.
            spin: Vec3::X * -(TAU * 3.0 + 2.2 * v.z) + Vec3::Y * ask.side * (0.5 + v.x),
            lift: 26.0,
        };
        let mut contacts = vec![
            Contact {
                at: strike,
                force: 1.0,
                flat: false,
            },
            Contact {
                at: settle,
                force: 0.62,
                flat: false,
            },
        ];
        // Each time round, the rim's low point passes the same place.
        let mut last = settle;
        for k in 1..8 {
            let done = 1.0 - (1.0 - k as f32 / 8.0).sqrt();
            let at = settle + (still - settle) * (0.18 + 0.82 * (1.0 - done).mul_add(-1.0, 1.0));
            if at - last > 0.045 {
                contacts.push(Contact {
                    at,
                    force: 0.34 * (1.0 - k as f32 / 9.0),
                    flat: false,
                });
                last = at;
            }
        }
        contacts.push(Contact {
            at: still,
            force: 0.16,
            flat: true,
        });
        Self {
            legs: vec![
                (0.0, strike, toss),
                (strike, settle, hop),
                (settle, still, ring),
            ],
            contacts,
            rest,
        }
    }

    /// Where a flight began.
    fn begin(body: &Body, leg: &Leg) -> Pose {
        Self::pose(body, leg, 0.0, 1.0, 0.0)
    }

    fn pose(body: &Body, leg: &Leg, begins: f32, ends: f32, at: f32) -> Pose {
        let left = ((ends - at) / (ends - begins)).clamp(0.0, 1.0);
        match *leg {
            Leg::Flight {
                to,
                from,
                spin,
                lift,
            } => {
                let first = Quat::from_scaled_axis(spin) * to.rotation;
                let mut start = body.touching(to.position + from, first);
                start.position.y += from.y;
                if left >= 1.0 {
                    return start;
                }
                let before = ends - at;
                let rise = lift * before * (at - begins);
                Pose {
                    position: to.position.lerp(start.position, left) + Vec3::Y * rise,
                    rotation: Quat::from_scaled_axis(spin * left) * to.rotation,
                }
            }
            Leg::Over { onto, brink, angle } => {
                // Slow over the crest, then it falls.
                let eased = left + 0.055 * (TAU * left).sin();
                body.leaning(&onto, &brink, angle * eased)
            }
            Leg::Rock { onto, brink, angle } => {
                body.leaning(&onto, &brink, angle * left * (1.0 - left))
            }
            Leg::Ring {
                onto,
                lean,
                turns,
                from,
            } => {
                let round = from + TAU * turns * (1.0 - left.powf(1.45));
                let axis = Vec3::new(round.cos(), 0.0, round.sin());
                let rotation = Quat::from_axis_angle(axis, lean * left.powf(0.8)) * onto.rotation;
                body.touching(onto.position, rotation)
            }
        }
    }

    /// Where the die is `seconds` after the start.
    #[must_use]
    pub fn at(&self, body: &Body, seconds: f32) -> Pose {
        self.legs
            .iter()
            .find(|(_, ends, _)| seconds < *ends)
            .map_or(self.rest, |(begins, ends, leg)| {
                Self::pose(body, leg, *begins, *ends, seconds.max(*begins))
            })
    }

    /// Every contact with the felt, in order.
    #[must_use]
    pub fn contacts(&self) -> &[Contact] {
        &self.contacts
    }

    /// When it lies still.
    #[must_use]
    pub fn still(&self) -> f32 {
        self.legs.last().map_or(0.0, |(_, ends, _)| *ends)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::Marks;

    fn marks(shape: Shape) -> Marks {
        if shape == Shape::Coin {
            Marks::Flip
        } else {
            Marks::Numbers
        }
    }

    /// Every shape in both roundings with every result, a few variants and
    /// both sides.
    fn all(mut check: impl FnMut(Shape, u8, &Body, &Ask, &Path)) {
        for shape in Shape::ALL {
            for rounding in [0.022, 0.052] {
                let body = Body::new(Solid::new(shape), rounding);
                for result in 1..=shape.sides() {
                    for k in 0..6 {
                        let variant = u32::from(result) * 131 + k * 977;
                        // Upright for the thrower, and for a reader who sits
                        // beside or across from them.
                        let seat = [0.0, 0.0, 0.0, 1.57, 3.1, -2.2][k as usize];
                        let yaw = (k as f32 - 2.5) * 0.08 + seat;
                        let ask = Ask {
                            target: Quat::from_rotation_y(yaw)
                                * marks(shape).shown(body.solid(), result),
                            side: if k % 2 == 0 { -1.0 } else { 1.0 },
                            variant,
                            late: 0.02 * k as f32,
                        };
                        let path = Path::new(&body, &ask);
                        check(shape, result, &body, &ask, &path);
                    }
                }
            }
        }
    }

    /// The lowest point of the body, measured without its own support.
    fn lowest(body: &Body, pose: &Pose) -> f32 {
        let skin = crate::skin::skin(body.solid(), Marks::Bare, body.rounding(), |_| 0);
        skin.vertices
            .iter()
            .map(|v| (pose.rotation * v.position).y + pose.position.y)
            .fold(f32::INFINITY, f32::min)
    }

    #[test]
    fn every_throw_ends_flat_on_the_result_it_was_asked_for() {
        all(|shape, result, body, ask, path| {
            for t in [path.still(), path.still() + 5.0] {
                let rest = path.at(body, t);
                assert_eq!(rest.rotation, ask.target);
                assert!(rest.position.with_y(0.0).length() < 1e-6);
                assert!(body.clearance(&rest) < 1e-5);
            }
            let face = &body.solid.faces[body.solid.lies_on(ask.target)];
            let flat = face.offset * core(body.rounding) + body.rounding;
            assert!(
                (path.rest.position.y - flat).abs() < 1e-5,
                "{shape:?} {result}"
            );
            assert!(lowest(body, &path.rest).abs() < 1e-4);
        });
    }

    #[test]
    fn nothing_jumps_and_nothing_enters_the_felt() {
        all(|shape, result, body, _, path| {
            let mut last = path.at(body, 0.0);
            let frames = 480;
            for frame in 1..=frames {
                let t = frame as f32 / frames as f32 * (path.still() + 0.05);
                let pose = path.at(body, t);
                assert!(pose.rotation.is_normalized());
                let sunk = body.support(pose.rotation) - pose.position.y;
                assert!(
                    sunk < 1e-4,
                    "{shape:?} {result} at {t}: {sunk} under the felt"
                );
                // A step of a 240th of a second: no farther than a fast
                // throw goes, no more of a turn than its spin. A coin goes
                // up faster than anything else moves.
                let fast = if shape == Shape::Coin { 0.12 } else { 0.085 };
                let moved = pose.position.distance(last.position);
                let turned = pose.rotation.angle_between(last.rotation);
                assert!(moved < fast, "{shape:?} {result} at {t}: moved {moved}");
                assert!(turned < 0.26, "{shape:?} {result} at {t}: turned {turned}");
                last = pose;
            }
        });
    }

    #[test]
    fn every_contact_is_heard_when_the_body_touches_the_felt() {
        all(|shape, _, body, _, path| {
            assert!(path.contacts().is_sorted_by(|a, b| a.at < b.at));
            assert!(path.contacts().len() >= 5);
            for contact in path.contacts() {
                let pose = path.at(body, contact.at);
                assert!(body.clearance(&pose) < 1e-3, "{shape:?} {contact:?}");
                assert!((0.0..=1.0).contains(&contact.force));
            }
            assert!(path.still() < 2.0, "{shape:?} takes {}", path.still());
        });
    }

    #[test]
    fn a_die_rolls_over_every_edge_onto_a_face() {
        all(|shape, _, body, _, path| {
            for (_, ends, leg) in &path.legs {
                if let Leg::Over { .. } = leg {
                    let pose = path.at(body, *ends);
                    let flat = &body.solid.faces[body.solid.lies_on(pose.rotation)];
                    assert!(
                        (pose.rotation * flat.normal).dot(Vec3::NEG_Y) > 0.9999,
                        "{shape:?} stops on an edge"
                    );
                }
            }
            let over = path
                .legs
                .iter()
                .filter(|(_, _, leg)| matches!(leg, Leg::Over { .. }))
                .count();
            assert_eq!(over, rolls(shape));
        });
    }

    #[test]
    fn two_throws_of_one_result_take_two_ways() {
        let body = Body::new(Solid::new(Shape::D20), 0.022);
        let target = Marks::Numbers.shown(body.solid(), 20);
        let way = |variant| {
            let ask = Ask {
                target,
                side: 1.0,
                variant,
                late: 0.0,
            };
            Path::new(&body, &ask).at(&body, 0.3)
        };
        assert!(way(1).position.distance(way(2).position) > 0.02);
        assert!(way(1).rotation.angle_between(way(2).rotation) > 0.05);
    }

    #[test]
    fn the_d8_is_thrown_as_the_upkeep_dice_always_were() {
        // Sampled from the pair's own animation before it moved here. Its
        // sounds and its rhythm were tuned to these numbers.
        let body = Body::new(Solid::new(Shape::D8), 0.052);
        let target = Quat::from_rotation_y(0.095) * Marks::Upkeep.shown(body.solid(), 3);
        for (side, late, t, position, turned) in [
            (
                -1.0,
                0.078,
                0.38,
                [-1.37817, 3.72854, 2.35927],
                [-0.15088, -0.44303, -0.59673, -0.65182],
            ),
            (
                -1.0,
                0.078,
                0.95,
                [-0.97082, 1.76477, 1.04535],
                [-0.73069, 0.49175, 0.35660, 0.31163],
            ),
            (
                -1.0,
                0.078,
                1.52,
                [-0.02337, 0.61696, 0.01663],
                [0.13491, 0.81209, -0.42875, -0.37214],
            ),
            (
                1.0,
                0.0,
                0.38,
                [1.45500, 2.89658, 2.12026],
                [0.36876, -0.05168, -0.04839, 0.92683],
            ),
            (
                1.0,
                0.0,
                1.235,
                [0.56210, 0.69645, 0.25684],
                [0.38822, 0.74098, -0.09685, -0.53930],
            ),
            (
                1.0,
                0.0,
                1.52,
                [-0.00720, 0.64240, -0.07557],
                [0.17360, 0.77653, -0.48278, -0.36577],
            ),
        ] {
            let ask = Ask {
                target,
                side,
                variant: 5,
                late,
            };
            let pose = Path::new(&body, &ask).at(&body, t);
            assert!(pose.position.distance(Vec3::from_array(position)) < 1e-3);
            assert!(pose.rotation.dot(Quat::from_array(turned)).abs() > 1.0 - 1e-4);
        }
    }
}
