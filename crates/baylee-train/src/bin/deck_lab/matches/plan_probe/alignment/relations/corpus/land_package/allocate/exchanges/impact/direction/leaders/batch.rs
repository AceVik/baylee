//! One assessment per list and rule. Recreate only the cheap neighborhood
//! to check the starting fill and every exchange before comparing effects.
use super::super::super::super::{Exchange, Neighborhood, generate};
use super::{
    CardIndex, CommanderProbe, Contrast, Counts, Direction, Draws, Report, Result, Rule, Sampler,
    assess, compare_casts, ensure, leaders, sampled,
};
use std::collections::BTreeSet;

mod decisions;
mod reach;
mod registration;
mod relations;
mod window_signals;

#[derive(Debug, PartialEq, Eq)]
pub(super) enum Batch<D = Direction> {
    Abstained,
    Forced([u32; 5]),
    Choice {
        original: [u32; 5],
        rows: Vec<(Exchange, Contrast<D>)>,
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
    Ok(batch_windows(rest, places, command, rule)?.folded())
}

impl Batch<Draws> {
    fn folded(self) -> Batch {
        match self {
            Self::Abstained => Batch::Abstained,
            Self::Forced(fill) => Batch::Forced(fill),
            Self::Choice { original, rows } => Batch::Choice {
                original,
                rows: rows
                    .into_iter()
                    .map(|(swap, effects)| (swap, effects.folded()))
                    .collect(),
            },
        }
    }
}

pub(super) fn batch_windows(
    rest: &Counts,
    places: u32,
    command: &[CardIndex],
    rule: Rule,
) -> Result<Batch<Draws>> {
    batch_using(rest, places, command, rule, sampled)
}

pub(super) fn batch_using<D>(
    rest: &Counts,
    places: u32,
    command: &[CardIndex],
    rule: Rule,
    sample: Sampler<D>,
) -> Result<Batch<D>> {
    batch_with_command(rest, places, command, rule, sample, leaders)
}

pub(super) fn batch_with_command<D>(
    rest: &Counts,
    places: u32,
    command: &[CardIndex],
    rule: Rule,
    sample: Sampler<D>,
    probe: CommanderProbe,
) -> Result<Batch<D>> {
    let report = assess(rest, places, "commander", command, rule)?;
    let expected = generate(rest, places, "commander", command, rule)?;
    verify(report.as_ref(), expected.as_ref())?;
    let Some(report) = report else {
        return Ok(Batch::Abstained);
    };
    if report.alternatives.is_empty() {
        return Ok(Batch::Forced(report.fill));
    }
    let before = probe(rest, report.fill, command)?;
    let mut rows = Vec::with_capacity(report.alternatives.len());
    for alt in &report.alternatives {
        let after = probe(rest, alt.exchange.fill, command)?;
        let effects = compare_casts(
            rest,
            places,
            command,
            &report,
            alt,
            (&before, &after),
            sample,
        )?;
        rows.push((alt.exchange, effects));
    }
    Ok(Batch::Choice {
        original: report.fill,
        rows,
    })
}

#[cfg(test)]
mod tests {
    use super::super::{Effect, contrast};
    use super::*;
    use baylee_core::generated::index::{
        COUNTERSPELL, ESIOR_WARDWING_FAMILIAR as ESIOR, ISLAND,
        KEDISS_EMBERCLAW_FAMILIAR as KEDISS, KRENKO_MOB_BOSS as KRENKO, LIGHTNING_BOLT as BOLT,
        WASTES,
    };

    #[test]
    fn compare_every_swap_with_the_single_query() -> Result<()> {
        let rest = Counts::from([(COUNTERSPELL, 1), (BOLT, 1), (WASTES, 90)]);
        let partners = &[ESIOR, KEDISS];
        for rule in [Rule::Even, Rule::Pips, Rule::Frozen] {
            let detailed = batch_windows(&rest, 6, partners, rule)?;
            assert_eq!(detailed, batch_windows(&rest, 6, &[KEDISS, ESIOR], rule)?);
            let folded = detailed.folded();
            assert_eq!(folded, batch(&rest, 6, partners, rule)?);
            let Batch::Choice { original, rows } = folded else {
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
            assert_eq!(batch_windows(&red, 0, &[KRENKO], rule)?, Batch::Abstained);
            assert_eq!(batch(&red, 0, &[KRENKO], rule)?, Batch::Abstained);
            assert_eq!(
                batch_windows(&red, 98, &[KRENKO], rule)?,
                Batch::Forced([0, 0, 0, 98, 0])
            );
            assert_eq!(
                batch(&red, 98, &[KRENKO], rule)?,
                Batch::Forced([0, 0, 0, 98, 0])
            );
        }
        Ok(())
    }

    #[test]
    fn each_exchange_keeps_one_row_per_identity_and_both_windows() -> Result<()> {
        use std::cmp::Ordering::{Greater, Less};
        let rest = Counts::from([(COUNTERSPELL, 1), (BOLT, 1), (WASTES, 90)]);
        let partners = &[ESIOR, KEDISS];
        let Batch::Choice { rows, .. } = batch_windows(&rest, 6, partners, Rule::Even)? else {
            anyhow::bail!("expected choice")
        };
        assert_eq!(rows.len(), 2);
        for (swap, effects) in rows {
            let (blue, red) = if swap.added == ISLAND {
                (Greater, Less)
            } else {
                (Less, Greater)
            };
            let measured = |order| Effect::Measured {
                reserve: order,
                draws: Draws {
                    earlier: order,
                    later: order,
                },
            };
            assert_eq!(effects.main.len(), 3);
            assert_eq!(effects.command.len(), 2);
            assert_eq!(effects.main[&WASTES], Effect::Outside);
            assert_eq!(effects.main[&COUNTERSPELL], measured(blue));
            assert_eq!(effects.main[&BOLT], measured(red));
            assert_eq!(effects.command[&ESIOR], measured(blue));
            assert_eq!(effects.command[&KEDISS], measured(red));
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
