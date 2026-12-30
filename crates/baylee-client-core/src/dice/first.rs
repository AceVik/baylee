//! Who goes first, as a roll everybody can see.
//!
//! The engine picks the starting player with its own seeded numbers and says
//! no more than who it is. What the table shows is worked out here from two
//! things every client has: the game's public number and who begins. Each
//! side rolls a d20, the highest begins, and a tie for the highest is rolled
//! again. Sets are drawn until one ends as the engine decided, so what is
//! seen is a fair roll among all that could have ended this way, and every
//! client, watcher and replay sees the same one.

use baylee_core::ids::PlayerId;
use baylee_view::GameStatic;

/// The die that is rolled for it.
pub const SIDES: u8 = 20;

/// A tie may be rolled again this often. A longer one is possible and only
/// tries everybody's patience: such a set is drawn anew.
pub const ROUNDS_CAP: usize = 3;

/// Whole numbers out of a seed, the same on every machine (`SplitMix64`).
struct Numbers(u64);

impl Numbers {
    fn draw(&mut self) -> u64 {
        self.0 = self.0.wrapping_add(0x9e37_79b9_7f4a_7c15);
        let mut z = self.0;
        z = (z ^ (z >> 30)).wrapping_mul(0xbf58_476d_1ce4_e5b9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94d0_49bb_1331_11eb);
        z ^ (z >> 31)
    }

    /// One die: what is over the last whole twenty is thrown away, so no
    /// face comes up more often than another.
    fn die(&mut self) -> u8 {
        let sides = u64::from(SIDES);
        loop {
            let drawn = self.draw();
            if drawn < u64::MAX - u64::MAX % sides {
                return (drawn % sides) as u8 + 1;
            }
        }
    }
}

/// One round: who rolls, by their place among the sides, and what.
pub type Round = Vec<(usize, u8)>;

/// Rolls among `sides` until one alone is highest. `None` where that takes
/// more than [`ROUNDS_CAP`] rounds.
fn drawn(numbers: &mut Numbers, sides: usize) -> Option<(Vec<Round>, usize)> {
    let mut rounds: Vec<Round> = Vec::new();
    let mut rolling: Vec<usize> = (0..sides).collect();
    while rounds.len() < ROUNDS_CAP {
        let round: Round = rolling.iter().map(|side| (*side, numbers.die())).collect();
        let highest = round.iter().map(|(_, n)| *n).max()?;
        rolling = round
            .iter()
            .filter(|(_, n)| *n == highest)
            .map(|(side, _)| *side)
            .collect();
        rounds.push(round);
        if let [winner] = rolling[..] {
            return Some((rounds, winner));
        }
    }
    None
}

/// The rounds in which the side `begins` of `sides` wins the first turn.
/// Empty where there is nothing to roll for.
#[must_use]
pub fn rounds(seed: u64, sides: usize, begins: usize) -> Vec<Round> {
    if sides < 2 || begins >= sides {
        return Vec::new();
    }
    let mut numbers = Numbers(seed);
    loop {
        // One set in `sides` ends so, whatever was drawn before it.
        if let Some((rounds, winner)) = drawn(&mut numbers, sides)
            && winner == begins
        {
            return rounds;
        }
    }
}

/// Who rolls together: the members of each side, in seat order. Teams of one
/// size roll once each; where one is larger, or there are none, every player
/// rolls, since that is how evenly the engine chose.
#[must_use]
pub fn sides(seats: &[(PlayerId, Option<u8>)]) -> Vec<Vec<PlayerId>> {
    let alone = || seats.iter().map(|(player, _)| vec![*player]).collect();
    let mut teams: Vec<(u8, Vec<PlayerId>)> = Vec::new();
    for (player, team) in seats {
        let Some(team) = team else {
            return alone();
        };
        match teams.iter_mut().find(|(held, _)| held == team) {
            Some((_, members)) => members.push(*player),
            None => teams.push((*team, vec![*player])),
        }
    }
    let even = teams.windows(2).all(|two| two[0].1.len() == two[1].1.len());
    if teams.len() < 2 || !even {
        return alone();
    }
    teams.into_iter().map(|(_, members)| members).collect()
}

/// A side of the table in the roll for the first turn.
#[derive(Clone, PartialEq, Eq, Debug)]
pub struct Side {
    /// Who it is: one player, or a team.
    pub players: Vec<PlayerId>,
}

/// The whole roll.
#[derive(Clone, PartialEq, Eq, Debug)]
pub struct FirstRoll {
    /// Everybody who rolls.
    pub sides: Vec<Side>,
    /// Round for round, the first with all of them.
    pub rounds: Vec<Round>,
    /// The side that begins.
    pub begins: usize,
}

/// The roll that made `starting` begin this game, or `None` where nobody had
/// to roll: one side alone, or a player who is not at the table.
#[must_use]
pub fn roll(statics: &GameStatic, starting: PlayerId) -> Option<FirstRoll> {
    let seats: Vec<(PlayerId, Option<u8>)> = statics
        .seats
        .iter()
        .map(|seat| (seat.player, seat.team))
        .collect();
    let sides = sides(&seats);
    let begins = sides.iter().position(|side| side.contains(&starting))?;
    let rounds = rounds(statics.surface_seed(), sides.len(), begins);
    (!rounds.is_empty()).then(|| FirstRoll {
        sides: sides.into_iter().map(|players| Side { players }).collect(),
        rounds,
        begins,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The same on every machine and in every version, or two clients would
    /// tell two stories about one game. Worked out apart from this code.
    #[test]
    fn the_same_game_rolls_the_same_everywhere() {
        let seed = 0xaf63_dc4c_8601_ec8c;
        assert_eq!(rounds(seed, 2, 1), [[(0, 4), (1, 16)]]);
        assert_eq!(rounds(seed, 4, 0), [[(0, 16), (1, 10), (2, 1), (3, 6)]]);
        // A tie, and the two who tied.
        assert_eq!(
            rounds(10, 4, 2),
            [vec![(0, 1), (1, 2), (2, 13), (3, 13)], vec![(2, 5), (3, 3)],]
        );
    }

    #[test]
    fn whoever_begins_has_won_the_last_round_alone() {
        for sides in 2..=8 {
            for begins in 0..sides {
                for seed in 0..400 {
                    let rounds = rounds(seed * 7919, sides, begins);
                    assert!((1..=ROUNDS_CAP).contains(&rounds.len()));
                    let mut rolling: Vec<usize> = (0..sides).collect();
                    for round in &rounds {
                        let who: Vec<usize> = round.iter().map(|(side, _)| *side).collect();
                        assert_eq!(who, rolling, "only a tie for the highest rolls again");
                        assert!(round.iter().all(|(_, n)| (1..=SIDES).contains(n)));
                        let highest = round.iter().map(|(_, n)| *n).max().unwrap();
                        rolling = round
                            .iter()
                            .filter(|(_, n)| *n == highest)
                            .map(|(side, _)| *side)
                            .collect();
                    }
                    assert_eq!(rolling, [begins]);
                }
            }
        }
    }

    #[test]
    fn a_tie_is_rolled_again_as_often_as_with_real_dice() {
        // Two d20 tie one time in twenty.
        let tied = (0..20_000)
            .filter(|seed| rounds(seed * 104_729, 2, (seed % 2) as usize).len() > 1)
            .count();
        assert!((800..1200).contains(&tied), "{tied} of 20000");
    }

    /// With the starting player as evenly chosen as the engine chooses them,
    /// everybody's first die is a fair one.
    #[test]
    fn every_face_comes_up_as_often_as_another() {
        let mut faces = [[0_u32; SIDES as usize]; 4];
        for seed in 0..40_000_u64 {
            let rolled = rounds(
                seed.wrapping_mul(0x5851_f42d_4c95_7f2d),
                4,
                (seed % 4) as usize,
            );
            for (side, n) in &rolled[0] {
                faces[*side][usize::from(*n) - 1] += 1;
            }
        }
        for face in faces.iter().flatten() {
            // 2000 expected, six standard deviations of room.
            assert!((1735..2265).contains(face), "{faces:?}");
        }
    }

    #[test]
    fn teams_of_one_size_roll_once_each() {
        let p = PlayerId::new;
        let seats = |teams: &[Option<u8>]| -> Vec<(PlayerId, Option<u8>)> {
            (0..).map(p).zip(teams.iter().copied()).collect()
        };
        assert_eq!(
            sides(&seats(&[Some(1), Some(2), Some(1), Some(2)])),
            [vec![p(0), p(2)], vec![p(1), p(3)]]
        );
        let each = [vec![p(0)], vec![p(1)], vec![p(2)]];
        assert_eq!(sides(&seats(&[None, None, None])), each);
        assert_eq!(sides(&seats(&[Some(1), Some(1), Some(2)])), each);
        assert_eq!(sides(&seats(&[Some(1), Some(1), Some(1)])), each);
        assert_eq!(sides(&seats(&[Some(1), None, Some(2)])), each);
    }

    #[test]
    fn nobody_rolls_alone_or_for_a_stranger() {
        assert!(rounds(1, 1, 0).is_empty());
        assert!(rounds(1, 0, 0).is_empty());
        assert!(rounds(1, 3, 3).is_empty());
    }
}
