//! Many dice thrown together: which of them are shown, and where each comes
//! to lie.

use glam::Vec2;

/// The most dice one throw shows. More would be a heap nobody can count.
pub const MOST: usize = 10;

/// The most on a small screen.
pub const MOST_SMALL: usize = 6;

/// How far apart the middles of two resting dice lie, in radii. Their ways
/// there may lean towards each other by what is left over.
pub const APART: f32 = 2.62;

/// A throw as it is shown.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Shown<'a> {
    /// The dice on the table.
    pub dice: &'a [u8],
    /// How many more there were.
    pub more: usize,
    /// All of them together, the ones that are not shown too.
    pub sum: u32,
}

/// At most `most` of the results, and the sum of all.
#[must_use]
pub fn shown(results: &[u8], most: usize) -> Shown<'_> {
    let dice = &results[..results.len().min(most)];
    Shown {
        dice,
        more: results.len() - dice.len(),
        sum: results.iter().copied().map(u32::from).sum(),
    }
}

/// How many dice lie in each row, the back row first.
#[must_use]
pub const fn rows(count: usize) -> [usize; 2] {
    if count <= 3 {
        [0, count]
    } else {
        [count / 2, count - count / 2]
    }
}

/// Where each die comes to rest, in radii round the middle of the throw: X
/// to the right, Y away from the thrower. One row up to three, two from
/// four, the back one set between the dice of the front one.
#[must_use]
pub fn places(count: usize) -> Vec<Vec2> {
    let rows = rows(count);
    let mut places = Vec::with_capacity(count);
    for (row, wide) in rows.into_iter().enumerate() {
        let y = match (rows[0], row) {
            (0, _) => 0.0,
            (_, 0) => 0.5,
            _ => -0.5,
        };
        // Two rows of one length lie half a step aside from each other.
        let aside = if rows[0] == rows[1] {
            0.25 - 0.5 * row as f32
        } else {
            0.0
        };
        for k in 0..wide {
            let x = k as f32 - (wide as f32 - 1.0) * 0.5 + aside;
            places.push(Vec2::new(x, y) * APART);
        }
    }
    places
}

/// The half width and half depth of a resting throw, in radii.
#[must_use]
pub fn extent(count: usize) -> Vec2 {
    places(count)
        .into_iter()
        .fold(Vec2::ZERO, |most, at| most.max(at.abs()))
        + 1.0
}

/// How much later than the first die the die numbered `index` hits: near
/// enough to be one throw, far enough to be heard as several.
#[must_use]
pub fn late(index: usize) -> f32 {
    // Not in the order they lie in, which would sound like a zip.
    (index * 5 % 11) as f32 * 0.0145
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{
        Marks, Shape, Solid,
        throw::{Ask, Body, Path},
    };
    use glam::{Quat, Vec3};

    #[test]
    fn dice_past_the_most_are_a_sum() {
        let all = [6_u8; 40];
        let shown = shown(&all, MOST);
        assert_eq!((shown.dice.len(), shown.more, shown.sum), (10, 30, 240));
        assert_eq!(super::shown(&[3, 4], MOST).more, 0);
        assert_eq!(super::shown(&[], MOST).sum, 0);
    }

    #[test]
    fn every_die_has_its_own_place_round_the_middle() {
        for count in 1..=MOST {
            let places = places(count);
            assert_eq!(places.len(), count);
            for (k, a) in places.iter().enumerate() {
                for b in &places[k + 1..] {
                    assert!(a.distance(*b) >= APART - 1e-4, "{count}");
                }
                assert!(a.abs().cmplt(extent(count)).all());
            }
            let middle = places.iter().sum::<Vec2>() / count as f32;
            assert!(middle.length() < 0.5, "{count}: {middle}");
        }
    }

    #[test]
    fn dice_thrown_together_never_pass_through_each_other() {
        for shape in [Shape::D6, Shape::D8, Shape::D20, Shape::Coin] {
            let body = Body::new(Solid::new(shape), 0.022);
            for count in 2..=MOST {
                let places = places(count);
                for round in 0..5_u32 {
                    let side = if round % 2 == 0 { 1.0 } else { -1.0 };
                    let paths: Vec<Path> = (0..count)
                        .map(|k| {
                            let result = (k as u32 * 7 + round * 3) % u32::from(shape.sides());
                            let marks = if shape == Shape::Coin {
                                Marks::Flip
                            } else {
                                Marks::Numbers
                            };
                            let ask = Ask {
                                target: Quat::from_rotation_y(0.1)
                                    * marks.shown(body.solid(), result as u8 + 1),
                                side,
                                variant: round * 97 + k as u32,
                                late: late(k),
                            };
                            Path::new(&body, &ask)
                        })
                        .collect();
                    let last = paths.iter().map(Path::still).fold(0.0, f32::max);
                    assert!(last < 1.99, "{shape:?} {count} lie after {last}");
                    for frame in 0..=100 {
                        let t = frame as f32 * 0.02;
                        let at: Vec<Vec3> = paths
                            .iter()
                            .zip(&places)
                            .map(|(path, place)| {
                                path.at(&body, t).position + Vec3::new(place.x, 0.0, -place.y)
                            })
                            .collect();
                        for (k, a) in at.iter().enumerate() {
                            for b in &at[k + 1..] {
                                let apart = a.distance(*b);
                                assert!(apart > 1.5, "{shape:?} {count} at {t}: {apart}");
                            }
                        }
                    }
                }
            }
        }
    }
}
