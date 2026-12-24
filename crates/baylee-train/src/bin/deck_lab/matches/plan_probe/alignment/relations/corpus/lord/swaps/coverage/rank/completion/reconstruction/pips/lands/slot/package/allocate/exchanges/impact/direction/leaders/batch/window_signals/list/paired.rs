//! Same stripped Commander list across three proposals. Only eligibility
//! and the registered leaders are shared. Never pool observations.
use super::super::super::{CardIndex, Counts, Rule, batch_windows};
use super::super::Axis;
use super::{BTreeSet, List, Result, Signals, decklimits, ensure, summarize};

mod roster;

impl Signals {
    // Alongside any(), which also includes reserve versus draws.
    fn earlier_later(&self) -> bool {
        self.gain_then_loss.contains(&Axis::EarlierLater)
            || self.loss_then_gain.contains(&Axis::EarlierLater)
    }
}

#[derive(Debug, PartialEq, Eq)]
struct Paired {
    even: List,
    pips: List,
    frozen: List,
}

impl Paired {
    fn check(&self, places: u32, registered: usize) -> Result<()> {
        ensure!((1..=decklimits::MAX_COMMANDERS).contains(&registered));
        for row in [&self.even, &self.pips, &self.frozen] {
            match (&self.even, row) {
                (List::Abstained, List::Abstained) => {}
                (List::Forced(first), List::Forced(fill)) => {
                    ensure!(first == fill && places > 0);
                    ensure!(fill.iter().filter(|&&n| n > 0).count() == 1);
                    ensure!(fill.iter().copied().try_fold(0, decklimits::copies)? == places);
                }
                (
                    List::Choice { .. },
                    List::Choice {
                        leaders,
                        known_static,
                        both_windows,
                        command,
                        ..
                    },
                ) => {
                    ensure!(places > 0 && *leaders == registered);
                    ensure!(known_static.min <= known_static.max && known_static.max <= registered);
                    ensure!(both_windows.min <= both_windows.max);
                    ensure!(
                        both_windows.min <= known_static.min
                            && both_windows.max <= known_static.max
                    );
                    ensure!(!command.any() || both_windows.max > 0);
                }
                _ => anyhow::bail!("inconsistent proposal eligibility"),
            }
        }
        Ok(())
    }
}

fn paired(rest: &Counts, places: u32, command: &[CardIndex]) -> Result<Paired> {
    ensure!(command.iter().collect::<BTreeSet<_>>().len() == command.len());
    let run = |rule| summarize(batch_windows(rest, places, command, rule)?.window_signals()?);
    let rows = Paired {
        even: run(Rule::Even)?,
        pips: run(Rule::Pips)?,
        frozen: run(Rule::Frozen)?,
    };
    rows.check(places, command.len())?;
    Ok(rows)
}

#[cfg(test)]
mod tests {
    use super::super::Bounds;
    use super::*;
    use baylee_core::generated::index::{
        COUNTERSPELL, ESIOR_WARDWING_FAMILIAR as ESIOR, KEDISS_EMBERCLAW_FAMILIAR as KEDISS,
        KRENKO_MOB_BOSS as KRENKO, LIGHTNING_BOLT as BOLT, NIV_MIZZET_PARUN as NIV, WASTES,
    };

    #[test]
    fn all_methods_reuse_the_registered_command_and_distinguish_eligibility() -> Result<()> {
        let rest = Counts::from([(COUNTERSPELL, 1), (BOLT, 1), (WASTES, 90)]);
        let rows = paired(&rest, 6, &[ESIOR, KEDISS])?;
        assert_eq!(rows, paired(&rest, 6, &[KEDISS, ESIOR])?);
        assert!(rows.check(6, 1).is_err());
        for row in [rows.even, rows.pips, rows.frozen] {
            let List::Choice {
                leaders,
                both_windows,
                command,
                ..
            } = row
            else {
                anyhow::bail!("missing partner observations")
            };
            assert_eq!(leaders, 2);
            assert_eq!(both_windows, Bounds::new(2));
            assert!(!command.any() && !command.earlier_later());
        }
        let red = Counts::from([(BOLT, 1)]);
        assert_eq!(paired(&red, 0, &[KRENKO])?.even, List::Abstained);
        assert_eq!(
            paired(&red, 98, &[KRENKO])?.even,
            List::Forced([0, 0, 0, 98, 0])
        );
        assert!(paired(&red, 0, &[KRENKO, KRENKO]).is_err());
        Ok(())
    }

    #[test]
    fn the_same_static_leader_can_have_different_coverage_per_proposal() -> Result<()> {
        let rest = Counts::from([(BOLT, 1), (WASTES, 72)]);
        let rows = paired(&rest, 26, &[NIV])?;
        for (row, expected) in [(rows.even, 1), (rows.pips, 0)] {
            let List::Choice {
                known_static,
                both_windows,
                ..
            } = row
            else {
                anyhow::bail!("missing proposal")
            };
            assert_eq!(known_static, Bounds::new(expected));
            assert_eq!(both_windows, Bounds::new(0));
        }
        Ok(())
    }

    #[test]
    fn windows_are_distinct_from_reserve_and_never_merged_between_methods() -> Result<()> {
        let choice = |axis, observed| List::Choice {
            leaders: 2,
            known_static: Bounds {
                min: 0,
                max: observed,
            },
            both_windows: Bounds {
                min: 0,
                max: observed,
            },
            main: Signals {
                loss_then_gain: BTreeSet::from([axis]),
                ..Signals::default()
            },
            command: Signals {
                gain_then_loss: BTreeSet::from([Axis::EarlierLater]),
                ..Signals::default()
            },
        };
        let mut rows = Paired {
            even: choice(Axis::ReserveEarlier, 1),
            pips: choice(Axis::EarlierLater, 2),
            frozen: choice(Axis::ReserveLater, 2),
        };
        rows.check(6, 2)?;
        for (row, windows) in [
            (&rows.even, false),
            (&rows.pips, true),
            (&rows.frozen, false),
        ] {
            let List::Choice { main, command, .. } = row else {
                anyhow::bail!("missing choice")
            };
            assert!(main.any() && command.any() && command.earlier_later());
            assert_eq!(main.earlier_later(), windows);
            assert!(main.gain_then_loss.is_empty() && command.loss_then_gain.is_empty());
        }
        rows.pips = choice(Axis::EarlierLater, 0);
        assert!(rows.check(6, 2).is_err());
        rows.pips = List::Abstained;
        assert!(rows.check(6, 2).is_err());
        Ok(())
    }

    #[test]
    fn equal_slot_counts_cannot_hide_a_different_forced_color() {
        let red = || List::Forced([0, 0, 0, 6, 0]);
        let rows = Paired {
            even: red(),
            pips: red(),
            frozen: List::Forced([0, 6, 0, 0, 0]),
        };
        assert!(rows.check(6, 1).is_err());
    }
}
