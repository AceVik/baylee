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
    /// Whether it, a mode of it or a trigger its instructions create chooses
    /// targets player by player ([`TargetReq::asks_player_by_player`]).
    #[must_use]
    pub fn asks_player_by_player(&self) -> bool {
        let asks =
            |req: &Option<TargetReq>| req.as_ref().is_some_and(TargetReq::asks_player_by_player);
        match self {
            Self::Spell {
                effects,
                targets,
                second_targets,
                third_targets,
                ..
            }
            | Self::Activated {
                effects,
                targets,
                second_targets,
                third_targets,
                ..
            }
            | Self::ActivatedConditional {
                effects,
                targets,
                second_targets,
                third_targets,
                ..
            }
            | Self::Triggered {
                effects,
                targets,
                second_targets,
                third_targets,
                ..
            }
            | Self::Loyalty {
                effects,
                targets,
                second_targets,
                third_targets,
                ..
            } => {
                asks(targets) || asks(second_targets) || asks(third_targets) || later_asks(effects)
            }
            Self::SagaChapter {
                effects, targets, ..
            } => asks(targets) || later_asks(effects),
            Self::ModalSpell { modes, .. }
            | Self::ModalActivated { modes, .. }
            | Self::ModalTriggered { modes, .. } => modes.iter().any(|mode: &SpellMode| {
                asks(&mode.targets) || asks(&mode.second_targets) || later_asks(mode.effects)
            }),
            _ => false,
        }
    }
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
