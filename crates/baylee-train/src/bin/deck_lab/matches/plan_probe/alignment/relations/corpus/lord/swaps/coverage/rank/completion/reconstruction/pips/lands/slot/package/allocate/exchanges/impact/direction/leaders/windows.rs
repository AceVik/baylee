//! Keep the earlier and later draw directions separate from static reserve.
//! Each comparison uses its own common denominator, never a cross product.
use super::{BTreeMap, CardIndex, Contrast, Direction, Effect, Ordering, Result, ensure};

pub(super) mod opposition;
mod zones;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) struct Draws {
    pub(super) earlier: Ordering,
    pub(super) later: Ordering,
}

impl Draws {
    pub(super) fn read(before: [(u128, u128); 2], after: [(u128, u128); 2]) -> Result<Self> {
        // The original comparator validates both denominators and hit counts.
        let mut original = Direction::Unchanged;
        original.windows(before, after)?;
        let result = Self {
            earlier: after[0].0.cmp(&before[0].0),
            later: after[1].0.cmp(&before[1].0),
        };
        ensure!(result.folded() == original);
        Ok(result)
    }

    fn folded(self) -> Direction {
        use Ordering::{Equal, Greater, Less};
        match (self.earlier, self.later) {
            (Equal, Equal) => Direction::Unchanged,
            (Greater, Less) | (Less, Greater) => Direction::Tradeoff,
            (Greater, _) | (_, Greater) => Direction::Gain,
            (Less, _) | (_, Less) => Direction::Loss,
        }
    }
}

impl Effect<Draws> {
    fn folded(self) -> Effect {
        match self {
            Self::Measured { reserve, draws } => Effect::Measured {
                reserve,
                draws: draws.folded(),
            },
            Self::StaticOnly(order) => Effect::StaticOnly(order),
            Self::Unconfirmed => Effect::Unconfirmed,
            Self::ZeroValue => Effect::ZeroValue,
            Self::Outside => Effect::Outside,
        }
    }
}

impl Contrast<Draws> {
    pub(super) fn folded(self) -> Contrast {
        let zone = |rows: BTreeMap<CardIndex, Effect<Draws>>| {
            rows.into_iter()
                .map(|(id, effect)| (id, effect.folded()))
                .collect()
        };
        Contrast {
            main: zone(self.main),
            command: zone(self.command),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::super::{Counts, Coverage, Rule, assess, compare_windows, leaders, sampled};
    use super::*;
    use Ordering::{Equal, Greater, Less};
    use baylee_core::generated::index::{
        GENERAL_KUDRO_OF_DRANNITH as KUDRO, SWAMP, SWORDS_TO_PLOWSHARES as WHITE, WASTES,
    };

    #[test]
    fn all_window_and_reserve_combinations_at_the_integer_limit() -> Result<()> {
        let max = u128::MAX;
        let before = [(max - 1, max), (max - 2, max - 1)];
        for (i, earlier) in [Less, Equal, Greater].into_iter().enumerate() {
            for (j, later) in [Less, Equal, Greater].into_iter().enumerate() {
                let after = [(max - 2 + i as u128, max), (max - 3 + j as u128, max - 1)];
                let mut expected = Direction::Unchanged;
                expected.windows(before, after)?;
                for (n, reserve) in [Less, Equal, Greater].into_iter().enumerate() {
                    let row = sampled(Coverage::Reserve(1), Coverage::Reserve(n), before, after)?;
                    assert_eq!(
                        row,
                        Effect::Measured {
                            reserve,
                            draws: Draws { earlier, later }
                        }
                    );
                    assert_eq!(
                        row.folded(),
                        Effect::Measured {
                            reserve,
                            draws: expected
                        }
                    );
                }
            }
        }
        for invalid in [
            [(0, 0), before[1]],
            [before[0], (max, max - 1)],
            [before[0], (max - 2, max)],
        ] {
            assert!(Draws::read(before, invalid).is_err());
            assert!(Draws::read(invalid, before).is_err());
        }
        Ok(())
    }

    #[test]
    fn no_evidence_does_not_turn_into_two_tied_windows() -> Result<()> {
        let empty = [(0, 7), (0, 11)];
        let row = sampled(Coverage::Unknown, Coverage::Unknown, empty, empty)?;
        assert_eq!(row, Effect::Unconfirmed);
        assert_eq!(row.folded(), Effect::Unconfirmed);
        for order in [None, Some(Equal), Some(Less), Some(Greater)] {
            let static_only: Effect<Draws> = Effect::StaticOnly(order);
            assert_eq!(static_only.folded(), Effect::StaticOnly(order));
        }
        assert!(sampled(Coverage::Reserve(0), Coverage::Unknown, empty, empty).is_err());
        Ok(())
    }

    #[test]
    fn opposite_zones_keep_both_windows_per_exchange() -> Result<()> {
        let rest = Counts::from([(WHITE, 1), (WASTES, 96)]);
        let report = assess(&rest, 2, "commander", &[KUDRO], Rule::Even)?.unwrap();
        let before = leaders(&rest, report.fill, &[KUDRO])?;
        assert_eq!(report.alternatives.len(), 2);
        for alt in &report.alternatives {
            let row = compare_windows(&rest, 2, &[KUDRO], &report, alt, &before)?;
            let movement = |order| Effect::Measured {
                reserve: order,
                draws: Draws {
                    earlier: order,
                    later: order,
                },
            };
            let white = if alt.exchange.removed == SWAMP {
                Greater
            } else {
                Less
            };
            assert_eq!(row.main[&WHITE], movement(white));
            assert_eq!(row.command[&KUDRO], movement(Less));
            assert_eq!(row.main[&WASTES], Effect::Outside);
        }
        Ok(())
    }
}
