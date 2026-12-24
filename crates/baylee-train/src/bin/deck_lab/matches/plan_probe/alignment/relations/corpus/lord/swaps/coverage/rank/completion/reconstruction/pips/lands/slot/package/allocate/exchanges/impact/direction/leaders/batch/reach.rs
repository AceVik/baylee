//! One presence per list, rule and observation. Form conflicts within a
//! single exchange before taking the union across the verified batch.
use super::super::{Direction, Effect, Ordering, conflicts::conflicts};
use super::{BTreeSet, Batch, CardIndex, Contrast, Counts, Result, Rule, batch};

mod summary;

pub(super) use summary::{Kind, fixture, preflight};

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
enum Observation {
    StaticLeader,
    StaticReserveChange,
    MeasuredLeader,
    MeasuredReserveChange,
    DrawChange,
    AnyLeaderChange,
    UnconfirmedLeader,
    UnconfirmedStaticLeader,
    OutsideLeader,
    ZeroValueLeader,
    MainGainLeaderLoss,
    LeaderGainMainLoss,
    BetweenLeaders,
    WithinLeader,
    WithinMainCard,
}

use Observation::*;

#[derive(Debug, PartialEq, Eq)]
enum Reach {
    Abstained,
    Forced,
    Choice(BTreeSet<Observation>),
}

fn include(seen: &mut BTreeSet<Observation>, row: &Contrast) {
    for effect in row.command.values() {
        let category = match *effect {
            Effect::StaticOnly(Some(order)) => {
                if order != Ordering::Equal {
                    seen.extend([StaticReserveChange, AnyLeaderChange]);
                }
                StaticLeader
            }
            Effect::Measured { reserve, draws } => {
                if reserve != Ordering::Equal {
                    seen.extend([MeasuredReserveChange, AnyLeaderChange]);
                }
                if draws != Direction::Unchanged {
                    seen.extend([DrawChange, AnyLeaderChange]);
                }
                MeasuredLeader
            }
            Effect::Unconfirmed => UnconfirmedLeader,
            Effect::StaticOnly(None) => UnconfirmedStaticLeader,
            Effect::Outside => OutsideLeader,
            Effect::ZeroValue => ZeroValueLeader,
        };
        seen.insert(category);
    }
    let c = conflicts(row);
    for (present, observation) in [
        (c.main_gain_command_loss, MainGainLeaderLoss),
        (c.command_gain_main_loss, LeaderGainMainLoss),
        (c.command.between_cards(), BetweenLeaders),
        (c.command.within_card(), WithinLeader),
        (c.main.within_card(), WithinMainCard),
    ] {
        if present {
            seen.insert(observation);
        }
    }
}

fn reach(rest: &Counts, places: u32, command: &[CardIndex], rule: Rule) -> Result<Reach> {
    Ok(match batch(rest, places, command, rule)? {
        Batch::Abstained => Reach::Abstained,
        Batch::Forced(_) => Reach::Forced,
        Batch::Choice { rows, .. } => {
            let mut seen = BTreeSet::new();
            for (_, row) in rows {
                include(&mut seen, &row);
            }
            Reach::Choice(seen)
        }
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use baylee_core::generated::index::{
        COUNTERSPELL, ESIOR_WARDWING_FAMILIAR as ESIOR, KEDISS_EMBERCLAW_FAMILIAR as KEDISS,
        KRENKO_MOB_BOSS as KRENKO, LIGHTNING_BOLT as BOLT, NIV_MIZZET_PARUN as NIV, WASTES,
    };
    use std::collections::BTreeMap;

    #[test]
    fn two_swaps_and_two_partners_still_count_as_one_list_per_rule() -> Result<()> {
        let rest = Counts::from([(COUNTERSPELL, 1), (BOLT, 1), (WASTES, 90)]);
        for rule in [Rule::Even, Rule::Pips, Rule::Frozen] {
            assert_eq!(
                reach(&rest, 6, &[ESIOR, KEDISS], rule)?,
                Reach::Choice(BTreeSet::from([
                    MeasuredLeader,
                    MeasuredReserveChange,
                    DrawChange,
                    AnyLeaderChange,
                    MainGainLeaderLoss,
                    LeaderGainMainLoss,
                    BetweenLeaders,
                ]))
            );
        }
        let red = Counts::from([(BOLT, 1)]);
        assert_eq!(reach(&red, 0, &[KRENKO], Rule::Even)?, Reach::Abstained);
        assert_eq!(reach(&red, 98, &[KRENKO], Rule::Even)?, Reach::Forced);
        Ok(())
    }

    #[test]
    fn static_loss_and_unconfirmed_comparison_stay_distinct() -> Result<()> {
        let rest = Counts::from([(COUNTERSPELL, 1), (BOLT, 1), (WASTES, 91)]);
        assert_eq!(
            reach(&rest, 6, &[NIV], Rule::Even)?,
            Reach::Choice(BTreeSet::from([
                StaticLeader,
                StaticReserveChange,
                AnyLeaderChange,
                MainGainLeaderLoss,
            ]))
        );
        let small = Counts::from([(COUNTERSPELL, 1), (WASTES, 96)]);
        assert_eq!(
            reach(&small, 2, &[NIV], Rule::Even)?,
            Reach::Choice(BTreeSet::from([UnconfirmedStaticLeader]))
        );
        Ok(())
    }

    #[test]
    fn opposite_changes_in_different_swaps_are_not_a_conflict() {
        let mut seen = BTreeSet::new();
        let measured = |draws| Effect::Measured {
            reserve: Ordering::Equal,
            draws,
        };
        for draws in [Direction::Gain, Direction::Loss] {
            include(
                &mut seen,
                &Contrast {
                    main: BTreeMap::from([(BOLT, measured(draws))]),
                    command: BTreeMap::from([(ESIOR, measured(draws))]),
                },
            );
        }
        assert_eq!(
            seen,
            BTreeSet::from([MeasuredLeader, DrawChange, AnyLeaderChange])
        );
        include(
            &mut seen,
            &Contrast {
                main: BTreeMap::from([(BOLT, measured(Direction::Tradeoff))]),
                command: BTreeMap::from([(ESIOR, measured(Direction::Tradeoff))]),
            },
        );
        assert!(seen.contains(&WithinLeader) && seen.contains(&WithinMainCard));
        assert!(!seen.contains(&BetweenLeaders));
    }
}
