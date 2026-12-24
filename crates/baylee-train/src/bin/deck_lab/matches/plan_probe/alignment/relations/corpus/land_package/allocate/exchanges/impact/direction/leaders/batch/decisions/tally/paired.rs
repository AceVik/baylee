//! Compare methods on one stripped list. Only identical starting fills
//! give the same physical meaning to a directed pair of basic names.
use super::super::super::batch_windows;
use super::super::{Counts, Rule};
use super::{BTreeSet, CardIndex, Decisions, Result, Tally, ensure};
use baylee_core::decklimits;

mod roster;

struct Proposal<'a> {
    rest: &'a Counts,
    places: u32,
    command: BTreeSet<CardIndex>,
    decisions: Decisions,
}

impl<'a> Proposal<'a> {
    fn read(rest: &'a Counts, places: u32, command: &[CardIndex], rule: Rule) -> Result<Self> {
        let registered: BTreeSet<_> = command.iter().copied().collect();
        ensure!(registered.len() == command.len());
        ensure!((1..=decklimits::MAX_COMMANDERS).contains(&registered.len()));
        let batch = batch_windows(rest, places, command, rule)?;
        let decisions = batch.decisions(rest, places, command, rule)?;
        Ok(Self {
            rest,
            places,
            command: registered,
            decisions,
        })
    }

    fn tally(&self) -> Result<Tally> {
        let tally = self.decisions.tally()?;
        let fill = match &tally {
            Tally::Abstained => return Ok(tally),
            Tally::Forced(fill) => {
                ensure!(fill.iter().filter(|&&n| n > 0).count() == 1);
                fill
            }
            Tally::Choice { original, .. } => original,
        };
        ensure!(self.places > 0);
        ensure!(fill.iter().copied().try_fold(0, decklimits::copies)? == self.places);
        Ok(tally)
    }

    // Both tallies have already checked completeness and uniqueness.
    fn check_pair(&self, other: &Self) -> Result<()> {
        ensure!(self.rest == other.rest && self.places == other.places);
        ensure!(self.command == other.command);
        match (&self.decisions, &other.decisions) {
            (Decisions::Abstained, Decisions::Abstained) => {}
            (Decisions::Forced(a), Decisions::Forced(b)) => ensure!(a == b),
            (
                Decisions::Choice {
                    original: a,
                    rows: left,
                    ..
                },
                Decisions::Choice {
                    original: b,
                    rows: right,
                    ..
                },
            ) => {
                if a == b {
                    ensure!(left.len() == right.len());
                    ensure!(left.iter().all(|row| right.contains(row)));
                }
            }
            _ => anyhow::bail!("different proposal eligibility on one list"),
        }
        Ok(())
    }
}

#[derive(Debug, PartialEq, Eq)]
struct Paired {
    even: Tally,
    pips: Tally,
    frozen: Tally,
}

fn combine(even: &Proposal<'_>, pips: &Proposal<'_>, frozen: &Proposal<'_>) -> Result<Paired> {
    let rows = Paired {
        even: even.tally()?,
        pips: pips.tally()?,
        frozen: frozen.tally()?,
    };
    even.check_pair(pips)?;
    even.check_pair(frozen)?;
    pips.check_pair(frozen)?;
    Ok(rows)
}

fn paired(rest: &Counts, places: u32, command: &[CardIndex]) -> Result<Paired> {
    let read = |rule| Proposal::read(rest, places, command, rule);
    combine(&read(Rule::Even)?, &read(Rule::Pips)?, &read(Rule::Frozen)?)
}

#[cfg(test)]
mod tests {
    use super::super::{Decision, Reason};
    use super::*;
    use baylee_core::generated::index::{
        AZORIUS_CHARM, COUNTERSPELL, ESIOR_WARDWING_FAMILIAR as ESIOR, ISLAND,
        KEDISS_EMBERCLAW_FAMILIAR as KEDISS, KRENKO_MOB_BOSS as KRENKO, LIGHTNING_BOLT as BOLT,
        MOUNTAIN, TOLABOW_LOCH_RASCAL as TOLABOW, WASTES,
    };

    #[test]
    fn different_starting_packages_can_change_the_menu_and_the_same_named_swap() -> Result<()> {
        let rest = Counts::from([(AZORIUS_CHARM, 1), (WASTES, 93)]);
        let rows = paired(&rest, 5, &[TOLABOW])?;
        assert!(matches!(rows.even, Tally::Choice { total: 20, .. }));
        assert!(matches!(rows.pips, Tally::Choice { total: 8, .. }));
        let even = Proposal::read(&rest, 5, &[TOLABOW], Rule::Even)?;
        let mut pips = Proposal::read(&rest, 5, &[TOLABOW], Rule::Pips)?;
        // Both fills can lose an Island for a Mountain. A different
        // verdict there is forbidden only for the same starting fill.
        let Decisions::Choice { rows, .. } = &mut pips.decisions else {
            anyhow::bail!("missing Pips exchanges")
        };
        let (_, verdict) = rows
            .iter_mut()
            .find(|(swap, _)| swap.removed == ISLAND && swap.added == MOUNTAIN)
            .unwrap();
        *verdict = Decision::Candidate;
        combine(&even, &pips, &even)?;
        Ok(())
    }

    #[test]
    fn check_the_second_and_third_packages_against_each_other() -> Result<()> {
        let rest = Counts::from([(COUNTERSPELL, 1), (BOLT, 1), (WASTES, 90)]);
        let partners = &[ESIOR, KEDISS];
        assert_eq!(
            paired(&rest, 6, partners)?,
            paired(&rest, 6, &[KEDISS, ESIOR])?
        );
        let even = Proposal::read(&rest, 6, partners, Rule::Even)?;
        let pips = Proposal::read(&rest, 6, partners, Rule::Pips)?;
        let mut same = Proposal::read(&rest, 6, &[KEDISS, ESIOR], Rule::Pips)?;
        if let Decisions::Choice { rows, .. } = &mut same.decisions {
            rows.reverse();
        }
        combine(&even, &pips, &same)?;
        if let Decisions::Choice { rows, .. } = &mut same.decisions {
            rows[0].1 = Decision::Abstain(BTreeSet::from([Reason::IncompleteCommand]));
        }
        assert!(combine(&even, &pips, &same).is_err());
        // Keep the entire tally fixed but break the association with
        // the physical exchange. Aggregate equality is insufficient.
        let mut wrong = Proposal::read(&rest, 6, partners, Rule::Pips)?;
        if let Decisions::Choice { rows, .. } = &mut wrong.decisions {
            let (left, right) = rows.split_at_mut(1);
            std::mem::swap(&mut left[0].0.fill, &mut right[0].0.fill);
        }
        assert_eq!(pips.tally()?, wrong.tally()?);
        assert!(combine(&even, &pips, &wrong).is_err());
        Ok(())
    }

    #[test]
    fn reject_other_registrations_slot_counts_and_nonchoices() -> Result<()> {
        let rest = Counts::from([(BOLT, 1)]);
        let read = |places| Proposal::read(&rest, places, &[KRENKO], Rule::Even);
        let empty = read(0)?;
        let red = read(98)?;
        assert_eq!(paired(&rest, 0, &[KRENKO])?.even, Tally::Abstained);
        assert_eq!(
            paired(&rest, 98, &[KRENKO])?.pips,
            Tally::Forced([0, 0, 0, 98, 0])
        );
        assert!(paired(&rest, 0, &[KRENKO, KRENKO]).is_err());
        let mut bad = read(98)?;
        bad.command = BTreeSet::from([KEDISS]);
        assert!(combine(&red, &red, &bad).is_err());
        bad = read(98)?;
        bad.places = 97;
        assert!(combine(&red, &red, &bad).is_err());
        bad = read(98)?;
        bad.decisions = Decisions::Forced([0, 98, 0, 0, 0]);
        assert!(combine(&red, &red, &bad).is_err());
        bad.decisions = Decisions::Abstained;
        assert!(combine(&red, &red, &bad).is_err());
        assert!(combine(&empty, &empty, &bad).is_err());
        Ok(())
    }
}
