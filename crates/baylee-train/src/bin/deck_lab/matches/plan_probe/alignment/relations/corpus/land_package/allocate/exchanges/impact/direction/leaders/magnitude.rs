//! Exact change in the share of draws covering a printed cost. Keep
//! the original sample space for each window. No scoring or threshold.
use super::{Coverage, Effect, Ordering, Result, sampled};

mod extended;
mod extrema;

pub(super) use extrema::comparison::{
    Relation,
    proposal::{Classified, Exchange, Group, Proposal, describe, describe_extended},
};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct Delta {
    direction: Ordering,
    changed_hits: u128,
    possible: u128,
}

#[derive(Debug, PartialEq, Eq)]
struct Changes {
    earlier: Delta,
    later: Delta,
}

fn exact(
    before: Coverage,
    after: Coverage,
    first: [(u128, u128); 2],
    second: [(u128, u128); 2],
) -> Result<Effect<Changes>> {
    // sampled checks equal, positive denominators, hit counts, coverage
    // and both signs. Signed integer conversion would lose the upper half
    // of u128. Use the sign separately, including for a one-hit change.
    match sampled(before, after, first, second)? {
        Effect::Unconfirmed => Ok(Effect::Unconfirmed),
        Effect::Measured { reserve, draws } => {
            let delta = |i: usize, direction| Delta {
                direction,
                changed_hits: second[i].0.abs_diff(first[i].0),
                possible: first[i].1,
            };
            Ok(Effect::Measured {
                reserve,
                draws: Changes {
                    earlier: delta(0, draws.earlier),
                    later: delta(1, draws.later),
                },
            })
        }
        _ => anyhow::bail!("unexpected cost class for sampled payment"),
    }
}

#[cfg(test)]
mod tests {
    use super::super::super::super::{DrawList, capacities};
    use super::super::{Counts, Rule, Window, assess, compare_using, leader_effect, leaders};
    use super::*;
    use Coverage::{Reserve, Unknown};
    use Ordering::{Equal, Greater, Less};
    use baylee_core::generated::index::{
        GENERAL_KUDRO_OF_DRANNITH as KUDRO, ISAMARU_HOUND_OF_KONDA as DOG, SWAMP,
        SWORDS_TO_PLOWSHARES as WHITE, WASTES,
    };

    #[test]
    fn no_evidence_tie_one_hit_and_full_range_are_distinct() -> Result<()> {
        let max = u128::MAX;
        let empty = [(0, max); 2];
        let full = [(max, max); 2];
        let one = [(max - 1, max), (max, max)];
        assert_eq!(exact(Unknown, Unknown, empty, empty)?, Effect::Unconfirmed);
        for (a, b, order) in [(one, full, Greater), (full, one, Less)] {
            let Effect::Measured { draws, .. } = exact(Reserve(1), Reserve(1), a, b)? else {
                anyhow::bail!("missing one-hit observation")
            };
            assert_eq!(
                draws.earlier,
                Delta {
                    direction: order,
                    changed_hits: 1,
                    possible: max
                }
            );
            assert_eq!(
                draws.later,
                Delta {
                    direction: Equal,
                    changed_hits: 0,
                    possible: max
                }
            );
        }
        let Effect::Measured { draws, .. } = exact(Reserve(0), Unknown, full, empty)? else {
            anyhow::bail!("missing full-range change")
        };
        assert_eq!(
            draws.earlier,
            Delta {
                direction: Less,
                changed_hits: max,
                possible: max
            }
        );
        assert!(exact(Reserve(0), Reserve(0), full, [(1, 1); 2]).is_err());
        Ok(())
    }

    // Exhaust physical subsets. Position zero is the first Plains and
    // position one is the Island being replaced by another Plains.
    fn extra_hits(population: u32, take: u32, direction: Ordering) -> Delta {
        let mut delta = Delta {
            direction,
            changed_hits: 0,
            possible: 0,
        };
        for mask in 0..(1u32 << population) {
            if mask.count_ones() == take {
                delta.possible += 1;
                delta.changed_hits += u128::from(mask & 3 == 2);
            }
        }
        delta
    }

    #[test]
    fn both_zones_match_exhaustive_subsets_in_both_directions() -> Result<()> {
        // Twelve cards, one white spell held out only for its own windows.
        // This is a cost probe, independent of deck registration rules.
        let rest = Counts::from([(WHITE, 1), (WASTES, 9)]);
        let main = |fill| -> Result<_> {
            let base = capacities(&rest, fill)?;
            let (_, rows) = DrawList::with_windows(&rest, fill, &base)?;
            let Window::Fixed { counts, .. } = rows[&WHITE] else {
                anyhow::bail!("missing white payment")
            };
            Ok((base[&WHITE], counts))
        };
        let start = [1, 1, 0, 0, 0];
        let finish = [2, 0, 0, 0, 0];
        for (a, b, direction) in [(start, finish, Greater), (finish, start, Less)] {
            let (x, first) = main(a)?;
            let (y, second) = main(b)?;
            let before = leaders(&rest, a, &[DOG])?;
            let after = leaders(&rest, b, &[DOG])?;
            let expected = |n, k| Effect::Measured {
                reserve: direction,
                draws: Changes {
                    earlier: extra_hits(n, k, direction),
                    later: extra_hits(n, k + 1, direction),
                },
            };
            assert_eq!(exact(x, y, first, second)?, expected(11, 6));
            assert_eq!(
                leader_effect(before[&DOG], after[&DOG], exact)?,
                expected(12, 7)
            );
        }
        Ok(())
    }

    #[test]
    fn one_legal_exchange_keeps_opposite_effects_per_identity() -> Result<()> {
        let rest = Counts::from([(WHITE, 1), (WASTES, 96)]);
        let report = assess(&rest, 2, "commander", &[KUDRO], Rule::Even)?.unwrap();
        let alt = report
            .alternatives
            .iter()
            .find(|alt| alt.exchange.removed == SWAMP)
            .unwrap();
        let before = leaders(&rest, report.fill, &[KUDRO])?;
        let row = compare_using(&rest, 2, &[KUDRO], &report, alt, &before, exact)?;
        assert_eq!(row.main[&WASTES], Effect::Outside);
        for (effect, sign) in [(&row.main[&WHITE], Greater), (&row.command[&KUDRO], Less)] {
            let Effect::Measured { draws, .. } = effect else {
                anyhow::bail!("missing exchange windows")
            };
            for delta in [draws.earlier, draws.later] {
                assert_eq!(delta.direction, sign);
                assert!((1..=delta.possible).contains(&delta.changed_hits));
            }
        }
        Ok(())
    }
}
