//! A shape as its face planes, and the corners and edges those planes make.
//!
//! Only the directions of the faces are written down. The corners are where
//! three or more planes meet, so every face is flat by construction, and a
//! new shape is a list of directions.

use glam::{Quat, Vec3};
use std::f32::consts::{PI, TAU};

/// The shapes of the set. A d100 is two d10 (`Marks::Tens` and
/// `Marks::Units`), and a d2 is the coin.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum Shape {
    /// A coin: two faces and a rim cut into facets.
    Coin,
    /// A three-sided rod with pointed ends. It lies on a side, so the ridge
    /// on top is the result.
    D3,
    /// A tetrahedron. The corner on top is the result.
    D4,
    /// A cube.
    D6,
    /// An octahedron.
    D8,
    /// A pentagonal trapezohedron.
    D10,
    /// A dodecahedron.
    D12,
    /// An icosahedron.
    D20,
}

/// Facets of a coin's rim. With its two faces it has as many planes as a
/// d20, which is what the shader has room for.
const RIM: usize = MOST_FACES - 2;

/// The most planes a shape has.
pub const MOST_FACES: usize = 20;

/// One face.
#[derive(Clone, Debug)]
pub struct Face {
    /// Outwards, of length 1.
    pub normal: Vec3,
    /// From the middle to the plane.
    pub offset: f32,
    /// Its corners, counter-clockwise from outside.
    pub corners: Vec<u8>,
}

/// One edge and the two faces it lies between.
#[derive(Clone, Copy, Debug)]
pub struct Edge {
    /// Its two corners.
    pub ends: [u8; 2],
    /// Its two faces.
    pub faces: [u8; 2],
}

/// A convex solid, its farthest corner 1 from the middle.
#[derive(Clone, Debug)]
pub struct Solid {
    /// Which it is.
    pub shape: Shape,
    /// Its faces.
    pub faces: Vec<Face>,
    /// Its corners.
    pub corners: Vec<Vec3>,
    /// Its edges, each once.
    pub edges: Vec<Edge>,
}

/// How far two computed points may lie apart and be one.
const SAME: f32 = 1e-4;

impl Shape {
    /// Every shape, from the fewest results to the most.
    pub const ALL: [Self; 8] = [
        Self::Coin,
        Self::D3,
        Self::D4,
        Self::D6,
        Self::D8,
        Self::D10,
        Self::D12,
        Self::D20,
    ];

    /// How many results it has.
    #[must_use]
    pub const fn sides(self) -> u8 {
        match self {
            Self::Coin => 2,
            Self::D3 => 3,
            Self::D4 => 4,
            Self::D6 => 6,
            Self::D8 => 8,
            Self::D10 => 10,
            Self::D12 => 12,
            Self::D20 => 20,
        }
    }

    /// The shape with `sides` results, where the set has one.
    #[must_use]
    pub fn of_sides(sides: u32) -> Option<Self> {
        Self::ALL
            .into_iter()
            .find(|shape| u32::from(shape.sides()) == sides)
    }

    /// How large it is beside the others, as a factor on the radius they
    /// share: a tetrahedron or a rod of the same reach as an icosahedron has
    /// far less of a body, and looked like a splinter beside it.
    #[must_use]
    pub const fn size(self) -> f32 {
        match self {
            Self::D3 => 1.30,
            Self::D4 => 1.22,
            Self::Coin | Self::D6 => 1.06,
            Self::D8 | Self::D10 | Self::D12 | Self::D20 => 1.0,
        }
    }

    /// The outward directions of its faces, and how far out each lies
    /// against the others.
    fn planes(self) -> Vec<(Vec3, f32)> {
        let around = |k: usize, of: usize| TAU * k as f32 / of as f32;
        let signs = [1.0_f32, -1.0];
        let golden = f32::midpoint(1.0, 5.0_f32.sqrt());
        let even = |all: Vec<Vec3>| all.into_iter().map(|n| (n.normalize(), 1.0)).collect();
        match self {
            Self::Coin => {
                let mut all = vec![(Vec3::Y, 0.155), (Vec3::NEG_Y, 0.155)];
                all.extend((0..RIM).map(|k| {
                    let turn = around(k, RIM);
                    (Vec3::new(turn.sin(), 0.0, turn.cos()), 1.0)
                }));
                all
            }
            Self::D3 => {
                // The rod lies along X. Each end is three facets that meet in
                // a point, one over each side.
                let (inside, shoulder) = (0.262, 0.70);
                let mut all = Vec::new();
                for k in 0..3 {
                    let turn = around(k, 3) + PI;
                    let side = Vec3::new(0.0, turn.cos(), turn.sin());
                    all.push((side, inside));
                    for end in signs {
                        let slant = (side * (1.0 - shoulder) + Vec3::X * end * inside).normalize();
                        all.push((slant, slant.x * end));
                    }
                }
                all.sort_by(|a, b| a.0.x.abs().total_cmp(&b.0.x.abs()));
                all
            }
            Self::D4 => even(vec![
                Vec3::new(1.0, 1.0, 1.0),
                Vec3::new(1.0, -1.0, -1.0),
                Vec3::new(-1.0, 1.0, -1.0),
                Vec3::new(-1.0, -1.0, 1.0),
            ]),
            Self::D6 => even(vec![
                Vec3::X,
                Vec3::Y,
                Vec3::Z,
                Vec3::NEG_Z,
                Vec3::NEG_Y,
                Vec3::NEG_X,
            ]),
            Self::D8 => even(
                (0..8)
                    .map(|k| {
                        let sign = |bit: u8| if k & bit == 0 { 1.0 } else { -1.0 };
                        Vec3::new(sign(1), sign(2), sign(4))
                    })
                    .collect(),
            ),
            Self::D10 => {
                // The slant that gives the body of a common d10: a little
                // taller than a cube's corner, a belt that zigzags gently.
                let (flat, steep) = 48.0_f32.to_radians().sin_cos();
                even(
                    (0..10)
                        .map(|k| {
                            let turn = around(k, 10);
                            let up = if k % 2 == 0 { steep } else { -steep };
                            Vec3::new(flat * turn.sin(), up, flat * turn.cos())
                        })
                        .collect(),
                )
            }
            Self::D12 => {
                let mut all = Vec::new();
                for a in signs {
                    for b in signs {
                        let (one, long) = (a, b * golden);
                        all.push(Vec3::new(0.0, one, long));
                        all.push(Vec3::new(one, long, 0.0));
                        all.push(Vec3::new(long, 0.0, one));
                    }
                }
                even(all)
            }
            Self::D20 => {
                let mut all = Vec::new();
                for a in signs {
                    for b in signs {
                        for c in signs {
                            all.push(Vec3::new(a, b, c));
                        }
                        let (short, long) = (a / golden, b * golden);
                        all.push(Vec3::new(0.0, short, long));
                        all.push(Vec3::new(short, long, 0.0));
                        all.push(Vec3::new(long, 0.0, short));
                    }
                }
                even(all)
            }
        }
    }
}

impl Solid {
    /// The solid of `shape`.
    #[must_use]
    pub fn new(shape: Shape) -> Self {
        let mut planes = shape.planes();
        let mut corners = meetings(&planes);
        let reach = corners.iter().map(|c| c.length()).fold(0.0, f32::max);
        for (_, offset) in &mut planes {
            *offset /= reach;
        }
        for corner in &mut corners {
            *corner /= reach;
        }
        let faces: Vec<Face> = planes
            .iter()
            .map(|&(normal, offset)| Face {
                normal,
                offset,
                corners: around_a_face(normal, offset, &corners),
            })
            .collect();
        let edges = edges(&faces);
        Self {
            shape,
            faces,
            corners,
            edges,
        }
    }

    /// The corner numbered `index`.
    #[must_use]
    pub fn corner(&self, index: u8) -> Vec3 {
        self.corners[usize::from(index)]
    }

    /// The middle of a face: the mean of its corners.
    #[must_use]
    pub fn centre(&self, face: usize) -> Vec3 {
        let corners = &self.faces[face].corners;
        corners.iter().map(|&c| self.corner(c)).sum::<Vec3>() / corners.len() as f32
    }

    /// The face that lies on the felt when the solid stands turned by
    /// `rotation`.
    #[must_use]
    pub fn lies_on(&self, rotation: Quat) -> usize {
        let down = rotation.inverse() * Vec3::NEG_Y;
        (0..self.faces.len())
            .max_by(|&a, &b| {
                let along = |face: usize| self.faces[face].normal.dot(down);
                along(a).total_cmp(&along(b))
            })
            .unwrap_or_default()
    }
}

/// Every point where three planes meet and no other plane cuts off.
fn meetings(planes: &[(Vec3, f32)]) -> Vec<Vec3> {
    let mut found: Vec<Vec3> = Vec::new();
    for (i, &(a, da)) in planes.iter().enumerate() {
        for (j, &(b, db)) in planes.iter().enumerate().skip(i + 1) {
            for &(c, dc) in &planes[j + 1..] {
                let volume = a.dot(b.cross(c));
                if volume.abs() < SAME {
                    continue;
                }
                let at = (b.cross(c) * da + c.cross(a) * db + a.cross(b) * dc) / volume;
                let inside = planes.iter().all(|&(n, d)| n.dot(at) <= d + SAME);
                if inside && found.iter().all(|known| known.distance(at) > SAME * 10.0) {
                    found.push(at);
                }
            }
        }
    }
    found
}

/// The corners on one plane, counter-clockwise from outside.
fn around_a_face(normal: Vec3, offset: f32, corners: &[Vec3]) -> Vec<u8> {
    let right = normal.any_orthonormal_vector();
    let up = normal.cross(right);
    let middle = normal * offset;
    let mut on: Vec<(f32, u8)> = corners
        .iter()
        .enumerate()
        .filter(|(_, corner)| (normal.dot(**corner) - offset).abs() < SAME * 10.0)
        .map(|(index, corner)| {
            let out = *corner - middle;
            (out.dot(up).atan2(out.dot(right)), index as u8)
        })
        .collect();
    on.sort_by(|a, b| a.0.total_cmp(&b.0));
    on.into_iter().map(|(_, index)| index).collect()
}

fn edges(faces: &[Face]) -> Vec<Edge> {
    let mut found = Vec::new();
    for (i, face) in faces.iter().enumerate() {
        for (at, &a) in face.corners.iter().enumerate() {
            let b = face.corners[(at + 1) % face.corners.len()];
            // The neighbour walks the same edge the other way round.
            let neighbour = faces.iter().position(|other| {
                let last = other.corners.len();
                (0..last).any(|k| other.corners[k] == b && other.corners[(k + 1) % last] == a)
            });
            if let Some(j) = neighbour
                && i < j
            {
                found.push(Edge {
                    ends: [a, b],
                    faces: [i as u8, j as u8],
                });
            }
        }
    }
    found
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_shape_closes_with_the_corners_and_edges_it_should_have() {
        for (shape, faces, corners, sides) in [
            (Shape::Coin, 20, 36, None),
            (Shape::D3, 9, 8, None),
            (Shape::D4, 4, 4, Some(3)),
            (Shape::D6, 6, 8, Some(4)),
            (Shape::D8, 8, 6, Some(3)),
            (Shape::D10, 10, 12, Some(4)),
            (Shape::D12, 12, 20, Some(5)),
            (Shape::D20, 20, 12, Some(3)),
        ] {
            let solid = Solid::new(shape);
            assert_eq!(solid.faces.len(), faces, "{shape:?}");
            assert_eq!(solid.corners.len(), corners, "{shape:?}");
            // Euler: corners - edges + faces = 2.
            assert_eq!(solid.edges.len(), corners + faces - 2, "{shape:?}");
            if let Some(sides) = sides {
                assert!(solid.faces.iter().all(|f| f.corners.len() == sides));
            }
            assert!(faces <= MOST_FACES);
        }
    }

    #[test]
    fn every_face_is_flat_and_every_other_corner_lies_behind_it() {
        for shape in Shape::ALL {
            let solid = Solid::new(shape);
            for face in &solid.faces {
                assert!((face.normal.length() - 1.0).abs() < 1e-6);
                for (index, corner) in solid.corners.iter().enumerate() {
                    let above = face.normal.dot(*corner) - face.offset;
                    if face.corners.contains(&(index as u8)) {
                        assert!(above.abs() < 1e-5, "{shape:?}");
                    } else {
                        assert!(above < -1e-2, "{shape:?}: a corner nearly on a face");
                    }
                }
                // The corners run counter-clockwise.
                let at = |k: usize| solid.corner(face.corners[k]);
                assert!((at(1) - at(0)).cross(at(2) - at(1)).dot(face.normal) > 0.0);
            }
        }
    }

    #[test]
    fn a_die_is_fair_every_face_that_can_lie_down_is_the_same() {
        for shape in Shape::ALL {
            let solid = Solid::new(shape);
            let lie = usize::from(shape.sides());
            let first = &solid.faces[0];
            let area = |face: &Face| {
                let at = |k: usize| solid.corner(face.corners[k]);
                (1..face.corners.len() - 1)
                    .map(|k| (at(k) - at(0)).cross(at(k + 1) - at(0)).length() * 0.5)
                    .sum::<f32>()
            };
            for face in &solid.faces[..lie] {
                assert!((face.offset - first.offset).abs() < 1e-5, "{shape:?}");
                assert!((area(face) - area(first)).abs() < 1e-4, "{shape:?}");
            }
            // No rim facet and no end of the rod is as low as those: a die
            // never comes to stand on one.
            for face in &solid.faces[lie..] {
                assert!(face.offset > first.offset * 1.5, "{shape:?}");
            }
        }
    }

    #[test]
    fn opposite_faces_are_parallel_where_a_shape_has_them() {
        for shape in [
            Shape::Coin,
            Shape::D6,
            Shape::D8,
            Shape::D10,
            Shape::D12,
            Shape::D20,
        ] {
            let solid = Solid::new(shape);
            for face in &solid.faces {
                assert!(
                    solid
                        .faces
                        .iter()
                        .any(|other| other.normal.dot(face.normal) < -1.0 + 1e-6),
                    "{shape:?}"
                );
            }
        }
    }
}
