//! One assessment per list and rule. Recreate only the cheap neighborhood
//! to check the starting fill and every exchange before comparing effects.
use super::super::super::super::{Exchange, Neighborhood, generate};
use super::{CardIndex, Contrast, Counts, Report, Result, Rule, assess, compare, ensure, leaders};
use std::collections::BTreeSet;

mod reach;

#[derive(Debug, PartialEq, Eq)]
enum Batch {
    Abstained,
    Forced([u32; 5]),
    Choice {
        original: [u32; 5],
        rows: Vec<(Exchange, Contrast)>,
    },
}

fn verify(report: Option<&Report>, expected: Option<&Neighborhood>) -> Result<()> {
    match (report, expected) {
        (None, None) => Ok(()),
        (Some(r), Some(n)) => {
            ensure!(r.fill == n.original && r.alternatives.len() == n.alternatives.len());
            let mut seen = BTreeSet::new();
            for alt in &r.alternatives {
                let swap = alt.exchange;
                ensure!(seen.insert((swap.removed, swap.added)));
                ensure!(n.alternatives.contains(&swap));
            }
            Ok(())
        }
        _ => anyhow::bail!("proposal eligibility mismatch"),
    }
}

fn batch(rest: &Counts, places: u32, command: &[CardIndex], rule: Rule) -> Result<Batch> {
    let report = assess(rest, places, "commander", command, rule)?;
    let expected = generate(rest, places, "commander", command, rule)?;
    verify(report.as_ref(), expected.as_ref())?;
    let Some(report) = report else {
        return Ok(Batch::Abstained);
    };
    if report.alternatives.is_empty() {
        return Ok(Batch::Forced(report.fill));
    }
    let before = leaders(rest, report.fill, command)?;
    let mut rows = Vec::with_capacity(report.alternatives.len());
    for alt in &report.alternatives {
        let effects = compare(rest, places, command, &report, alt, &before)?;
        rows.push((alt.exchange, effects));
    }
    Ok(Batch::Choice {
        original: report.fill,
        rows,
    })
}

#[cfg(test)]
mod tests {
    use super::super::contrast;
    use super::*;
    use baylee_core::generated::index::{
        COUNTERSPELL, ESIOR_WARDWING_FAMILIAR as ESIOR, KEDISS_EMBERCLAW_FAMILIAR as KEDISS,
        KRENKO_MOB_BOSS as KRENKO, LIGHTNING_BOLT as BOLT, WASTES,
    };

    #[test]
    fn compare_every_swap_with_the_single_query() -> Result<()> {
        let rest = Counts::from([(COUNTERSPELL, 1), (BOLT, 1), (WASTES, 90)]);
        let partners = &[ESIOR, KEDISS];
        for rule in [Rule::Even, Rule::Pips, Rule::Frozen] {
            let Batch::Choice { original, rows } = batch(&rest, 6, partners, rule)? else {
                anyhow::bail!("expected choice")
            };
            assert_eq!(original.iter().sum::<u32>(), 6);
            assert_eq!(rows.len(), 2);
            for (swap, actual) in rows {
                assert_eq!(
                    actual,
                    contrast(&rest, 6, partners, rule, swap.removed, swap.added)?
                );
            }
            let red = Counts::from([(BOLT, 1)]);
            assert_eq!(batch(&red, 0, &[KRENKO], rule)?, Batch::Abstained);
            assert_eq!(
                batch(&red, 98, &[KRENKO], rule)?,
                Batch::Forced([0, 0, 0, 98, 0])
            );
        }
        Ok(())
    }

    #[test]
    fn refuse_missing_or_different_packages() -> Result<()> {
        let rest = Counts::from([(COUNTERSPELL, 1), (BOLT, 1), (WASTES, 90)]);
        let partners = &[ESIOR, KEDISS];
        let mut r = assess(&rest, 6, "commander", partners, Rule::Even)?.unwrap();
        let mut n = generate(&rest, 6, "commander", partners, Rule::Even)?.unwrap();
        assert!(verify(None, Some(&n)).is_err());
        assert!(verify(Some(&r), None).is_err());
        n.alternatives.reverse();
        verify(Some(&r), Some(&n))?;
        n.original.swap(0, 1);
        assert!(verify(Some(&r), Some(&n)).is_err());
        n.original.swap(0, 1);
        r.alternatives[1].exchange = r.alternatives[0].exchange;
        assert!(verify(Some(&r), Some(&n)).is_err());
        n.alternatives.clear();
        assert!(verify(Some(&r), Some(&n)).is_err());
        Ok(())
    }
}
