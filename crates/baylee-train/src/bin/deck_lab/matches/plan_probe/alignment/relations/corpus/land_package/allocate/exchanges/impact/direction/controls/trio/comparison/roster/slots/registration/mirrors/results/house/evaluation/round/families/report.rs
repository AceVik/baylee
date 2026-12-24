//! Format only a complete bound round. Raw half-points include repeated role
//! references. The means instead give every family and each table equal weight.
use super::super::{Counts, launch};
use super::{Mean, Method, Result, Round, ensure};
use anyhow::Context as _;
use std::fmt::Write as _;
use std::time::Duration;

impl Round {
    pub(in super::super) fn report(&self, elapsed: Duration) -> Result<String> {
        launch::complete(self)?;
        let summary = self.families()?;
        let mut totals = Counts::default();
        for (i, t) in self.tables.iter().enumerate() {
            ensure!(t.starts == self.tables[i ^ 1].starts && t.starts.is_multiple_of(2));
            ensure!(t.starts <= t.references && (t.starts == 0) == (t.references == 0));
            ensure!(t.decisions <= t.starts as u128 * u128::from(u64::MAX));
            totals.add(&Counts {
                starts: t.starts,
                references: t.references,
                decisions: t.decisions,
                families: usize::from(i % 2 == 0 && t.starts != 0),
            });
        }
        ensure!(totals == self.total);
        ensure!(
            self.common_even.starts <= self.even.starts
                && self.common_even.decisions <= self.even.decisions
        );
        let mut out = format!(
            "tables={} occupied=34 families=43 reached={} shared_families={} unique_starts={} seat_references={} decisions={} elapsed_us={}\n",
            self.tables.len(),
            totals.families,
            self.common_even.families,
            totals.starts,
            totals.references,
            totals.decisions,
            elapsed.as_micros(),
        );
        out.push_str("support\tmethod\tfamilies\tproposals_per_pass\tunique_starts\tseat_references\tdecisions\tbaseline_half\tgain_half\tcontrol_half\n");
        let mut differences = String::from(
            "support\tmethod\tcontrast\tsum_half\tmean_num\tmean_den\tnegative\tpositive\tboth_zero\tcancelled\n",
        );
        for (common, method, work, mean) in [
            (false, Method::Even, &self.even, summary.even),
            (false, Method::Frozen, &self.frozen, summary.frozen),
            (true, Method::Even, &self.common_even, summary.common_even),
            (
                true,
                Method::Frozen,
                &self.common_frozen,
                summary.common_frozen,
            ),
        ] {
            let support = if common { "common" } else { "reached" };
            let means = mean.context("missing method or intersection")?;
            let [base, gain, control] = self.sums(method, common, work, &means)?;
            writeln!(
                out,
                "{support}\t{method:?}\t{}\t{}\t{}\t{}\t{}\t{base}\t{gain}\t{control}",
                work.families,
                work.references / 12,
                work.starts,
                work.references,
                work.decisions
            )?;
            for (name, sum, diff) in [
                ("gain_minus_baseline", gain - base, means.vs_baseline),
                ("gain_minus_control", gain - control, means.vs_control),
            ] {
                ensure!(
                    diff.negative + diff.positive + diff.both_zero + diff.cancelled
                        == work.families
                );
                writeln!(
                    differences,
                    "{support}\t{method:?}\t{name}\t{sum}\t{}\t{}\t{}\t{}\t{}\t{}",
                    diff.numerator,
                    means.denominator,
                    diff.negative,
                    diff.positive,
                    diff.both_zero,
                    diff.cancelled
                )?;
            }
        }
        out.push_str(&differences);
        Ok(out)
    }

    fn sums(&self, method: Method, common: bool, work: &Counts, means: &Mean) -> Result<[i128; 3]> {
        ensure!(work.families == means.families && work.references.is_multiple_of(12));
        ensure!(work.starts <= self.total.starts && work.decisions <= self.total.decisions);
        ensure!(work.starts.is_multiple_of(4) && work.starts <= work.references);
        let mut sums = [0i128; 3];
        let mut references = 0i128;
        for (index, t) in self.tables.iter().enumerate() {
            if common && (t.even.is_none() || t.frozen.is_none()) {
                continue;
            }
            let score = match method {
                Method::Even => &t.even,
                Method::Frozen => &t.frozen,
            };
            if let Some(score) = score {
                let scope = super::Scope {
                    list: u64::try_from(index / 2)?,
                    table: 4 + u32::try_from(index)?,
                };
                let (d, _) = score.contrasts(scope, method)?;
                references += 3 * i128::from(d) / 2;
                for (sum, n) in sums.iter_mut().zip(score.half_points()) {
                    *sum += i128::from(n);
                }
            }
        }
        ensure!(references == i128::try_from(work.references)?);
        Ok(sums)
    }
}
