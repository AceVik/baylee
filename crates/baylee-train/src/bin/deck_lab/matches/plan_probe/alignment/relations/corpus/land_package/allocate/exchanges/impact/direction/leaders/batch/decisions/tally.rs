//! Count physical exchanges within one proposal. Reasons overlap, but
//! each rejected exchange has at most one sole reason.
use super::super::super::decision::Reason;
use super::{BTreeSet, CardIndex, Decision, Decisions, Result, ensure};
use std::collections::BTreeMap;

mod paired;

#[derive(Debug, Default, PartialEq, Eq)]
struct Rejections {
    count: usize,
    // Removed and added basic, relative to this proposal only.
    alone: BTreeSet<(CardIndex, CardIndex)>,
}

#[derive(Debug, PartialEq, Eq)]
enum Tally {
    Abstained,
    Forced([u32; 5]),
    Choice {
        original: [u32; 5],
        total: usize,
        candidates: usize,
        rejected: usize,
        by_reason: BTreeMap<Reason, Rejections>,
    },
}

impl Decisions {
    fn tally(&self) -> Result<Tally> {
        let (original, total, rows) = match self {
            Self::Abstained => return Ok(Tally::Abstained),
            Self::Forced(fill) => return Ok(Tally::Forced(*fill)),
            Self::Choice {
                original,
                expected,
                rows,
            } => (*original, *expected, rows),
        };
        // The expected count comes from the independently generated
        // neighborhood, before we applied any decisions.
        ensure!(total > 0 && rows.len() == total);
        let mut seen = BTreeSet::new();
        let mut fills = BTreeSet::new();
        let mut candidates = 0;
        let mut rejected = 0;
        let mut by_reason = BTreeMap::<Reason, Rejections>::new();
        for (swap, decision) in rows {
            let key = (swap.removed, swap.added);
            ensure!(swap.removed != swap.added && seen.insert(key));
            ensure!(swap.fill != original && fills.insert(swap.fill));
            match decision {
                Decision::Candidate => candidates += 1,
                Decision::Abstain(reasons) => {
                    ensure!(!reasons.is_empty());
                    rejected += 1;
                    for &reason in reasons {
                        let hits = by_reason.entry(reason).or_default();
                        hits.count += 1;
                        if reasons.len() == 1 {
                            ensure!(hits.alone.insert(key));
                        }
                    }
                }
            }
        }
        ensure!(candidates + rejected == total);
        ensure!(
            by_reason
                .values()
                .all(|hits| hits.alone.len() <= hits.count && hits.count <= rejected)
        );
        ensure!(
            by_reason
                .values()
                .map(|hits| hits.alone.len())
                .sum::<usize>()
                <= rejected
        );
        Ok(Tally::Choice {
            original,
            total,
            candidates,
            rejected,
            by_reason,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::super::super::super::decision::Zone;
    use super::super::super::batch_windows;
    use super::super::{Counts, Exchange, Rule};
    use super::*;
    use Decision::{Abstain, Candidate};
    use Reason::{NoCommandWindowGain, ReserveLoss, WindowLoss};
    use baylee_core::generated::index::{
        AZORIUS_CHARM, ISLAND, MOUNTAIN, PLAINS, TOLABOW_LOCH_RASCAL, WASTES,
    };

    pub(super) fn mixed() -> Decisions {
        let loss = WindowLoss(Zone::Main);
        Decisions::Choice {
            original: [1, 1, 0, 0, 0],
            expected: 4,
            rows: vec![
                (
                    Exchange {
                        removed: PLAINS,
                        added: ISLAND,
                        fill: [0, 2, 0, 0, 0],
                    },
                    Candidate,
                ),
                (
                    Exchange {
                        removed: PLAINS,
                        added: MOUNTAIN,
                        fill: [0, 1, 0, 1, 0],
                    },
                    Abstain(BTreeSet::from([loss])),
                ),
                (
                    Exchange {
                        removed: ISLAND,
                        added: PLAINS,
                        fill: [2, 0, 0, 0, 0],
                    },
                    Abstain(BTreeSet::from([
                        loss,
                        ReserveLoss(Zone::Main),
                        NoCommandWindowGain,
                    ])),
                ),
                (
                    Exchange {
                        removed: ISLAND,
                        added: MOUNTAIN,
                        fill: [1, 0, 0, 1, 0],
                    },
                    Abstain(BTreeSet::from([NoCommandWindowGain])),
                ),
            ],
        }
    }

    #[test]
    fn keep_sole_vetoes_apart_from_overlap_in_a_mixed_list() -> Result<()> {
        let mut input = mixed();
        let tally = input.tally()?;
        if let Decisions::Choice { rows, .. } = &mut input {
            rows.reverse();
        }
        assert_eq!(input.tally()?, tally);
        let Tally::Choice {
            original,
            total,
            candidates,
            rejected,
            by_reason,
        } = tally
        else {
            anyhow::bail!("missing choice")
        };
        assert_eq!(original, [1, 1, 0, 0, 0]);
        assert_eq!((total, candidates, rejected), (4, 1, 3));
        assert_eq!(by_reason.len(), 3);
        let main = &by_reason[&WindowLoss(Zone::Main)];
        assert_eq!(main.count, 2);
        assert_eq!(main.alone, BTreeSet::from([(PLAINS, MOUNTAIN)]));
        let flat = &by_reason[&NoCommandWindowGain];
        assert_eq!(flat.count, 2);
        assert_eq!(flat.alone, BTreeSet::from([(ISLAND, MOUNTAIN)]));
        let reserve = &by_reason[&ReserveLoss(Zone::Main)];
        assert_eq!(reserve.count, 1);
        assert!(reserve.alone.is_empty());
        Ok(())
    }

    #[test]
    fn checked_neighborhood_and_nonchoices_keep_distinct_denominators() -> Result<()> {
        let rest = Counts::from([(AZORIUS_CHARM, 1), (WASTES, 93)]);
        let command = &[TOLABOW_LOCH_RASCAL];
        let batch = batch_windows(&rest, 5, command, Rule::Even)?;
        let input = batch.decisions(&rest, 5, command, Rule::Even)?;
        let Tally::Choice {
            total,
            candidates,
            rejected,
            ..
        } = input.tally()?
        else {
            anyhow::bail!("missing choice")
        };
        assert_eq!(total, 20);
        assert!(candidates > 0 && rejected > 0);
        assert_eq!(candidates + rejected, total);
        let forced = [0, 0, 0, 98, 0];
        assert_eq!(Decisions::Forced(forced).tally()?, Tally::Forced(forced));
        assert_eq!(Decisions::Abstained.tally()?, Tally::Abstained);
        Ok(())
    }

    #[test]
    fn reject_empty_reasons_repeated_exchanges_and_wrong_totals() {
        let reject = |tamper: fn(&mut usize, &mut Vec<(Exchange, Decision)>)| {
            let mut input = mixed();
            let Decisions::Choice { expected, rows, .. } = &mut input else {
                unreachable!()
            };
            tamper(expected, rows);
            assert!(input.tally().is_err());
        };
        reject(|_, rows| rows[0].1 = Abstain(BTreeSet::new()));
        reject(|_, rows| rows[0].0 = rows[1].0);
        reject(|_, rows| rows[0].0.fill = rows[1].0.fill);
        reject(|_, rows| {
            rows.pop();
        });
        reject(|expected, rows| {
            rows.clear();
            *expected = 0;
        });
    }
}
