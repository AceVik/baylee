//! What is written on a die: which mark lies on which face, where and which
//! way up, and how a die has to be turned to show a result to a reader.

use crate::solid::{Shape, Solid};
use glam::{Mat3, Quat, Vec3};

/// The sets of marks.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Marks {
    /// 1 to the number of sides.
    Numbers,
    /// 0 to 9 on a d10: the units of a d100. Result 1 is the nought.
    Units,
    /// 00 to 90 on a d10: the tens of a d100. Result 1 is the double nought.
    Tens,
    /// The coin: the flip won, the flip lost.
    Flip,
    /// The eight marks of the upkeep dice, on a d8.
    Upkeep,
    /// The planar die's two marks and four bare faces, on a d6.
    Planar,
    /// Nothing: a body that stands in for a die with an unusual number of
    /// sides.
    Bare,
}

/// One mark of the atlas.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Mark {
    /// A plain number.
    Number(u8),
    /// A 6 or a 9 on a die that has both: with a line under its foot.
    Underlined(u8),
    /// A number of tens, two figures even for nought.
    Tens(u8),
    /// The coin's face for a flip that was won.
    Won,
    /// The coin's face for a flip that was lost.
    Lost,
    /// The planar die's walk to another plane.
    Planeswalk,
    /// The planar die's chaos.
    Chaos,
    /// One of the upkeep dice's eight, in the order of their font.
    Upkeep(u8),
}

/// One mark in its place.
#[derive(Clone, Copy, Debug)]
pub struct Decal {
    /// Which face it lies on.
    pub face: u8,
    /// Its middle, on that face.
    pub at: Vec3,
    /// The direction its top points to, in the face.
    pub up: Vec3,
    /// How wide the square is that it was drawn in.
    pub width: f32,
    /// What it is.
    pub mark: Mark,
}

impl Decal {
    /// The direction the reader's right lies in.
    #[must_use]
    pub fn right(&self, solid: &Solid) -> Vec3 {
        self.up.cross(solid.faces[usize::from(self.face)].normal)
    }
}

/// The upkeep dice's faces by their own axes: the corner a face's first
/// triangle points with, then the other two counter-clockwise.
const UPKEEP: [[Vec3; 3]; 8] = [
    [Vec3::X, Vec3::Z, Vec3::NEG_Y],
    [Vec3::X, Vec3::Y, Vec3::Z],
    [Vec3::Y, Vec3::X, Vec3::NEG_Z],
    [Vec3::Y, Vec3::NEG_Z, Vec3::NEG_X],
    [Vec3::Y, Vec3::NEG_X, Vec3::Z],
    [Vec3::NEG_Y, Vec3::Z, Vec3::NEG_X],
    [Vec3::NEG_Y, Vec3::NEG_X, Vec3::NEG_Z],
    [Vec3::NEG_Y, Vec3::NEG_Z, Vec3::X],
];

/// Where each of those is printed, off its photograph: its middle from the
/// corner of the sharp triangle's box, and its size, in edge lengths. The
/// first two stand on inverted triangles.
const UPKEEP_PRINT: [[f32; 3]; 8] = [
    [0.425, 0.273, 0.455],
    [0.497, 0.248, 0.545],
    [0.476, 0.512, 0.565],
    [0.524, 0.539, 0.450],
    [0.500, 0.572, 0.345],
    [0.505, 0.573, 0.370],
    [0.458, 0.493, 0.535],
    [0.491, 0.518, 0.470],
];

/// The rounding the photographs' prints were measured with.
const UPKEEP_ROUNDING: f32 = 0.052;

/// Which number each face of a shape carries, in the order of
/// [`Solid::faces`]; for a d4 and a d3, each corner and each ridge.
/// `examples/number.rs` found the longer ones: opposite faces add up to one
/// more than the sides, and no corner has clearly higher numbers round it
/// than another, so a die that is not quite true still favours no end of
/// the scale.
const fn numbering(shape: Shape) -> &'static [u8] {
    match shape {
        Shape::Coin => &[1, 2],
        Shape::D3 => &[1, 2, 3],
        Shape::D4 => &[1, 2, 3, 4],
        // A western die: 1, 2 and 3 run counter-clockwise round their corner.
        Shape::D6 => &[1, 2, 3, 4, 5, 6],
        Shape::D8 => &[2, 6, 5, 1, 8, 4, 3, 7],
        Shape::D10 => &[3, 9, 6, 1, 7, 8, 2, 5, 10, 4],
        Shape::D12 => &[2, 10, 5, 1, 4, 6, 12, 9, 7, 11, 3, 8],
        Shape::D20 => &[
            6, 5, 11, 9, 13, 4, 14, 3, 2, 1, 7, 17, 18, 19, 20, 16, 15, 10, 12, 8,
        ],
    }
}

impl Marks {
    /// The mark that says `result` on `shape`, counted from 1.
    #[must_use]
    pub fn of(self, shape: Shape, result: u8) -> Option<Mark> {
        // A 6 and a 9 are told apart where a die has both.
        let figure = |n: u8, both: bool| {
            if both && matches!(n, 6 | 9) {
                Mark::Underlined(n)
            } else {
                Mark::Number(n)
            }
        };
        match self {
            Self::Numbers => Some(figure(result, shape.sides() >= 9)),
            Self::Units => Some(figure(result - 1, true)),
            Self::Tens => Some(Mark::Tens(result - 1)),
            Self::Flip => Some(if result == 1 { Mark::Won } else { Mark::Lost }),
            Self::Upkeep => Some(Mark::Upkeep(result - 1)),
            Self::Planar => match result {
                1 => Some(Mark::Planeswalk),
                6 => Some(Mark::Chaos),
                _ => None,
            },
            Self::Bare => None,
        }
    }

    /// Every mark in its place.
    #[must_use]
    pub fn decals(self, solid: &Solid) -> Vec<Decal> {
        if self == Self::Upkeep {
            return upkeep();
        }
        places(solid)
            .into_iter()
            .filter_map(|(result, place)| {
                self.of(solid.shape, result)
                    .map(|mark| Decal { mark, ..place })
            })
            .collect()
    }

    /// The rotation that shows `result` to the reader at +Z looking down on
    /// the felt: its face on top, or its corner or ridge for a d4 or a d3,
    /// the mark upright.
    #[must_use]
    pub fn shown(self, solid: &Solid, result: u8) -> Quat {
        let place = if self == Self::Upkeep {
            upkeep().into_iter().nth(usize::from(result - 1))
        } else {
            places(solid)
                .into_iter()
                .find_map(|(of, place)| (of == result).then_some(place))
        };
        let Some(place) = place else {
            return Quat::IDENTITY;
        };
        let right = place.right(solid);
        let top = match solid.shape {
            // The corner a mark stands at, over the middle.
            Shape::D4 => solid.faces[usize::from(place.face)]
                .corners
                .iter()
                .map(|&c| solid.corner(c))
                .max_by(|a, b| a.dot(place.up).total_cmp(&b.dot(place.up)))
                .unwrap_or(Vec3::Y)
                .normalize(),
            // Away from the side it lies on: between the two that meet in
            // the ridge.
            Shape::D3 => {
                let normal = solid.faces[usize::from(place.face)].normal;
                (normal * 0.5 + place.up * 0.75_f32.sqrt()).normalize()
            }
            _ => solid.faces[usize::from(place.face)].normal,
        };
        let turned = Mat3::from_cols(right, top, right.cross(top));
        Quat::from_mat3(&turned.transpose()).normalize()
    }
}

/// Where a figure stands for every result of `solid`. A result a d4 or a d3
/// shows on several faces comes once for each.
fn places(solid: &Solid) -> Vec<(u8, Decal)> {
    let mut found = Vec::new();
    let number = numbering(solid.shape);
    let sides = usize::from(solid.shape.sides());
    let lie = &solid.faces[..sides];
    // How large a figure's square is against the circle that fits a face.
    let fill = match solid.shape {
        Shape::Coin => 1.50,
        Shape::D3 | Shape::D4 => 1.0,
        Shape::D6 => 1.62,
        Shape::D8 => 1.92,
        Shape::D10 => 1.86,
        Shape::D12 => 1.70,
        Shape::D20 => 2.16,
    };
    for (index, face) in lie.iter().enumerate() {
        let middle = face.normal * face.offset;
        let corners: Vec<Vec3> = face.corners.iter().map(|&c| solid.corner(c)).collect();
        let decal = |at: Vec3, up: Vec3, width: f32| Decal {
            face: index as u8,
            at,
            up: (up - face.normal * up.dot(face.normal)).normalize(),
            width,
            mark: Mark::Number(0),
        };
        let inside = |at: Vec3| {
            (0..corners.len())
                .map(|k| {
                    let (a, b) = (corners[k], corners[(k + 1) % corners.len()]);
                    (at - a).cross((b - a).normalize()).length()
                })
                .fold(f32::INFINITY, f32::min)
        };
        match solid.shape {
            Shape::D4 => {
                for (k, &corner) in face.corners.iter().enumerate() {
                    let out = corners[k] - middle;
                    found.push((
                        number[usize::from(corner)],
                        decal(middle + out * 0.44, out, inside(middle) * 0.98),
                    ));
                }
            }
            Shape::D3 => {
                // Its two long edges are the ridges with the neighbours on
                // either side; a ridge is numbered by the side across.
                for (other, across) in lie.iter().enumerate() {
                    if other == index {
                        continue;
                    }
                    let third = 3 - index - other;
                    let up = across.normal - face.normal * across.normal.dot(face.normal);
                    let half = face.offset * 3.0_f32.sqrt();
                    let width = half * 0.86;
                    found.push((
                        number[third],
                        decal(middle + up.normalize() * half * 0.47, up, width),
                    ));
                }
            }
            Shape::D10 => {
                // The kite's one sharp corner lies on the axis. Its figure
                // stands where the kite is widest.
                let pole = corners
                    .iter()
                    .copied()
                    .max_by(|a, b| a.y.abs().total_cmp(&b.y.abs()))
                    .unwrap_or(Vec3::Y);
                let at = middle + (solid.centre(index) - middle) * 0.35;
                found.push((number[index], decal(at, pole - middle, inside(at) * fill)));
            }
            Shape::D6 => {
                let up = if face.normal.y.abs() > 0.5 {
                    Vec3::NEG_Z
                } else {
                    Vec3::Y
                };
                found.push((number[index], decal(middle, up, inside(middle) * fill)));
            }
            Shape::Coin => {
                // Turned over about its left and right, as a hand turns it,
                // the other side is upright too.
                let up = Vec3::NEG_Z * face.normal.y;
                found.push((number[index], decal(middle, up, fill)));
            }
            Shape::D8 | Shape::D12 | Shape::D20 => {
                let highest = corners
                    .iter()
                    .copied()
                    .max_by(|a, b| {
                        let high = |c: Vec3| c.y * 4.0 + c.x * 2.0 + c.z;
                        high(*a).total_cmp(&high(*b))
                    })
                    .unwrap_or(Vec3::Y);
                // A figure sits a little below the middle of a triangle
                // that points up, where it is wider.
                let low = if corners.len() == 3 { 0.06 } else { 0.0 };
                let up = highest - middle;
                found.push((
                    number[index],
                    decal(middle - up * low, up, inside(middle) * fill),
                ));
            }
        }
    }
    found
}

/// The upkeep dice's eight, exactly where they were printed.
fn upkeep() -> Vec<Decal> {
    let core = 1.0 - UPKEEP_ROUNDING;
    let edge = (core + UPKEEP_ROUNDING * 3.0_f32.sqrt()) * std::f32::consts::SQRT_2;
    let solid = Solid::new(Shape::D8);
    UPKEEP
        .iter()
        .zip(UPKEEP_PRINT)
        .enumerate()
        .map(|(index, (&[tip, b, c], [x, y, size]))| {
            let normal = (tip + b + c).normalize();
            let inverted = index < 2;
            let up = (tip - (b + c) * 0.5).normalize() * if inverted { -1.0 } else { 1.0 };
            let right = up.cross(normal);
            // From the box's corner to the middle of the triangle.
            let height = 3.0_f32.sqrt() / 6.0;
            let middle = if inverted { height } else { 2.0 * height };
            let face = solid
                .faces
                .iter()
                .position(|f| f.normal.dot(normal) > 0.999)
                .unwrap_or_default();
            Decal {
                face: face as u8,
                at: normal * solid.faces[face].offset
                    + (right * (x - 0.5) - up * (y - middle)) * edge,
                up,
                width: size * edge,
                mark: Mark::Upkeep(index as u8),
            }
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    const NUMBERED: [Shape; 7] = [
        Shape::D3,
        Shape::D4,
        Shape::D6,
        Shape::D8,
        Shape::D10,
        Shape::D12,
        Shape::D20,
    ];

    #[test]
    fn every_shape_carries_each_of_its_numbers_once() {
        for shape in NUMBERED {
            let mut all = numbering(shape).to_vec();
            all.sort_unstable();
            assert_eq!(all, (1..=shape.sides()).collect::<Vec<_>>(), "{shape:?}");
            assert_eq!(numbering(shape).len(), usize::from(shape.sides()));
        }
    }

    #[test]
    fn opposite_faces_add_up_and_no_corner_is_loaded_with_high_numbers() {
        // The farthest a corner's sum lies from the mean, by shape: what is
        // possible with opposite faces that add up.
        for (shape, most) in [
            (Shape::D6, 4.5),
            (Shape::D8, 4.0),
            (Shape::D10, 2.5),
            (Shape::D12, 3.5),
            (Shape::D20, 0.5),
        ] {
            let solid = Solid::new(shape);
            let number = numbering(shape);
            let sides = f32::from(shape.sides());
            for (index, face) in solid.faces.iter().enumerate() {
                let across = solid
                    .faces
                    .iter()
                    .position(|other| other.normal.dot(face.normal) < -0.999)
                    .expect("a face across");
                assert_eq!(number[index] + number[across], shape.sides() + 1);
            }
            for corner in 0..solid.corners.len() as u8 {
                let round: Vec<f32> = solid
                    .faces
                    .iter()
                    .zip(number)
                    .filter(|(face, _)| face.corners.contains(&corner))
                    .map(|(_, &n)| f32::from(n))
                    .collect();
                let fair = round.len() as f32 * (sides + 1.0) / 2.0;
                let sum: f32 = round.iter().sum();
                assert!((sum - fair).abs() <= most, "{shape:?}: {sum} by {fair}");
            }
        }
    }

    #[test]
    fn a_d6_runs_one_two_three_round_its_corner_like_a_western_die() {
        let solid = Solid::new(Shape::D6);
        let of = |n: u8| {
            let at = numbering(Shape::D6).iter().position(|&m| m == n);
            solid.faces[at.expect("the number")].normal
        };
        assert!(of(1).cross(of(2)).dot(of(3)) > 0.0);
    }

    #[test]
    fn a_shown_result_lies_flat_with_its_mark_on_top_and_upright() {
        let sets = NUMBERED
            .map(|shape| (shape, Marks::Numbers))
            .into_iter()
            .chain([
                (Shape::Coin, Marks::Flip),
                (Shape::D8, Marks::Upkeep),
                (Shape::D10, Marks::Tens),
                (Shape::D10, Marks::Units),
                (Shape::D6, Marks::Planar),
            ]);
        for (shape, marks) in sets {
            let solid = Solid::new(shape);
            for result in 1..=shape.sides() {
                let Some(mark) = marks.of(shape, result) else {
                    continue;
                };
                let turned = marks.shown(&solid, result);
                let lies = &solid.faces[solid.lies_on(turned)];
                assert!(
                    (turned * lies.normal).dot(Vec3::NEG_Y) > 0.99999,
                    "{shape:?}"
                );
                // The marks that say this result, seen from the reader.
                let said: Vec<Decal> = marks
                    .decals(&solid)
                    .into_iter()
                    .filter(|d| d.mark == mark)
                    .collect();
                assert!(!said.is_empty());
                let read = said.iter().any(|decal| {
                    let normal = turned * solid.faces[usize::from(decal.face)].normal;
                    let up = turned * decal.up;
                    let upright = match shape {
                        // Its up is the way to the top corner or ridge.
                        Shape::D3 | Shape::D4 => up.y > 0.5,
                        _ => normal.y > 0.99999 && up.z < -0.99999,
                    };
                    let right = turned * decal.right(&solid);
                    upright && right.x > 0.999
                });
                assert!(read, "{shape:?} {marks:?} {result} cannot be read");
                // And no other result says the same on top.
                let top = solid
                    .faces
                    .iter()
                    .filter(|f| (turned * f.normal).y > 0.999)
                    .count();
                assert_eq!(top, usize::from(!matches!(shape, Shape::D3 | Shape::D4)));
            }
        }
    }

    #[test]
    fn six_and_nine_are_told_apart_only_where_a_die_has_both() {
        assert_eq!(Marks::Numbers.of(Shape::D6, 6), Some(Mark::Number(6)));
        assert_eq!(Marks::Numbers.of(Shape::D8, 6), Some(Mark::Number(6)));
        assert_eq!(Marks::Numbers.of(Shape::D20, 6), Some(Mark::Underlined(6)));
        assert_eq!(Marks::Numbers.of(Shape::D20, 9), Some(Mark::Underlined(9)));
        assert_eq!(Marks::Numbers.of(Shape::D20, 16), Some(Mark::Number(16)));
        assert_eq!(Marks::Units.of(Shape::D10, 7), Some(Mark::Underlined(6)));
        assert_eq!(Marks::Units.of(Shape::D10, 1), Some(Mark::Number(0)));
        assert_eq!(Marks::Tens.of(Shape::D10, 10), Some(Mark::Tens(9)));
    }
}
