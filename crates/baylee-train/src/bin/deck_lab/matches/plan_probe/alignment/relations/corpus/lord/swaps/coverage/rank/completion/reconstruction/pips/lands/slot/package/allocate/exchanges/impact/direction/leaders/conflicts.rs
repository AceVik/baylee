//! Opposing observations in a single exchange. A card may appear on
//! both sides. No weighting by copies, compensation or recommendation.
use super::{BTreeMap, CardIndex, Contrast, Direction, Effect, Ordering};
use std::collections::BTreeSet;

mod reverse;

#[derive(Debug, PartialEq, Eq)]
enum Gap {
    Outside,
    ZeroValue,
    Unconfirmed,
    StaticOnly,
    StaticUnconfirmed,
}

#[derive(Debug, Default, PartialEq, Eq)]
pub(super) struct Zone {
    gains: BTreeSet<CardIndex>,
    losses: BTreeSet<CardIndex>,
    // Missing either a confirmed comparison or the two draw windows.
    // This also records cards outside the spell model, including lands.
    incomplete: BTreeMap<CardIndex, Gap>,
}

impl Zone {
    fn read(rows: &BTreeMap<CardIndex, Effect>) -> Self {
        let mut zone = Self::default();
        for (&id, effect) in rows {
            let gap = match effect {
                Effect::Outside => Some(Gap::Outside),
                Effect::ZeroValue => Some(Gap::ZeroValue),
                Effect::Unconfirmed => Some(Gap::Unconfirmed),
                Effect::StaticOnly(None) => Some(Gap::StaticUnconfirmed),
                Effect::StaticOnly(Some(_)) => Some(Gap::StaticOnly),
                Effect::Measured { .. } => None,
            };
            if let Some(reason) = gap {
                zone.incomplete.insert(id, reason);
            }
            let (reserve, draws) = match *effect {
                Effect::Measured { reserve, draws } => (reserve, draws),
                Effect::StaticOnly(Some(order)) => (order, Direction::Unchanged),
                Effect::StaticOnly(None)
                | Effect::Outside
                | Effect::ZeroValue
                | Effect::Unconfirmed => {
                    continue;
                }
            };
            if reserve == Ordering::Greater
                || matches!(draws, Direction::Gain | Direction::Tradeoff)
            {
                zone.gains.insert(id);
            }
            if reserve == Ordering::Less || matches!(draws, Direction::Loss | Direction::Tradeoff) {
                zone.losses.insert(id);
            }
        }
        zone
    }

    pub(super) fn within_card(&self) -> bool {
        !self.gains.is_disjoint(&self.losses)
    }

    pub(super) fn between_cards(&self) -> bool {
        self.gains
            .iter()
            .any(|gain| self.losses.iter().any(|loss| gain != loss))
    }
}

#[derive(Debug, PartialEq, Eq)]
pub(super) struct Conflicts {
    pub(super) main: Zone,
    pub(super) command: Zone,
    pub(super) main_gain_command_loss: bool,
    pub(super) command_gain_main_loss: bool,
}

pub(super) fn conflicts(input: &Contrast) -> Conflicts {
    let main = Zone::read(&input.main);
    let command = Zone::read(&input.command);
    Conflicts {
        main_gain_command_loss: !main.gains.is_empty() && !command.losses.is_empty(),
        command_gain_main_loss: !command.gains.is_empty() && !main.losses.is_empty(),
        main,
        command,
    }
}

#[cfg(test)]
mod tests {
    use super::super::{Counts, Result, Rule, contrast};
    use super::*;
    use baylee_core::generated::index::{
        COUNTERSPELL, ISAMARU_HOUND_OF_KONDA as WHITE, ISLAND, KRENKO_MOB_BOSS as RED,
        LIGHTNING_BOLT as BOLT, MOUNTAIN, NIV_MIZZET_PARUN as NIV, WASTES,
    };

    #[test]
    fn gains_and_losses_survive_a_partial_leader_observation() -> Result<()> {
        let rest = Counts::from([(COUNTERSPELL, 1), (BOLT, 1), (WASTES, 91)]);
        let c = conflicts(&contrast(&rest, 6, &[NIV], Rule::Even, ISLAND, MOUNTAIN)?);
        assert!(c.main.between_cards() && !c.main.within_card());
        assert_eq!(c.main.gains, BTreeSet::from([BOLT]));
        assert_eq!(c.main.losses, BTreeSet::from([COUNTERSPELL]));
        assert_eq!(c.main.incomplete, BTreeMap::from([(WASTES, Gap::Outside)]));
        assert_eq!(
            c.command.incomplete,
            BTreeMap::from([(NIV, Gap::StaticOnly)])
        );
        assert_eq!(c.command.losses, BTreeSet::from([NIV]));
        assert!(c.main_gain_command_loss && !c.command_gain_main_loss);
        assert!(!c.command.between_cards() && !c.command.within_card());
        Ok(())
    }

    #[test]
    fn opposite_leaders_are_separate_from_opposition_within_one_card() {
        // Synthetic observations only, independent of partnership legality.
        let measured = |reserve, draws| Effect::Measured { reserve, draws };
        for mixed in [
            measured(Ordering::Less, Direction::Gain),
            measured(Ordering::Greater, Direction::Loss),
            measured(Ordering::Equal, Direction::Tradeoff),
        ] {
            let c = conflicts(&Contrast {
                main: BTreeMap::from([(BOLT, mixed)]),
                command: BTreeMap::from([
                    (WHITE, measured(Ordering::Equal, Direction::Gain)),
                    (RED, measured(Ordering::Less, Direction::Unchanged)),
                ]),
            });
            assert!(c.main.within_card() && !c.main.between_cards());
            assert!(c.command.between_cards() && !c.command.within_card());
            assert!(c.main_gain_command_loss && c.command_gain_main_loss);
            assert!(c.main.incomplete.is_empty() && c.command.incomplete.is_empty());
        }
    }

    #[test]
    fn missing_observations_do_not_create_opposition() {
        for (partial, gap) in [
            (Effect::Outside, Gap::Outside),
            (Effect::ZeroValue, Gap::ZeroValue),
            (Effect::Unconfirmed, Gap::Unconfirmed),
            (Effect::StaticOnly(None), Gap::StaticUnconfirmed),
            (Effect::StaticOnly(Some(Ordering::Equal)), Gap::StaticOnly),
        ] {
            let c = conflicts(&Contrast {
                main: BTreeMap::from([(BOLT, partial)]),
                command: BTreeMap::from([(NIV, Effect::StaticOnly(Some(Ordering::Greater)))]),
            });
            assert_eq!(c.main.incomplete, BTreeMap::from([(BOLT, gap)]));
            assert!(c.main.gains.is_empty() && c.main.losses.is_empty());
            assert_eq!(c.command.gains, BTreeSet::from([NIV]));
            assert_eq!(
                c.command.incomplete,
                BTreeMap::from([(NIV, Gap::StaticOnly)])
            );
            assert!(!c.main_gain_command_loss && !c.command_gain_main_loss);
        }
    }
}
