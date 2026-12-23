//! Which cards ask a target question once for each player they name.

use crate::{AbilityDef, Effect, SpellMode, TargetConstraint, TargetReq, TargetSpec};

impl TargetReq {
    /// "For each opponent, up to one target creature that player controls",
    /// "for each player, choose target permanent that player controls": the
    /// players are asked about one after another (CR 601.2c).
    #[must_use]
    pub fn asks_player_by_player(&self) -> bool {
        matches!(self.spec, TargetSpec::ObjectOfEachOpponent(_))
            || self.constraint() == Some(TargetConstraint::OnePerPlayer)
    }
}

impl AbilityDef {
    /// Whether its own first targets, or its `second` and third ones, are
    /// chosen player by player ([`TargetReq::asks_player_by_player`]). `None`
    /// where it has none, or a mode to choose before it has any.
    #[must_use]
    pub fn asks_player_by_player(&self, second: bool) -> Option<bool> {
        let (first, others) = match self {
            Self::Spell {
                targets,
                second_targets,
                third_targets,
                ..
            }
            | Self::Activated {
                targets,
                second_targets,
                third_targets,
                ..
            }
            | Self::ActivatedConditional {
                targets,
                second_targets,
                third_targets,
                ..
            }
            | Self::Triggered {
                targets,
                second_targets,
                third_targets,
                ..
            }
            | Self::Loyalty {
                targets,
                second_targets,
                third_targets,
                ..
            } => (targets, [second_targets, third_targets]),
            Self::SagaChapter { targets, .. } => (targets, [&None, &None]),
            _ => return None,
        };
        if second {
            asks_any(others)
        } else {
            asks_any([first])
        }
    }

    /// Whether a trigger its instructions create chooses targets player by
    /// player.
    #[must_use]
    pub fn trigger_asks_player_by_player(&self) -> bool {
        match self {
            Self::Spell { effects, .. }
            | Self::Activated { effects, .. }
            | Self::ActivatedConditional { effects, .. }
            | Self::Triggered { effects, .. }
            | Self::Loyalty { effects, .. }
            | Self::SagaChapter { effects, .. } => later_asks(effects),
            Self::ModalSpell { modes, .. }
            | Self::ModalActivated { modes, .. }
            | Self::ModalTriggered { modes, .. } => {
                modes.iter().any(SpellMode::trigger_asks_player_by_player)
            }
            _ => false,
        }
    }
}

impl SpellMode {
    /// [`AbilityDef::asks_player_by_player`], of this mode.
    #[must_use]
    pub fn asks_player_by_player(&self, second: bool) -> Option<bool> {
        asks_any([if second {
            &self.second_targets
        } else {
            &self.targets
        }])
    }

    /// [`AbilityDef::trigger_asks_player_by_player`], of this mode.
    #[must_use]
    pub fn trigger_asks_player_by_player(&self) -> bool {
        later_asks(self.effects)
    }
}

/// Whether one of these is asked so, or `None` where none is asked for.
fn asks_any<const N: usize>(reqs: [&Option<TargetReq>; N]) -> Option<bool> {
    reqs.into_iter()
        .flatten()
        .map(TargetReq::asks_player_by_player)
        .reduce(|a, b| a || b)
}

/// Whether a trigger created by these instructions asks so.
fn later_asks(effects: &'static [Effect]) -> bool {
    let mut found = false;
    Effect::walk(effects, &mut 0, &mut |effect| {
        found |= match effect {
            Effect::Reflexive { target, .. } => {
                matches!(target, Some(TargetSpec::ObjectOfEachOpponent(_)))
            }
            Effect::ReflexiveTrigger { targets, .. }
            | Effect::RegisterDelayedTrigger { targets, .. }
            | Effect::WheneverCombatEventThisTurn { targets, .. } => targets
                .as_ref()
                .is_some_and(TargetReq::asks_player_by_player),
            _ => false,
        };
    });
    found
}
