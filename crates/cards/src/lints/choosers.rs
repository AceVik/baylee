//! Targets somebody else than the controller names (`TargetReq::chooser`),
//! only where the engine puts the question to them.

use super::*;
use crate::dsl::effect::TargetReq;
use baylee_cards_dsl::TargetChooser;

/// What one requirement may say of who names it.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Asked {
    /// A trigger's first targets, as it goes on the stack.
    TriggerFirst,
    /// A trigger's second targets.
    TriggerSecond,
    /// An activation's first targets.
    ActivatedFirst,
    /// An activation's second targets.
    ActivatedSecond,
    /// Any others: a spell's, a third group's, a mode's.
    ControllerOnly,
}

fn requirement_fault(asked: Asked, req: TargetReq) -> Option<&'static str> {
    let theirs = matches!(req.spec, TargetSpec::ObjectOfEventPlayer(_));
    let fits = match req.chooser {
        TargetChooser::Controller | TargetChooser::ConstrainedController(_) => return None,
        _ if asked == Asked::ControllerOnly => false,
        TargetChooser::Opponent => match asked {
            Asked::TriggerFirst => !theirs,
            Asked::TriggerSecond => false,
            _ => true,
        },
        TargetChooser::EventPlayer | TargetChooser::DefendingPlayer => {
            matches!(asked, Asked::TriggerFirst | Asked::TriggerSecond)
        }
        TargetChooser::FirstTargetController => {
            matches!(asked, Asked::TriggerSecond | Asked::ActivatedSecond)
        }
    };
    (!fits).then_some("has a target named by somebody the engine doesn't ask there")
}

/// Whether every target of `ability` is asked of the player it says, and how
/// not.
pub(super) fn chooser_fault(ability: &AbilityDef) -> Option<&'static str> {
    use Asked::*;
    let reqs = match ability {
        AbilityDef::Triggered {
            targets,
            second_targets,
            third_targets,
            ..
        } => vec![
            (TriggerFirst, *targets),
            (TriggerSecond, *second_targets),
            (ControllerOnly, *third_targets),
        ],
        AbilityDef::Activated {
            targets,
            second_targets,
            third_targets,
            ..
        }
        | AbilityDef::ActivatedConditional {
            targets,
            second_targets,
            third_targets,
            ..
        } => vec![
            (ActivatedFirst, *targets),
            (ActivatedSecond, *second_targets),
            (ControllerOnly, *third_targets),
        ],
        AbilityDef::Spell {
            targets,
            second_targets,
            third_targets,
            ..
        }
        | AbilityDef::Loyalty {
            targets,
            second_targets,
            third_targets,
            ..
        } => vec![
            (ControllerOnly, *targets),
            (ControllerOnly, *second_targets),
            (ControllerOnly, *third_targets),
        ],
        AbilityDef::ModalSpell { modes, .. }
        | AbilityDef::Modal { modes, .. }
        | AbilityDef::ModalTriggered { modes, .. }
        | AbilityDef::ModalActivated { modes, .. } => modes
            .iter()
            .flat_map(|mode| [mode.targets, mode.second_targets])
            .map(|req| (ControllerOnly, req))
            .collect(),
        _ => Vec::new(),
    };
    reqs.into_iter()
        .find_map(|(asked, req)| requirement_fault(asked, req?))
}
