//! Synthetic vetoes for one exchange. A candidate is neither a ranked
//! choice nor evidence of improved play. Reasons can overlap.
use super::windows::opposition::Opposition;
use super::{CardIndex, Contrast, Counts, Draws, Effect, Ordering, Result, ensure};
use baylee_core::decklimits;
use std::collections::BTreeSet;

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub(super) enum Zone {
    Command,
    Main,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub(super) enum Reason {
    IncompleteCommand,
    UnknownMainReserve,
    NoCommandWindowGain,
    ReserveLoss(Zone),
    WindowLoss(Zone),
    WithinCardConflict(Zone),
}

#[derive(Debug, PartialEq, Eq)]
pub(super) enum Decision {
    Candidate,
    Abstain(BTreeSet<Reason>),
}

pub(super) fn decide(
    rest: &Counts,
    command: &[CardIndex],
    row: &Contrast<Draws>,
) -> Result<Decision> {
    use Ordering::{Greater, Less};
    use Reason::*;
    use Zone::{Command, Main};

    // Missing identities are malformed input. Missing measurements for
    // registered cards are legitimate observations and remain reportable.
    ensure!((1..=decklimits::MAX_COMMANDERS).contains(&command.len()));
    ensure!(command.iter().copied().collect::<BTreeSet<_>>().len() == command.len());
    ensure!(
        row.command.len() == command.len() && command.iter().all(|id| row.command.contains_key(id))
    );
    ensure!(row.main.keys().eq(rest.keys()));

    let mut reasons = BTreeSet::new();
    let mut gain = false;
    for (zone, cards) in [(Command, &row.command), (Main, &row.main)] {
        for effect in cards.values() {
            if zone == Command && !matches!(effect, Effect::Measured { .. }) {
                reasons.insert(IncompleteCommand);
            }
            let reserve = match *effect {
                Effect::Measured { reserve, draws } => {
                    let windows = [draws.earlier, draws.later];
                    gain |= zone == Command && windows.contains(&Greater);
                    if windows.contains(&Less) {
                        reasons.insert(WindowLoss(zone));
                    }
                    if effect.opposition().is_some_and(Opposition::any) {
                        reasons.insert(WithinCardConflict(zone));
                    }
                    reserve
                }
                Effect::StaticOnly(Some(order)) => order,
                Effect::StaticOnly(None) | Effect::Unconfirmed => {
                    if zone == Main {
                        reasons.insert(UnknownMainReserve);
                    }
                    continue;
                }
                // No printed payment in scope (including retained lands).
                Effect::Outside | Effect::ZeroValue => continue,
            };
            if reserve == Less {
                reasons.insert(ReserveLoss(zone));
            }
        }
    }
    if !gain && !reasons.contains(&IncompleteCommand) {
        reasons.insert(NoCommandWindowGain);
    }
    Ok(if reasons.is_empty() {
        Decision::Candidate
    } else {
        Decision::Abstain(reasons)
    })
}

#[cfg(test)]
mod tests {
    use super::super::{BTreeMap, Rule, assess, compare_windows, leaders};
    use super::*;
    use Decision::{Abstain, Candidate};
    use Ordering::{Equal, Greater, Less};
    use Reason::*;
    use Zone::{Command, Main};
    use baylee_core::generated::index::{
        AZORIUS_CHARM, COUNTERSPELL, ESIOR_WARDWING_FAMILIAR as ESIOR, ISLAND,
        KEDISS_EMBERCLAW_FAMILIAR as KEDISS, MOUNTAIN, TOLABOW_LOCH_RASCAL, WASTES,
    };

    fn measured(reserve: Ordering, earlier: Ordering, later: Ordering) -> Effect<Draws> {
        Effect::Measured {
            reserve,
            draws: Draws { earlier, later },
        }
    }

    #[test]
    fn only_a_command_draw_gain_without_a_loss_can_pass() -> Result<()> {
        let signs = [Less, Equal, Greater];
        for reserve in signs {
            for early in signs {
                for late in signs {
                    let row = Contrast {
                        command: BTreeMap::from([(ESIOR, measured(reserve, early, late))]),
                        main: BTreeMap::from([(COUNTERSPELL, measured(Greater, Greater, Greater))]),
                    };
                    let decision = decide(&Counts::from([(COUNTERSPELL, 1)]), &[ESIOR], &row)?;
                    assert_eq!(
                        decision == Candidate,
                        reserve >= Equal
                            && early >= Equal
                            && late >= Equal
                            && early.max(late) > Equal
                    );
                    if early == Equal && late == Equal && reserve == Greater {
                        assert_eq!(decision, Abstain(BTreeSet::from([NoCommandWindowGain])));
                    }
                    if early == Greater && late == Less && reserve == Equal {
                        assert_eq!(
                            decision,
                            Abstain(BTreeSet::from([
                                WindowLoss(Command),
                                WithinCardConflict(Command)
                            ]))
                        );
                    }
                }
            }
        }
        Ok(())
    }

    #[test]
    fn one_partner_cannot_mask_the_other_or_a_main_loss() -> Result<()> {
        let rest = Counts::from([(COUNTERSPELL, 1)]);
        let partners = [ESIOR, KEDISS];
        let mut row = Contrast {
            command: BTreeMap::from([
                (ESIOR, measured(Equal, Greater, Equal)),
                (KEDISS, measured(Equal, Equal, Equal)),
            ]),
            main: BTreeMap::from([(COUNTERSPELL, measured(Equal, Equal, Equal))]),
        };
        assert_eq!(decide(&rest, &partners, &row)?, Candidate);
        assert_eq!(decide(&rest, &[KEDISS, ESIOR], &row)?, Candidate);
        assert!(decide(&rest, &[ESIOR, ESIOR], &row).is_err());
        assert!(decide(&Counts::from([(AZORIUS_CHARM, 1)]), &partners, &row).is_err());
        assert!(decide(&Counts::new(), &partners, &row).is_err());
        for unknown in [Effect::Unconfirmed, Effect::StaticOnly(None)] {
            row.main.insert(COUNTERSPELL, unknown);
            assert_eq!(
                decide(&rest, &partners, &row)?,
                Abstain(BTreeSet::from([UnknownMainReserve]))
            );
        }
        row.main
            .insert(COUNTERSPELL, measured(Equal, Less, Greater));
        row.command.insert(KEDISS, measured(Less, Equal, Less));
        assert_eq!(
            decide(&rest, &partners, &row)?,
            Abstain(BTreeSet::from([
                ReserveLoss(Command),
                WindowLoss(Command),
                WindowLoss(Main),
                WithinCardConflict(Main)
            ]))
        );
        row.command.insert(KEDISS, Effect::StaticOnly(Some(Equal)));
        row.main
            .insert(COUNTERSPELL, Effect::StaticOnly(Some(Less)));
        assert_eq!(
            decide(&rest, &partners, &row)?,
            Abstain(BTreeSet::from([IncompleteCommand, ReserveLoss(Main)]))
        );
        row.main
            .insert(COUNTERSPELL, Effect::StaticOnly(Some(Equal)));
        row.command.insert(ESIOR, Effect::Unconfirmed);
        assert_eq!(
            decide(&rest, &partners, &row)?,
            Abstain(BTreeSet::from([IncompleteCommand]))
        );
        row.command.remove(&KEDISS);
        assert!(decide(&rest, &partners, &row).is_err());
        Ok(())
    }

    #[test]
    fn extra_island_helps_tolabow_without_a_charm_loss() -> Result<()> {
        let rest = Counts::from([(AZORIUS_CHARM, 1), (WASTES, 93)]);
        let command = &[TOLABOW_LOCH_RASCAL];
        let report = assess(&rest, 5, "commander", command, Rule::Even)?.unwrap();
        let alt = report
            .alternatives
            .iter()
            .find(|alt| alt.exchange.removed == MOUNTAIN && alt.exchange.added == ISLAND)
            .unwrap();
        let before = leaders(&rest, report.fill, command)?;
        let row = compare_windows(&rest, 5, command, &report, alt, &before)?;
        assert_eq!(decide(&rest, command, &row)?, Candidate);
        Ok(())
    }
}
