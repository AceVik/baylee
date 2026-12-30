//! The one mesh builder. A finished die is its solid drawn in by the
//! rounding and rolled round by a ball of that size: the faces stay flat, an
//! edge becomes a piece of a cylinder, a corner a piece of a ball, and they
//! meet without a step in the shading.
//!
//! A face with several marks (a d4, a d3) is cut between them, so that every
//! piece reads one mark; the cut lies in the plane and cannot be seen.

use crate::{
    marks::{Decal, Mark, Marks},
    solid::{Shape, Solid},
};
use glam::{Vec2, Vec3};

/// One vertex.
#[derive(Clone, Copy, Debug)]
pub struct Vertex {
    /// Where, in radii.
    pub position: Vec3,
    /// Outwards.
    pub normal: Vec3,
    /// In the mark's square, `0..1`, and past it outside.
    pub uv: Vec2,
    /// How far the nearest edge of its face is; -1 on a rounded edge or
    /// corner.
    pub edge: f32,
    /// The mark's cell in its atlas; -1 for none, -2 on a coin's rim.
    pub cell: f32,
}

/// The finished surface.
#[derive(Clone, Debug, Default)]
pub struct Skin {
    /// Its vertices.
    pub vertices: Vec<Vertex>,
    /// Three a triangle, counter-clockwise from outside.
    pub triangles: Vec<u32>,
}

/// Where a solid's corner lies on the finished body, before the ball.
#[must_use]
pub const fn core(rounding: f32) -> f32 {
    1.0 - rounding
}

/// The solid of `shape` with `marks`, its edges rounded by `rounding` radii.
/// `cell` says where a mark lies in the atlas.
#[must_use]
pub fn skin(solid: &Solid, marks: Marks, rounding: f32, cell: impl Fn(Mark) -> u8) -> Skin {
    if solid.shape == Shape::Coin {
        return minted(solid, marks, rounding, cell);
    }
    let mut skin = Skin::default();
    let decals = marks.decals(solid);
    let core = core(rounding);
    let (steps, rings) = (8, 3);

    for (index, face) in solid.faces.iter().enumerate() {
        let outline: Vec<Vec3> = face
            .corners
            .iter()
            .map(|&c| solid.corner(c) * core + face.normal * rounding)
            .collect();
        let here: Vec<&Decal> = decals
            .iter()
            .filter(|d| usize::from(d.face) == index)
            .collect();
        // One wedge an edge, so that the distance to the nearest edge is
        // the distance to the wedge's own, which a triangle interpolates.
        for (a, inwards, wedge) in wedges(&outline, face.normal) {
            let vertex = |position: Vec3| Vertex {
                position,
                normal: face.normal,
                uv: Vec2::ZERO,
                edge: inwards.dot(position - a).max(0.0),
                cell: -1.0,
            };
            if here.is_empty() {
                skin.polygon(wedge.iter().copied().map(vertex));
            }
            for decal in &here {
                let mut piece = wedge.clone();
                for other in &here {
                    let across = other.at - decal.at;
                    if across.length_squared() > 0.0 {
                        let edge = across.dot((other.at + decal.at) * 0.5);
                        piece = behind(&piece, across, edge);
                    }
                }
                let right = decal.right(solid);
                let cell = f32::from(cell(decal.mark));
                skin.polygon(piece.into_iter().map(|position| {
                    let from = position - decal.at;
                    let at = Vec2::new(from.dot(right), -from.dot(decal.up)) / decal.width;
                    Vertex {
                        uv: at + 0.5,
                        cell,
                        ..vertex(position)
                    }
                }));
            }
        }
    }

    for edge in &solid.edges {
        let [a, b] = edge.ends.map(|c| solid.corner(c) * core);
        let [n, m] = edge.faces.map(|f| solid.faces[usize::from(f)].normal);
        let start = skin.len();
        for step in 0..=steps {
            let normal = between(n, m, step as f32 / steps as f32);
            skin.round(a, normal, rounding);
            skin.round(b, normal, rounding);
        }
        for step in 0..steps {
            let at = start + step * 2;
            skin.triangle([at, at + 1, at + 2]);
            skin.triangle([at + 1, at + 3, at + 2]);
        }
    }

    for index in 0..solid.corners.len() as u8 {
        let corner = solid.corner(index) * core;
        let normals = round_a_corner(solid, index);
        let middle = normals.iter().sum::<Vec3>().normalize();
        for (k, &from) in normals.iter().enumerate() {
            let to = normals[(k + 1) % normals.len()];
            let start = skin.len();
            for ring in 0..=rings {
                for step in 0..=steps {
                    let rim = between(from, to, step as f32 / steps as f32);
                    let normal = between(middle, rim, ring as f32 / rings as f32);
                    skin.round(corner, normal, rounding);
                }
            }
            for ring in 0..rings {
                for step in 0..steps {
                    let at = start + ring * (steps + 1) + step;
                    let out = at + steps + 1;
                    if ring > 0 {
                        skin.triangle([at, at + 1, out]);
                    }
                    skin.triangle([at + 1, out + 1, out]);
                }
            }
        }
    }
    skin
}

/// How many steps a coin's round outline has.
const ROUND: u16 = 96;

/// Where the centres of the ball that rounds a coin's edge lie: how far out
/// and how high.
pub(crate) fn coin_edge(solid: &Solid, rounding: f32) -> (f32, f32) {
    let corner = solid.corner(0) * core(rounding);
    (corner.with_y(0.0).length(), corner.y.abs())
}

/// The coin's rim in `ROUND` steps, the first one again at the end.
pub(crate) fn around() -> impl Iterator<Item = (f32, Vec3)> {
    (0..=ROUND).map(|k| {
        let part = f32::from(k) / f32::from(ROUND);
        let (sin, cos) = (part * std::f32::consts::TAU).sin_cos();
        (part, Vec3::new(sin, 0.0, cos))
    })
}

/// A coin is not cut from planes but turned: two round faces and a smooth
/// rim. The rim's `uv` is how far round and how high, for the reeding.
fn minted(solid: &Solid, marks: Marks, rounding: f32, cell: impl Fn(Mark) -> u8) -> Skin {
    let mut skin = Skin::default();
    let (out, high) = coin_edge(solid, rounding);
    let decals = marks.decals(solid);
    for (index, side) in [(0_u8, 1.0_f32), (1, -1.0)] {
        let normal = Vec3::Y * side;
        let decal = decals.iter().find(|d| d.face == index);
        let vertex = |position: Vec3, edge: f32| {
            let (uv, cell) = decal.map_or((Vec2::ZERO, -1.0), |decal| {
                let from = position - decal.at;
                let at = Vec2::new(from.dot(decal.right(solid)), -from.dot(decal.up));
                (at / decal.width + 0.5, f32::from(cell(decal.mark)))
            });
            Vertex {
                position,
                normal,
                uv,
                edge,
                cell,
            }
        };
        let level = normal * (high + rounding);
        let start = skin.len();
        skin.vertices.push(vertex(level, out));
        skin.vertices
            .extend(around().map(|(_, away)| vertex(level + away * out, 0.0)));
        for k in 1..=u32::from(ROUND) {
            skin.triangle([start, start + k, start + k + 1]);
        }
    }
    // From the upper face over the rounding, down the side and round again.
    let bend = |k: u16| (f32::from(k) / 4.0 * std::f32::consts::FRAC_PI_2).sin_cos();
    let upper = (0..=4).map(|k| (bend(k), high));
    let lower = (0..=4).map(|k| (bend(4 - k), -high));
    let profile: Vec<_> = upper.chain(lower).collect();
    let start = skin.len();
    for ((sin, cos), level) in &profile {
        for (part, away) in around() {
            let normal = (away * *sin + Vec3::Y * cos.copysign(*level)).normalize();
            let position = away * out + Vec3::Y * *level + normal * rounding;
            skin.vertices.push(Vertex {
                position,
                normal,
                uv: Vec2::new(part, position.y),
                edge: -1.0,
                cell: -2.0,
            });
        }
    }
    let row = u32::from(ROUND) + 1;
    for ring in 0..profile.len() as u32 - 1 {
        for k in 0..u32::from(ROUND) {
            let at = start + ring * row + k;
            skin.triangle([at, at + 1, at + row]);
            skin.triangle([at + 1, at + row + 1, at + row]);
        }
    }
    skin
}

/// A face cut along the lines that lie as far from one edge as from
/// another: for every edge one of its corners, the direction from it into
/// the face, and the part of the face it is nearest to.
fn wedges(outline: &[Vec3], normal: Vec3) -> Vec<(Vec3, Vec3, Vec<Vec3>)> {
    let edges: Vec<(Vec3, Vec3)> = outline
        .iter()
        .enumerate()
        .map(|(k, &a)| {
            let b = outline[(k + 1) % outline.len()];
            (a, normal.cross(b - a).normalize())
        })
        .collect();
    edges
        .iter()
        .enumerate()
        .map(|(k, &(a, inwards))| {
            let mut wedge = outline.to_vec();
            for (j, &(b, other)) in edges.iter().enumerate() {
                if j != k {
                    let edge = inwards.dot(a) - other.dot(b);
                    wedge = behind(&wedge, inwards - other, edge);
                }
            }
            (a, inwards, wedge)
        })
        .collect()
}

/// The normals of the faces round a corner, each beside its neighbour.
fn round_a_corner(solid: &Solid, corner: u8) -> Vec<Vec3> {
    let mut order: Vec<u8> = Vec::new();
    let mut edges: Vec<[u8; 2]> = solid
        .edges
        .iter()
        .filter(|e| e.ends.contains(&corner))
        .map(|e| e.faces)
        .collect();
    if let Some([a, b]) = edges.pop() {
        order.extend([a, b]);
        while let Some(at) = edges
            .iter()
            .position(|f| f.contains(&order[order.len() - 1]))
        {
            let [a, b] = edges.swap_remove(at);
            let next = if a == order[order.len() - 1] { b } else { a };
            if next != order[0] {
                order.push(next);
            }
        }
    }
    order
        .into_iter()
        .map(|f| solid.faces[usize::from(f)].normal)
        .collect()
}

/// Along the arc from `a` to `b`, both of length 1.
fn between(a: Vec3, b: Vec3, t: f32) -> Vec3 {
    let angle = a.dot(b).clamp(-1.0, 1.0).acos();
    if angle < 1e-4 {
        return a;
    }
    ((a * ((1.0 - t) * angle).sin() + b * (t * angle).sin()) / angle.sin()).normalize()
}

/// The part of a convex outline where `along · p <= edge`.
fn behind(outline: &[Vec3], along: Vec3, edge: f32) -> Vec<Vec3> {
    // A point on the line is on both sides: without the hair, wedges that
    // meet in one point lose or keep it by the last digit.
    let over = |p: Vec3| {
        let far = along.dot(p) - edge;
        if far.abs() < 1e-6 { 0.0 } else { far }
    };
    let mut kept = Vec::with_capacity(outline.len() + 1);
    for (k, &a) in outline.iter().enumerate() {
        let b = outline[(k + 1) % outline.len()];
        let (from, to) = (over(a), over(b));
        if from <= 0.0 {
            kept.push(a);
        }
        if (from < 0.0 && to > 0.0) || (from > 0.0 && to < 0.0) {
            kept.push(a.lerp(b, from / (from - to)));
        }
    }
    kept
}

impl Skin {
    fn len(&self) -> u32 {
        self.vertices.len() as u32
    }

    fn round(&mut self, corner: Vec3, normal: Vec3, rounding: f32) {
        self.vertices.push(Vertex {
            position: corner + normal * rounding,
            normal,
            uv: Vec2::ZERO,
            edge: -1.0,
            cell: -1.0,
        });
    }

    fn polygon(&mut self, outline: impl IntoIterator<Item = Vertex>) {
        let start = self.len();
        self.vertices.extend(outline);
        for k in 1..(self.len() - start).saturating_sub(1) {
            self.triangle([start, start + k, start + k + 1]);
        }
    }

    /// Wound to face outwards, whichever way round it was found.
    fn triangle(&mut self, mut indices: [u32; 3]) {
        let [a, b, c] = indices.map(|i| self.vertices[i as usize]);
        let out = a.normal + b.normal + c.normal;
        if (b.position - a.position)
            .cross(c.position - a.position)
            .dot(out)
            < 0.0
        {
            indices.swap(1, 2);
        }
        self.triangles.extend(indices);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::BTreeMap;

    fn sets(shape: Shape) -> Vec<Marks> {
        match shape {
            Shape::Coin => vec![Marks::Flip, Marks::Numbers],
            Shape::D6 => vec![Marks::Numbers, Marks::Planar, Marks::Bare],
            Shape::D8 => vec![Marks::Numbers, Marks::Upkeep],
            Shape::D10 => vec![Marks::Numbers, Marks::Units, Marks::Tens],
            _ => vec![Marks::Numbers, Marks::Bare],
        }
    }

    #[test]
    fn every_skin_is_closed_and_wound_outwards() {
        for shape in Shape::ALL {
            let solid = Solid::new(shape);
            for marks in sets(shape) {
                let skin = skin(&solid, marks, 0.04, |_| 0);
                let mut edges = BTreeMap::new();
                let mut area = 0.0;
                for triangle in skin.triangles.as_chunks::<3>().0 {
                    let corners = triangle.map(|i| skin.vertices[i as usize]);
                    let [a, b, c] = corners.map(|v| v.position);
                    let out = (b - a).cross(c - a);
                    area += out.length() * 0.5;
                    assert!(out.dot(corners[0].normal) > 0.0, "{shape:?} {marks:?}");
                    let key = |p: Vec3| (p * 5_000.0).round().as_ivec3().to_array();
                    for (i, j) in [(a, b), (b, c), (c, a)] {
                        *edges.entry((key(i), key(j))).or_insert(0_i32) += 1;
                        *edges.entry((key(j), key(i))).or_insert(0_i32) -= 1;
                    }
                }
                // A cut between two marks may end in the middle of an
                // edge's side; it is on the line and opens nothing.
                let open: f32 = edges
                    .iter()
                    .filter(|(_, count)| **count > 0)
                    .map(|((a, b), _)| {
                        let at = |p: &[i32; 3]| Vec3::from_array(p.map(|v| v as f32 / 5_000.0));
                        at(a).distance(at(b))
                    })
                    .sum();
                if !matches!(shape, Shape::D3 | Shape::D4) {
                    assert!(open < 1e-3, "{shape:?} {marks:?} is open by {open}");
                }
                assert!(area > 1.0);
            }
        }
    }

    #[test]
    fn the_farthest_corner_of_every_body_is_one_radius_out() {
        for shape in Shape::ALL {
            let solid = Solid::new(shape);
            for rounding in [0.018, 0.052] {
                let skin = skin(&solid, Marks::Bare, rounding, |_| 0);
                let reach = skin
                    .vertices
                    .iter()
                    .map(|v| v.position.length())
                    .fold(0.0, f32::max);
                // A corner whose neighbours lean unevenly has its farthest
                // point a hair beside the middle of its ball.
                assert!((0.985..=1.0001).contains(&reach), "{shape:?} {reach}");
            }
        }
    }

    #[test]
    fn the_edge_distance_is_true_everywhere_on_a_face() {
        for shape in Shape::ALL.into_iter().filter(|&s| s != Shape::Coin) {
            let solid = Solid::new(shape);
            let marks = sets(shape)[0];
            let skin = skin(&solid, marks, 0.04, |_| 0);
            for triangle in skin.triangles.as_chunks::<3>().0 {
                let corners = triangle.map(|i| skin.vertices[i as usize]);
                if corners[0].edge < 0.0 {
                    continue;
                }
                let at = (corners[0].position + corners[1].position + corners[2].position) / 3.0;
                let said = (corners[0].edge + corners[1].edge + corners[2].edge) / 3.0;
                // Measured against every plane, on the finished body.
                let normal = corners[0].normal;
                let true_one = solid
                    .faces
                    .iter()
                    .filter(|face| face.normal.dot(normal) < 0.9999)
                    .map(|face| {
                        let sin = (1.0 - face.normal.dot(normal).powi(2)).max(1e-6).sqrt();
                        let to = |n: Vec3, d: f32, p: Vec3| d - n.dot(p);
                        let sharp = at - normal * 0.04;
                        to(face.normal, face.offset * core(0.04), sharp) / sin
                    })
                    .fold(f32::INFINITY, f32::min);
                assert!(
                    (said - true_one).abs() < 2e-4,
                    "{shape:?}: {said} for {true_one}"
                );
            }
        }
    }

    #[test]
    fn a_coin_is_round() {
        let solid = Solid::new(Shape::Coin);
        let skin = skin(&solid, Marks::Flip, 0.05, |_| 0);
        let (out, high) = coin_edge(&solid, 0.05);
        for vertex in &skin.vertices {
            let away = vertex.position.with_y(0.0).length();
            assert!(away <= out + 0.0501 && vertex.position.y.abs() <= high + 0.0501);
            if vertex.edge >= 0.0 {
                assert!((vertex.edge - (out - away)).abs() < 1e-5);
            } else if vertex.position.y.abs() < high {
                assert!((away - out - 0.05).abs() < 1e-5);
            }
        }
    }

    #[test]
    fn a_mark_lies_whole_on_its_own_piece_of_a_face() {
        for shape in Shape::ALL {
            let solid = Solid::new(shape);
            for marks in sets(shape) {
                for decal in marks.decals(&solid) {
                    let face = &solid.faces[usize::from(decal.face)];
                    assert!((face.normal.dot(decal.at) - face.offset).abs() < 1e-5);
                    assert!(decal.up.dot(face.normal).abs() < 1e-5);
                    assert!((decal.up.length() - 1.0).abs() < 1e-5);
                    // The middle third of its square, where the figure is.
                    let right = decal.right(&solid);
                    for (x, y) in [(-0.2, -0.2), (0.2, -0.2), (-0.2, 0.2), (0.2, 0.2)] {
                        let at = decal.at + (right * x + decal.up * y) * decal.width;
                        for other in &solid.faces {
                            assert!(
                                other.normal.dot(at) <= other.offset + 1e-4,
                                "{shape:?} {marks:?} {:?} hangs over an edge",
                                decal.mark
                            );
                        }
                    }
                }
            }
        }
    }
}
