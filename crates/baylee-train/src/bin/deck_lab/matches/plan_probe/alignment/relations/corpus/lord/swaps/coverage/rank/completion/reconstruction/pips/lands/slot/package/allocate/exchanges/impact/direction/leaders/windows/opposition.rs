//! Pairwise disagreements for a single card in one exchange. A tie
//! cannot oppose either sign. Keep both disagreements when one measure
//! goes against the other two.
use super::{Draws, Effect, Ordering};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(in super::super) enum Pair {
    NoConflict,
    GainThenLoss,
    LossThenGain,
}

impl Pair {
    // Positions refer to the order in the field name. Reserve is always
    // the first position for a reserve versus draw comparison.
    fn read(first: Ordering, second: Ordering) -> Self {
        match (first, second) {
            (Ordering::Greater, Ordering::Less) => Self::GainThenLoss,
            (Ordering::Less, Ordering::Greater) => Self::LossThenGain,
            _ => Self::NoConflict,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(in super::super) struct Opposition {
    pub(in super::super) earlier_later: Pair,
    pub(in super::super) reserve_earlier: Pair,
    pub(in super::super) reserve_later: Pair,
}

impl Opposition {
    pub(in super::super) fn any(self) -> bool {
        [self.earlier_later, self.reserve_earlier, self.reserve_later]
            .into_iter()
            .any(|pair| pair != Pair::NoConflict)
    }
}

impl Effect<Draws> {
    /// None leaves the reason in the original card effect. In particular,
    /// even a known static loss provides no evidence about draw direction.
    pub(in super::super) fn opposition(&self) -> Option<Opposition> {
        let Self::Measured { reserve, draws } = *self else {
            return None;
        };
        Some(Opposition {
            earlier_later: Pair::read(draws.earlier, draws.later),
            reserve_earlier: Pair::read(reserve, draws.earlier),
            reserve_later: Pair::read(reserve, draws.later),
        })
    }
}

#[cfg(test)]
mod tests {
    use super::super::super::conflicts::conflicts;
    use super::super::{BTreeMap, Contrast};
    use super::*;
    use Ordering::{Equal, Greater, Less};
    use Pair::{GainThenLoss, LossThenGain, NoConflict};
    use baylee_core::generated::index::{GENERAL_KUDRO_OF_DRANNITH as KUDRO, VINDICATE};

    fn measured(reserve: Ordering, earlier: Ordering, later: Ordering) -> Effect<Draws> {
        Effect::Measured {
            reserve,
            draws: Draws { earlier, later },
        }
    }

    #[test]
    fn all_directions_reconstruct_each_zone_and_reverse_each_pair() {
        let signs = [Less, Equal, Greater];
        let mut frequencies = [0; 3];
        for r in signs {
            for a in signs {
                for b in signs {
                    let row = measured(r, a, b);
                    let p = row.opposition().unwrap();
                    let q = measured(r.reverse(), a.reverse(), b.reverse())
                        .opposition()
                        .unwrap();
                    let mut count = 0;
                    for (left, right, forward, reverse) in [
                        (a, b, p.earlier_later, q.earlier_later),
                        (r, a, p.reserve_earlier, q.reserve_earlier),
                        (r, b, p.reserve_later, q.reserve_later),
                    ] {
                        if left == Equal || left == right || right == Equal {
                            assert_eq!((forward, reverse), (NoConflict, NoConflict));
                        } else {
                            count += 1;
                            let expected = if left == Greater {
                                (GainThenLoss, LossThenGain)
                            } else {
                                (LossThenGain, GainThenLoss)
                            };
                            assert_eq!((forward, reverse), expected);
                        }
                    }
                    frequencies[count] += 1;
                    let old = conflicts(&Contrast {
                        main: BTreeMap::from([(VINDICATE, row.folded())]),
                        command: BTreeMap::from([(KUDRO, measured(r, a, b).folded())]),
                    });
                    assert_eq!(p.any(), old.main.within_card());
                    assert_eq!(p.any(), old.command.within_card());
                }
            }
        }
        assert_eq!(frequencies, [15, 6, 6]);
    }

    #[test]
    fn missing_windows_are_distinct_from_three_observed_ties() {
        for row in [
            Effect::Outside,
            Effect::ZeroValue,
            Effect::Unconfirmed,
            Effect::StaticOnly(None),
            Effect::StaticOnly(Some(Equal)),
            Effect::StaticOnly(Some(Greater)),
            Effect::StaticOnly(Some(Less)),
        ] {
            assert_eq!(row.opposition(), None);
        }
        assert!(!measured(Equal, Equal, Equal).opposition().unwrap().any());
    }
}
