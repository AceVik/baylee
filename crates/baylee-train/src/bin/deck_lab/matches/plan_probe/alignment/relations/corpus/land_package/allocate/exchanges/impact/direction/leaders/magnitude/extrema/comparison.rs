//! One exchange, one window at a time. Compare the size of the largest
//! observed leader gain to the largest loss on any single main card.
//! Static reserve and the conservative vetoes remain separate.
use super::{BTreeSet, CardIndex, Changes, Contrast, Extrema, Ordering, Result, Window, ensure};
use baylee_core::decklimits;

pub(in super::super) mod proposal;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(in super::super::super) enum Relation {
    IncompleteCommand,
    CommandLoss,
    NoCommandGain,
    NoMainMeasurement,
    NoObservedMainLoss,
    GainAgainstLoss(Ordering),
}

#[derive(Debug, PartialEq, Eq)]
struct Description {
    earlier: Relation,
    later: Relation,
    // Both windows share the same missing identities and reasons.
    // Keep them even when a comparison of observed changes is possible.
    extrema: Extrema,
}

fn compare(command: &Window, main: &Window, complete: bool) -> Result<Relation> {
    if !complete {
        return Ok(Relation::IncompleteCommand);
    }
    if !command.losses.is_empty() {
        return Ok(Relation::CommandLoss);
    }
    // Entries within each extremum are tied by exact fraction comparison.
    let Some(&gain) = command.gains.values().next() else {
        return Ok(Relation::NoCommandGain);
    };
    if let Some(&loss) = main.losses.values().next() {
        return Ok(Relation::GainAgainstLoss(gain.compare_size(loss)?));
    }
    Ok(if main.unchanged.is_empty() && main.gains.is_empty() {
        Relation::NoMainMeasurement
    } else {
        Relation::NoObservedMainLoss
    })
}

impl Contrast<Changes> {
    fn describe(&self, registered: &[CardIndex]) -> Result<Description> {
        // A missing partner row is malformed input, unlike a registered
        // partner whose payment cannot be measured.
        ensure!((1..=decklimits::MAX_COMMANDERS).contains(&registered.len()));
        let ids = registered.iter().copied().collect::<BTreeSet<_>>();
        ensure!(ids.len() == registered.len() && ids.iter().eq(self.command.keys()));
        let extrema = self.extrema()?;
        let complete = extrema.command.missing.is_empty();
        Ok(Description {
            earlier: compare(&extrema.command.earlier, &extrema.main.earlier, complete)?,
            later: compare(&extrema.command.later, &extrema.main.later, complete)?,
            extrema,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::super::{BTreeMap, Delta, Effect, Equal, Greater, Less};
    use super::*;
    use Relation::*;
    use baylee_core::generated::index::{
        COUNTERSPELL, ESIOR_WARDWING_FAMILIAR as ESIOR, KARN_SILVER_GOLEM as KARN,
        KEDISS_EMBERCLAW_FAMILIAR as KEDISS, LIGHTNING_BOLT as BOLT,
    };

    fn delta(direction: Ordering, changed_hits: u128, possible: u128) -> Delta {
        Delta {
            direction,
            changed_hits,
            possible,
        }
    }

    fn measured(earlier: Delta, later: Delta) -> Effect<Changes> {
        Effect::Measured {
            reserve: Equal,
            draws: Changes { earlier, later },
        }
    }

    #[test]
    fn compare_each_largest_change_independently_and_retain_missing_cards() -> Result<()> {
        let a = delta(Greater, 1, 3);
        let b = delta(Greater, 1, 5);
        let mut row = Contrast {
            command: BTreeMap::from([(ESIOR, measured(a, b)), (KEDISS, measured(b, a))]),
            main: BTreeMap::from([
                (BOLT, measured(delta(Less, 1, 4), delta(Less, 1, 4))),
                (COUNTERSPELL, measured(delta(Less, 2, 5), delta(Less, 1, 6))),
                (KARN, Effect::StaticOnly(Some(Less))),
            ]),
        };
        let result = row.describe(&[ESIOR, KEDISS])?;
        assert_eq!(result, row.describe(&[KEDISS, ESIOR])?);
        assert_eq!(result.earlier, GainAgainstLoss(Less));
        assert_eq!(result.later, GainAgainstLoss(Greater));
        assert_eq!(
            result.extrema.main.missing[&KARN],
            Effect::StaticOnly(Some(Less))
        );
        // Later, 1/3 is greater than either single loss but smaller
        // than their sum. The latter is not a comparison we make.
        let equal = delta(Less, u128::MAX / 3, u128::MAX);
        row.main.insert(COUNTERSPELL, measured(equal, equal));
        let tied = row.describe(&[ESIOR, KEDISS])?;
        assert_eq!(tied.earlier, GainAgainstLoss(Equal));
        assert_eq!(tied.later, GainAgainstLoss(Equal));
        Ok(())
    }

    #[test]
    fn no_main_draws_differs_from_measured_ties_and_gains() -> Result<()> {
        let gain = delta(Greater, 1, 3);
        let flat = delta(Equal, 0, 3);
        let mut row = Contrast {
            command: BTreeMap::from([(ESIOR, measured(gain, gain))]),
            main: BTreeMap::from([(COUNTERSPELL, Effect::Unconfirmed)]),
        };
        let empty = row.describe(&[ESIOR])?;
        assert_eq!(empty.earlier, NoMainMeasurement);
        assert_eq!(empty.later, NoMainMeasurement);
        row.main.insert(BOLT, measured(flat, gain));
        let observed = row.describe(&[ESIOR])?;
        assert_eq!(observed.earlier, NoObservedMainLoss);
        assert_eq!(observed.later, NoObservedMainLoss);
        assert_eq!(observed.extrema.main.missing, empty.extrema.main.missing);
        Ok(())
    }

    #[test]
    fn one_partner_may_block_only_one_window_or_leave_both_unknown() -> Result<()> {
        let gain = delta(Greater, 1, 2);
        let loss = delta(Less, 1, u128::MAX);
        let flat = delta(Equal, 0, 2);
        let mut row = Contrast {
            command: BTreeMap::from([
                (ESIOR, measured(gain, gain)),
                (KEDISS, measured(loss, flat)),
            ]),
            main: BTreeMap::from([(BOLT, measured(loss, loss))]),
        };
        let partners = &[ESIOR, KEDISS];
        let mixed = row.describe(partners)?;
        assert_eq!(mixed.earlier, CommandLoss);
        assert_eq!(mixed.later, GainAgainstLoss(Greater));
        row.command.insert(ESIOR, measured(gain, flat));
        assert_eq!(row.describe(partners)?.later, NoCommandGain);
        row.command.insert(KEDISS, Effect::Unconfirmed);
        let incomplete = row.describe(partners)?;
        assert_eq!(incomplete.earlier, IncompleteCommand);
        assert_eq!(incomplete.later, IncompleteCommand);
        assert_eq!(
            incomplete.extrema.command.missing[&KEDISS],
            Effect::Unconfirmed
        );
        assert!(row.describe(&[ESIOR, ESIOR]).is_err());
        row.command.remove(&KEDISS);
        assert!(row.describe(partners).is_err());
        Ok(())
    }
}
