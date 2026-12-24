//! Apply the synthetic vetoes separately. A list can contain both a
//! candidate and vetoed exchanges, even when they share the same donor.
use super::super::decision::{Decision, decide};
use super::{BTreeSet, Batch, CardIndex, Counts, Draws, Exchange, Result, Rule, ensure, generate};

mod tally;

#[derive(Debug, PartialEq, Eq)]
enum Decisions {
    Abstained,
    Forced([u32; 5]),
    Choice {
        original: [u32; 5],
        expected: usize,
        rows: Vec<(Exchange, Decision)>,
    },
}

impl Batch<Draws> {
    fn decisions(
        &self,
        rest: &Counts,
        places: u32,
        command: &[CardIndex],
        rule: Rule,
    ) -> Result<Decisions> {
        // Bind the supplied rows to the exact proposal again, without
        // repeating the payment or window calculations.
        let expected = generate(rest, places, "commander", command, rule)?;
        match (self, expected) {
            (Self::Abstained, None) => Ok(Decisions::Abstained),
            (Self::Forced(fill), Some(n)) => {
                ensure!(*fill == n.original && n.alternatives.is_empty());
                Ok(Decisions::Forced(*fill))
            }
            (Self::Choice { original, rows }, Some(n)) => {
                ensure!(*original == n.original && !rows.is_empty());
                ensure!(rows.len() == n.alternatives.len());
                let mut seen = BTreeSet::new();
                let mut out = Vec::with_capacity(rows.len());
                for (swap, effects) in rows {
                    ensure!(seen.insert((swap.removed, swap.added)));
                    ensure!(n.alternatives.contains(swap));
                    out.push((*swap, decide(rest, command, effects)?));
                }
                Ok(Decisions::Choice {
                    original: *original,
                    expected: n.alternatives.len(),
                    rows: out,
                })
            }
            _ => anyhow::bail!("batch does not match the proposal"),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::super::super::decision::{Reason, Zone};
    use super::super::batch_windows;
    use super::*;
    use baylee_core::generated::index::{
        AZORIUS_CHARM, COUNTERSPELL, ESIOR_WARDWING_FAMILIAR as ESIOR, ISLAND,
        KEDISS_EMBERCLAW_FAMILIAR as KEDISS, KRENKO_MOB_BOSS as KRENKO, LIGHTNING_BOLT as BOLT,
        MOUNTAIN, PLAINS, TOLABOW_LOCH_RASCAL as TOLABOW, WASTES,
    };

    #[test]
    fn the_same_list_keeps_helpful_and_harmful_swaps_separate() -> Result<()> {
        let rest = Counts::from([(AZORIUS_CHARM, 1), (WASTES, 93)]);
        let command = &[TOLABOW];
        let batch = batch_windows(&rest, 5, command, Rule::Even)?;
        let Decisions::Choice { original, rows, .. } =
            batch.decisions(&rest, 5, command, Rule::Even)?
        else {
            anyhow::bail!("expected a choice")
        };
        assert_eq!(original, [1; 5]);
        assert_eq!(rows.len(), 20);
        let to_island = |from| {
            &rows
                .iter()
                .find(|(swap, _)| swap.removed == from && swap.added == ISLAND)
                .unwrap()
                .1
        };
        assert_eq!(to_island(MOUNTAIN), &Decision::Candidate);
        let Decision::Abstain(reasons) = to_island(PLAINS) else {
            anyhow::bail!("losing the only Plains hurts the Charm")
        };
        assert!(reasons.contains(&Reason::WindowLoss(Zone::Main)));
        let Batch::Choice { rows: input, .. } = &batch else {
            unreachable!()
        };
        for ((swap, effects), (actual, verdict)) in input.iter().zip(rows) {
            assert_eq!(actual, *swap);
            assert_eq!(verdict, decide(&rest, command, effects)?);
        }
        Ok(())
    }

    #[test]
    fn no_slots_and_forced_fill_are_never_empty_choices() -> Result<()> {
        let rest = Counts::from([(BOLT, 1)]);
        let command = &[KRENKO];
        for rule in [Rule::Even, Rule::Pips, Rule::Frozen] {
            let empty = batch_windows(&rest, 0, command, rule)?;
            let forced = batch_windows(&rest, 98, command, rule)?;
            assert_eq!(
                empty.decisions(&rest, 0, command, rule)?,
                Decisions::Abstained
            );
            assert_eq!(
                forced.decisions(&rest, 98, command, rule)?,
                Decisions::Forced([0, 0, 0, 98, 0])
            );
            assert!(empty.decisions(&rest, 98, command, rule).is_err());
            assert!(forced.decisions(&rest, 0, command, rule).is_err());
        }
        Ok(())
    }

    #[test]
    fn reject_repeated_missing_or_foreign_exchanges_and_cards() -> Result<()> {
        type Rows = Vec<(Exchange, super::super::Contrast<Draws>)>;

        let rest = Counts::from([(COUNTERSPELL, 1), (BOLT, 1), (WASTES, 90)]);
        let command = &[ESIOR, KEDISS];
        let batch = batch_windows(&rest, 6, command, Rule::Even)?;
        let check = |input: &Batch<Draws>| input.decisions(&rest, 6, command, Rule::Even);
        let expected = check(&batch)?;
        assert_eq!(
            batch.decisions(&rest, 6, &[KEDISS, ESIOR], Rule::Even)?,
            expected
        );
        let reject = |tamper: fn(&mut [u32; 5], &mut Rows)| -> Result<()> {
            let mut bad = batch_windows(&rest, 6, command, Rule::Even)?;
            let Batch::Choice { original, rows } = &mut bad else {
                anyhow::bail!("expected two exchanges")
            };
            tamper(original, rows);
            assert!(check(&bad).is_err());
            Ok(())
        };
        reject(|_, rows| rows[1].0 = rows[0].0)?;
        reject(|original, rows| rows[1].0.fill = *original)?;
        reject(|original, _| original.swap(0, 1))?;
        reject(|_, rows| {
            rows[1].1.command.remove(&ESIOR);
        })?;
        reject(|_, rows| {
            rows[0].1.main.remove(&BOLT);
        })?;
        reject(|_, rows| {
            rows.pop();
        })?;
        Ok(())
    }
}
