//! From what was thrown to the dice that show it: which bodies, what each
//! ends on, and in what the thrower's are made.

use baylee_client_core::{
    dice::{PlanarFace, What},
    prefs::{CoinMaterial, DiceMaterial, DicePrefs},
};
use baylee_dice::{Look, Marks, Shape, look::Paint};

/// One die of a throw, before it is made.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(super) struct Part {
    pub shape: Shape,
    pub marks: Marks,
    /// What it ends on, counted from 1.
    pub result: u8,
}

/// The bodies for `what`, at most `most` of them.
///
/// A d100 is two d10, tens and units. A die nobody makes falls as an
/// icosahedron without figures, and its number is written under it.
pub(super) fn parts(what: &What, most: usize) -> Vec<Part> {
    match what {
        What::Dice(dice) if dice.sides == 100 => dice
            .results
            .iter()
            .take((most / 2).max(1))
            .flat_map(|result| {
                let of = |marks, digit: u32| Part {
                    shape: Shape::D10,
                    marks,
                    result: digit as u8 + 1,
                };
                [
                    of(Marks::Tens, result % 100 / 10),
                    of(Marks::Units, result % 10),
                ]
            })
            .collect(),
        What::Dice(dice) => {
            let made = Shape::of_sides(dice.sides).filter(|_| {
                let fits = |result: &u32| (1..=dice.sides).contains(result);
                dice.results.iter().all(fits)
            });
            let of = |result: &u32| {
                made.map_or(
                    Part {
                        shape: Shape::D20,
                        marks: Marks::Bare,
                        result: 1,
                    },
                    |shape| Part {
                        shape,
                        marks: Marks::Numbers,
                        result: *result as u8,
                    },
                )
            };
            dice.results.iter().take(most).map(of).collect()
        }
        What::Coins(coins) => coins
            .won
            .iter()
            .take(most)
            .map(|won| Part {
                shape: Shape::Coin,
                marks: Marks::Flip,
                result: if *won { 1 } else { 2 },
            })
            .collect(),
        What::Planar(face) => vec![Part {
            shape: Shape::D6,
            marks: Marks::Planar,
            result: match face {
                PlanarFace::Planeswalk => 1,
                PlanarFace::Blank => 3,
                PlanarFace::Chaos => 6,
            },
        }],
    }
}

/// How many of a throw's dice are not among `parts`.
pub(super) fn left_out(what: &What, parts: usize) -> u32 {
    let (count, each) = match what {
        What::Dice(dice) if dice.sides == 100 => (dice.count, 2),
        What::Dice(dice) => (dice.count, 1),
        What::Coins(coins) => (coins.count, 1),
        What::Planar(_) => (1, 1),
    };
    count.saturating_sub((parts / each) as u32)
}

const fn look(material: DiceMaterial) -> Look {
    match material {
        DiceMaterial::Rock => Look::Rock,
        DiceMaterial::Sapphire => Look::Sapphire,
        DiceMaterial::Emerald => Look::Emerald,
        DiceMaterial::Ruby => Look::Ruby,
        DiceMaterial::Amethyst => Look::Amethyst,
        DiceMaterial::Topaz => Look::Topaz,
        DiceMaterial::Smoke => Look::Smoke,
        DiceMaterial::Rainbow => Look::Rainbow,
        DiceMaterial::Ivory => Look::Ivory,
        DiceMaterial::Onyx => Look::Onyx,
    }
}

/// What the reader's own dice are made of.
pub(super) fn own(prefs: DicePrefs, coin: bool) -> Paint {
    match prefs.coin {
        CoinMaterial::Gold if coin => Look::Gold,
        CoinMaterial::Silver if coin => Look::Silver,
        CoinMaterial::Copper if coin => Look::Copper,
        _ => look(prefs.material),
    }
    .paint()
}

/// What another seat's are made of: crystal in the seat's colour, and a coin
/// of gold, which looks like nobody's in particular.
pub(super) fn theirs(seat: [f32; 3], coin: bool) -> Paint {
    if coin {
        Look::Gold.paint()
    } else {
        Paint::seat(seat)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use baylee_client_core::dice::{Coins, Dice};

    fn dice(sides: u32, results: &[u32]) -> What {
        What::Dice(Dice {
            sides,
            results: results.to_vec(),
            count: results.len() as u32,
            sum: results.iter().copied().map(u64::from).sum(),
        })
    }

    #[test]
    fn every_die_that_is_made_shows_its_own_number() {
        for sides in [3, 4, 6, 8, 10, 12, 20] {
            for result in 1..=sides {
                let parts = parts(&dice(sides, &[result]), 10);
                assert_eq!(parts.len(), 1);
                assert_eq!(u32::from(parts[0].shape.sides()), sides);
                assert_eq!(u32::from(parts[0].result), result);
                assert_eq!(parts[0].marks, Marks::Numbers);
            }
        }
    }

    #[test]
    fn a_hundred_is_two_noughts() {
        let two = |n: u32| {
            let parts = parts(&dice(100, &[n]), 10);
            assert_eq!(
                (parts[0].marks, parts[1].marks),
                (Marks::Tens, Marks::Units)
            );
            (parts[0].result - 1, parts[1].result - 1)
        };
        assert_eq!(two(100), (0, 0));
        assert_eq!(two(7), (0, 7));
        assert_eq!(two(90), (9, 0));
        assert_eq!(two(58), (5, 8));
        // Never half a pair, however little room there is.
        assert_eq!(parts(&dice(100, &[1, 2, 3, 4]), 6).len(), 6);
        assert_eq!(parts(&dice(100, &[1, 2, 3, 4]), 1).len(), 2);
    }

    #[test]
    fn a_die_nobody_makes_carries_no_figure_that_could_be_wrong() {
        for (sides, result) in [(1, 1), (7, 5), (30, 28), (1_000_000, 999_999)] {
            let parts = parts(&dice(sides, &[result]), 10);
            assert_eq!((parts[0].shape, parts[0].marks), (Shape::D20, Marks::Bare));
        }
        // Nor does a number the die does not have.
        let odd = parts(&dice(6, &[0]), 10);
        assert_eq!(odd[0].marks, Marks::Bare);
    }

    #[test]
    fn what_does_not_fit_is_counted() {
        let many = What::Coins(Coins::new(true, 37));
        let shown = parts(&many, 10);
        assert_eq!((shown.len(), left_out(&many, shown.len())), (10, 27));
        let hundreds = What::Dice(Dice::new(100, 5, 8));
        let shown = parts(&hundreds, 10);
        assert_eq!((shown.len(), left_out(&hundreds, shown.len())), (10, 3));
        let one = What::Planar(PlanarFace::Chaos);
        assert_eq!(left_out(&one, parts(&one, 10).len()), 0);
    }

    #[test]
    fn the_planar_die_shows_the_face_it_was_given() {
        let mark = |face| {
            let part = parts(&What::Planar(face), 10)[0];
            part.marks.of(part.shape, part.result)
        };
        use baylee_dice::marks::Mark;
        assert_eq!(mark(PlanarFace::Blank), None);
        assert_eq!(mark(PlanarFace::Chaos), Some(Mark::Chaos));
        assert_eq!(mark(PlanarFace::Planeswalk), Some(Mark::Planeswalk));
    }

    #[test]
    fn the_coin_is_its_own_choice() {
        let mut prefs = DicePrefs {
            material: DiceMaterial::Ruby,
            ..DicePrefs::default()
        };
        assert_eq!(own(prefs, false), Look::Ruby.paint());
        assert_eq!(own(prefs, true), Look::Gold.paint());
        prefs.coin = CoinMaterial::Dice;
        assert_eq!(own(prefs, true), Look::Ruby.paint());
    }
}
