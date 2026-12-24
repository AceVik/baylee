//! Two equally weighted tables per family. Different proposal counts must
//! never change the weight of a family, including on common support.
use super::super::{Scope, TableScore};
use super::{Method, Result, Round, ensure};
use anyhow::Context as _;

mod report;

struct Family {
    denominator: i64,
    // Per table, gain minus [baseline, control] in half-points.
    tables: [[i64; 2]; 2],
}

fn pair(i: usize, method: Method, scores: [Option<&TableScore>; 2]) -> Result<Option<Family>> {
    let [a, b] = match scores {
        [None, None] => return Ok(None),
        [Some(a), Some(b)] => [a, b],
        _ => anyhow::bail!("incomplete table pair"),
    };
    let scope = Scope {
        list: u64::try_from(i)?,
        table: 4 + 2 * u32::try_from(i)?,
    };
    let (denominator, left) = a.contrasts(scope, method)?;
    let (other, right) = b.contrasts(
        Scope {
            table: scope.table + 1,
            ..scope
        },
        method,
    )?;
    ensure!(denominator == other, "proposal counts differ within family");
    Ok(Some(Family {
        denominator,
        tables: [left, right],
    }))
}

#[derive(Default, Debug, PartialEq, Eq)]
struct Difference {
    numerator: i128,
    negative: usize,
    positive: usize,
    both_zero: usize,
    cancelled: usize,
}

#[derive(Debug, PartialEq, Eq)]
struct Mean {
    families: usize,
    denominator: i128,
    vs_baseline: Difference,
    vs_control: Difference,
}

fn mean<'a>(rows: impl Iterator<Item = &'a Family>) -> Result<Option<Mean>> {
    let mut families = 0usize;
    let mut common = 1i128;
    let mut differences = [Difference::default(), Difference::default()];
    for row in rows {
        let d = i128::from(row.denominator);
        ensure!(d > 0);
        // Bring the previous sum and the next table pair to their least
        // common denominator. Delay division by two and the family count.
        let (mut gcd, mut rest) = (common, d);
        while rest != 0 {
            (gcd, rest) = (rest, gcd % rest);
        }
        let factor = d / gcd;
        common = common
            .checked_mul(factor)
            .context("family denominator overflow")?;
        for (k, diff) in differences.iter_mut().enumerate() {
            let [a, b] = row.tables.map(|table| i128::from(table[k]));
            ensure!(a.abs() <= d && b.abs() <= d);
            let delta = a + b;
            match delta.cmp(&0) {
                std::cmp::Ordering::Less => diff.negative += 1,
                std::cmp::Ordering::Greater => diff.positive += 1,
                std::cmp::Ordering::Equal if a == 0 => diff.both_zero += 1,
                std::cmp::Ordering::Equal => diff.cancelled += 1,
            }
            let new = delta
                .checked_mul(common / d)
                .context("family weight overflow")?;
            diff.numerator = diff
                .numerator
                .checked_mul(factor)
                .and_then(|n| n.checked_add(new))
                .context("family sum overflow")?;
        }
        families += 1;
    }
    if families == 0 {
        return Ok(None);
    }
    let denominator = common
        .checked_mul(2 * i128::try_from(families)?)
        .context("family mean overflow")?;
    let [vs_baseline, vs_control] = differences;
    Ok(Some(Mean {
        families,
        denominator,
        vs_baseline,
        vs_control,
    }))
}

struct Summary {
    even: Option<Mean>,
    frozen: Option<Mean>,
    common_even: Option<Mean>,
    common_frozen: Option<Mean>,
}

impl Round {
    fn families(&self) -> Result<Summary> {
        ensure!(self.tables.len() == 86);
        let mut rows = Vec::new();
        for (i, [a, b]) in self.tables.as_chunks::<2>().0.iter().enumerate() {
            let even = pair(i, Method::Even, [a.even.as_ref(), b.even.as_ref()])?;
            let frozen = pair(i, Method::Frozen, [a.frozen.as_ref(), b.frozen.as_ref()])?;
            let d: i128 = even
                .iter()
                .chain(&frozen)
                .map(|r| i128::from(r.denominator))
                .sum();
            // Six references per proposal, four possible half-points per table.
            ensure!(a.references == b.references && 2 * i128::try_from(a.references)? == 3 * d);
            rows.push((even, frozen));
        }
        ensure!(
            rows.iter()
                .filter(|(a, b)| a.is_some() || b.is_some())
                .count()
                == self.total.families
        );
        let even = mean(rows.iter().filter_map(|r| r.0.as_ref()))?;
        let frozen = mean(rows.iter().filter_map(|r| r.1.as_ref()))?;
        ensure!(even.as_ref().map_or(0, |m| m.families) == self.even.families);
        ensure!(frozen.as_ref().map_or(0, |m| m.families) == self.frozen.families);
        let common = rows.iter().filter_map(|(a, b)| a.as_ref().zip(b.as_ref()));
        Ok(Summary {
            even,
            frozen,
            common_even: mean(common.clone().map(|(a, _)| a))?,
            common_frozen: mean(common.map(|(_, b)| b))?,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::super::super::super::super::super::tests::with_synthetic_tables;
    use super::super::super::{Plan, Triples, tests::synthetic};
    use super::super::evaluate_all;
    use super::*;

    #[test]
    fn equal_family_weights_and_two_distinct_kinds_of_zero() -> Result<()> {
        let rows = [
            Family {
                denominator: 4,
                tables: [[4, 1], [4, -1]],
            },
            Family {
                denominator: 12,
                tables: [[-6, 0], [0, 0]],
            },
            Family {
                denominator: 8,
                tables: [[2, -8], [-2, -4]],
            },
            Family {
                denominator: 4,
                tables: [[0, 4], [0, 4]],
            },
        ];
        let m = mean(rows.iter())?.unwrap();
        assert_eq!((m.families, m.denominator), (4, 192));
        assert_eq!(
            m.vs_baseline,
            Difference {
                numerator: 36,
                negative: 1,
                positive: 1,
                both_zero: 1,
                cancelled: 1,
            }
        );
        assert_eq!(
            m.vs_control,
            Difference {
                numerator: 12,
                negative: 1,
                positive: 1,
                both_zero: 1,
                cancelled: 1,
            }
        );
        assert_eq!(mean(rows.iter().rev())?, Some(m));
        assert!(mean(rows[..0].iter())?.is_none());
        Ok(())
    }

    #[test]
    fn common_support_preserves_only_matched_families_and_rejects_broken_pairs() -> Result<()> {
        with_synthetic_tables(|tables| {
            let (_, mut only_even) = super::super::super::super::fixture(5)?;
            only_even.retain(|&(method, _), _| method == Method::Even);
            let mut input = tables.to_vec();
            let empty = Triples::new();
            for t in &mut input[84..] {
                t.rows = &only_even;
                t.plan = Plan::build(t.scope, t.conditions, t.rows)?;
            }
            let mut round = evaluate_all(&input, |pair| Ok(synthetic(pair)))?;
            let summary = round.families()?;
            assert_eq!(summary.even.unwrap().families, 2);
            assert_eq!(summary.common_even.as_ref().unwrap().families, 1);
            assert_eq!(summary.frozen, summary.common_frozen);
            assert_eq!(summary.common_even, summary.common_frozen);
            round.tables.swap(2, 3);
            assert!(round.families().is_err());
            round.tables.swap(2, 3);
            round.tables[3].frozen = None;
            assert!(round.families().is_err());
            round.tables.pop();
            assert!(round.families().is_err());
            for t in &mut input[2..4] {
                t.rows = &empty;
                t.plan = Plan::build(t.scope, t.conditions, t.rows)?;
            }
            let missing = evaluate_all(&input, |pair| Ok(synthetic(pair)))?.families()?;
            assert!(missing.even.is_some() && missing.frozen.is_none());
            assert!(missing.common_even.is_none() && missing.common_frozen.is_none());
            Ok(())
        })
    }
}
