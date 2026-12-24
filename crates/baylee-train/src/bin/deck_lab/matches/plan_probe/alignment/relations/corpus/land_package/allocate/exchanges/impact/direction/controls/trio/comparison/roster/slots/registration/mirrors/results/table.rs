//! One observation per method on this mirrored table. Every proposal
//! contributes both seats, including references to shared starts.
use super::{Method, Result, Scope, Scored, ensure};

mod differences;
use differences::Differences;

#[derive(Debug, PartialEq, Eq)]
pub(super) struct TableScore {
    scope: Scope,
    method: Method,
    proposals: usize,
    // Divide each half-point sum by this number to get mean game points.
    denominator: i64,
    baseline: i64,
    gain: i64,
    control: i64,
    gain_minus_baseline: i64,
    gain_minus_control: i64,
    vs_baseline: Differences,
    vs_control: Differences,
}

impl TableScore {
    pub(super) fn half_points(&self) -> [i64; 3] {
        [self.baseline, self.gain, self.control]
    }

    pub(super) fn contrasts(&self, scope: Scope, method: Method) -> Result<(i64, [i64; 2])> {
        ensure!(self.scope == scope && self.method == method);
        self.check(self.proposals)?;
        Ok((
            self.denominator,
            [self.gain_minus_baseline, self.gain_minus_control],
        ))
    }

    fn check(&self, expected: usize) -> Result<()> {
        ensure!(expected > 0 && self.proposals == expected);
        ensure!(i64::try_from(expected)?.checked_mul(4) == Some(self.denominator));
        for points in [self.baseline, self.gain, self.control] {
            ensure!((0..=self.denominator).contains(&points));
        }
        ensure!(self.gain_minus_baseline == self.gain - self.baseline);
        ensure!(self.gain_minus_control == self.gain - self.control);
        self.vs_baseline.check(expected, self.gain_minus_baseline)?;
        self.vs_control.check(expected, self.gain_minus_control)?;
        Ok(())
    }
}

impl Scored<'_> {
    pub(super) fn table(&self, method: Method) -> Result<Option<TableScore>> {
        let keys = self.plan.links.keys().filter(|(m, _)| *m == method);
        let expected = keys.clone().count();
        if expected == 0 {
            return Ok(None);
        }
        // Bound all five signed sums before adding any seat.
        ensure!(i64::try_from(expected)?.checked_mul(4).is_some());
        ensure!(self.half_points.len() == self.plan.starts.len());
        ensure!(self.half_points.iter().all(|p| (0..=2).contains(p)));
        let mut total = TableScore {
            scope: self.plan.scope,
            method,
            proposals: 0,
            denominator: 0,
            baseline: 0,
            gain: 0,
            control: 0,
            gain_minus_baseline: 0,
            gain_minus_control: 0,
            vs_baseline: Differences::default(),
            vs_control: Differences::default(),
        };
        for &key in keys {
            let row = self.trio(key)?;
            total.proposals += 1;
            total.vs_baseline.record(row.gain_minus_baseline)?;
            total.vs_control.record(row.gain_minus_control)?;
            for seat in 0..2 {
                total.denominator += 2;
                total.baseline += i64::from(row.baseline[seat]);
                total.gain += i64::from(row.gain[seat]);
                total.control += i64::from(row.control[seat]);
                total.gain_minus_baseline += i64::from(row.gain_minus_baseline[seat]);
                total.gain_minus_control += i64::from(row.gain_minus_control[seat]);
            }
        }
        total.check(expected)?;
        Ok(Some(total))
    }
}

#[cfg(test)]
mod tests {
    use super::super::super::{
        DeckCard,
        tests::{SCOPE, fixture},
    };
    use super::super::{Outcome, Plan, Receipt, score};
    use super::*;
    use baylee_core::generated::index::{FOREST, ISLAND, MOUNTAIN, PLAINS, SWAMP};

    // At five slots the baseline has one of each basic. A second red or
    // white source scores below the control in these synthetic responses.
    fn points(main: &[DeckCard]) -> [i64; 2] {
        let twice = |id| main.iter().filter(|c| c.index == id).count() == 2;
        if twice(MOUNTAIN) {
            [0, 1]
        } else if twice(PLAINS) {
            [1, 1]
        } else if [FOREST, ISLAND, SWAMP].into_iter().any(twice) {
            [2, 1]
        } else {
            [2, 2]
        }
    }

    #[test]
    fn shared_starts_keep_both_seats_and_every_role_within_each_method() -> Result<()> {
        let (conditions, mut rows) = fixture(5)?;
        rows.retain(|&(method, key), _| method == Method::Even || key.1 == MOUNTAIN);
        let plan = Plan::build(SCOPE, &conditions, &rows)?;
        assert!(plan.starts.len() < 6 * rows.len());
        for swap in [0, 1] {
            let receipts: Vec<_> = plan
                .starts
                .iter()
                .copied()
                .enumerate()
                .map(|(id, start)| Receipt {
                    scope: SCOPE,
                    id,
                    start,
                    outcome: match points(start.main)[start.seat ^ swap] {
                        2 => Outcome::Win,
                        1 => Outcome::Draw,
                        _ => Outcome::Loss,
                    },
                })
                .collect();
            let scored = score(&plan, SCOPE, &conditions, &rows, &receipts)?;
            for (method, count) in [(Method::Even, 12), (Method::Frozen, 6)] {
                // Independent direct evaluation, without links or receipts.
                let mut sums = [0; 3];
                for (_, row) in rows.iter().filter(|((m, _), _)| *m == method) {
                    for (sum, main) in sums
                        .iter_mut()
                        .zip([&row.baseline, &row.gain, &row.control])
                    {
                        *sum += points(main).into_iter().sum::<i64>();
                    }
                }
                let [baseline, gain, control] = sums;
                let table = scored.table(method)?.unwrap();
                assert_eq!((table.scope, table.method), (SCOPE, method));
                assert_eq!(table.proposals, count);
                assert_eq!(table.denominator, 4 * i64::try_from(count)?);
                assert_eq!([table.baseline, table.gain, table.control], sums);
                assert_eq!(table.gain_minus_baseline, gain - baseline);
                assert_eq!(table.gain_minus_control, gain - control);
                assert!(table.gain_minus_baseline < 0 && table.gain_minus_control < 0);
                assert_eq!(table.vs_baseline.bins, [0, 6, count - 6, 0, 0, 0, 0, 0, 0]);
                assert_eq!(table.vs_control.bins, [0, 0, 6, count - 6, 0, 0, 0, 0, 0]);
            }
        }
        Ok(())
    }

    #[test]
    fn an_absent_method_differs_from_draws_and_inconsistent_totals_fail() -> Result<()> {
        let (conditions, mut rows) = fixture(3)?;
        rows.retain(|&(method, _), _| method == Method::Even);
        let plan = Plan::build(SCOPE, &conditions, &rows)?;
        let receipts: Vec<_> = plan
            .starts
            .iter()
            .copied()
            .enumerate()
            .map(|(id, start)| Receipt {
                scope: SCOPE,
                id,
                start,
                outcome: Outcome::Draw,
            })
            .collect();
        let scored = score(&plan, SCOPE, &conditions, &rows, &receipts)?;
        assert!(scored.table(Method::Frozen)?.is_none());
        let mut total = scored.table(Method::Even)?.unwrap();
        assert_eq!(2 * total.baseline, total.denominator);
        for hist in [&total.vs_baseline, &total.vs_control] {
            assert_eq!(hist.bins[4], rows.len());
            assert_eq!((hist.cancelled, hist.both_zero), (0, rows.len()));
        }
        assert_eq!(
            (total.gain_minus_baseline, total.gain_minus_control),
            (0, 0)
        );
        assert!(total.check(rows.len() + 1).is_err());
        total.gain_minus_baseline += 1;
        assert!(total.check(rows.len()).is_err());
        total.gain_minus_baseline = 0;
        total.gain_minus_control -= 1;
        assert!(total.check(rows.len()).is_err());
        total.gain_minus_control = 0;
        total.denominator *= 2;
        assert!(total.check(rows.len()).is_err());
        Ok(())
    }

    #[test]
    fn a_zero_pair_can_cancel_against_only_one_reference() -> Result<()> {
        let (conditions, mut rows) = fixture(5)?;
        let first = *rows.keys().next().unwrap();
        rows.retain(|&key, _| key == first);
        let plan = Plan::build(SCOPE, &conditions, &rows)?;
        let [base, gain, control] = plan.links[&first];
        for swap in [0, 1] {
            let mut half_points = vec![0; plan.starts.len()];
            half_points[base[swap]] = 2;
            half_points[gain[1 - swap]] = 2;
            half_points[control[1 - swap]] = 2;
            let scored = Scored {
                plan: &plan,
                half_points,
            };
            let mut table = scored.table(first.0)?.unwrap();
            assert_eq!(
                (table.vs_baseline.cancelled, table.vs_baseline.both_zero),
                (1, 0)
            );
            assert_eq!(
                (table.vs_control.cancelled, table.vs_control.both_zero),
                (0, 1)
            );
            table.vs_control.cancelled = 1;
            assert!(table.check(1).is_err());
        }
        Ok(())
    }
}
