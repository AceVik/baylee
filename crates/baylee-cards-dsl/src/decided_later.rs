//! Which abilities name their targets first and ask later whether to do
//! anything to them.

use crate::{AbilityDef, Effect, PlayerRel, SpellMode, TargetReq};

impl AbilityDef {
    /// What the ability does and its first targets, or its `second` ones.
    /// `None` where it has no such targets, or a mode to choose before it has
    /// any.
    fn aimed(&self, second: bool) -> Option<(&'static [Effect], &TargetReq)> {
        let (effects, targets, others) = match self {
            Self::Spell {
                effects,
                targets,
                second_targets,
                ..
            }
            | Self::Activated {
                effects,
                targets,
                second_targets,
                ..
            }
            | Self::ActivatedConditional {
                effects,
                targets,
                second_targets,
                ..
            }
            | Self::Triggered {
                effects,
                targets,
                second_targets,
                ..
            }
            | Self::Loyalty {
                effects,
                targets,
                second_targets,
                ..
            } => (effects, targets, second_targets),
            Self::SagaChapter {
                effects, targets, ..
            } => (effects, targets, &None),
            _ => return None,
        };
        let asked = if second { others } else { targets };
        Some((effects, asked.as_ref()?))
    }

    /// The requirement its first targets meet, or its `second` ones.
    #[must_use]
    pub fn target_requirement(&self, second: bool) -> Option<&TargetReq> {
        self.aimed(second).map(|(_, targets)| targets)
    }

    /// Whether all it does waits for its controller's yes as it resolves
    /// ("you may destroy target artifact"), although its targets are named
    /// as it goes on the stack (CR 601.2c, 603.3d, 603.5, 608.2d).
    ///
    /// `second` asks about the targets after its first ones. An ability
    /// without the targets in question is no, and so is one that creates a
    /// trigger with targets of its own ("when you do, …"): that one's are
    /// named after the yes.
    #[must_use]
    pub fn decided_as_it_resolves(&self, second: bool) -> bool {
        self.aimed(second)
            .is_some_and(|(effects, _)| waits(effects))
    }
}

impl SpellMode {
    /// [`AbilityDef::target_requirement`], of this mode.
    #[must_use]
    pub const fn target_requirement(&self, second: bool) -> Option<&TargetReq> {
        if second {
            self.second_targets.as_ref()
        } else {
            self.targets.as_ref()
        }
    }

    /// [`AbilityDef::decided_as_it_resolves`], of this mode.
    #[must_use]
    pub fn decided_as_it_resolves(&self, second: bool) -> bool {
        self.target_requirement(second).is_some() && waits(self.effects)
    }
}

fn waits(effects: &'static [Effect]) -> bool {
    !effects.is_empty() && effects.iter().all(asks_you_first) && !names_later_targets(effects)
}

/// Whether nothing of `effect` happens before "you" said yes.
const fn asks_you_first(effect: &Effect) -> bool {
    matches!(
        effect,
        Effect::MayDo { .. }
            | Effect::MayDoOnceEachTurn { .. }
            | Effect::PlayerMayPayThen {
                player: PlayerRel::You,
                ..
            }
            | Effect::PlayerMayPayManaThen {
                player: PlayerRel::You,
                ..
            }
            | Effect::PlayerMayPayLifeThen {
                player: PlayerRel::You,
                ..
            }
            | Effect::PlayerMayPayCostThen {
                player: PlayerRel::You,
                ..
            }
    )
}

/// Whether a trigger these instructions create names targets of its own.
fn names_later_targets(effects: &'static [Effect]) -> bool {
    let mut found = false;
    Effect::walk(effects, &mut 0, &mut |effect| {
        found |= matches!(
            effect,
            Effect::Reflexive {
                target: Some(_),
                ..
            } | Effect::ReflexiveTrigger {
                targets: Some(_),
                ..
            } | Effect::RegisterDelayedTrigger {
                targets: Some(_),
                ..
            } | Effect::WheneverCombatEventThisTurn {
                targets: Some(_),
                ..
            }
        );
    });
    found
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::prelude::*;

    static ARTIFACT: TargetSpec = TargetSpec::Object(&Filter::ARTIFACT);
    static DESTROY: &[Effect] = &[Effect::destroy(TargetSpec::Object(&Filter::ARTIFACT))];
    static MAY: &[Effect] = &[Effect::MayDo { effects: DESTROY }];
    static MAY_THEN_DRAW: &[Effect] = &[
        Effect::MayDo { effects: DESTROY },
        Effect::DrawCards {
            amount: Amount::Fixed(1),
        },
    ];

    fn triggered(effects: &'static [Effect], targets: Option<TargetReq>) -> AbilityDef {
        triggered!(Trigger::ETB, effects, targets = targets)
    }

    #[test]
    fn only_an_ability_whose_every_part_waits_is_decided_as_it_resolves() {
        let aim = Some(TargetReq::one(ARTIFACT));
        assert!(triggered(MAY, aim).decided_as_it_resolves(false));
        assert!(
            !triggered(MAY, aim).decided_as_it_resolves(true),
            "no such targets"
        );
        assert!(
            !triggered(MAY, None).decided_as_it_resolves(false),
            "no targets"
        );
        assert!(
            !triggered(DESTROY, aim).decided_as_it_resolves(false),
            "no may"
        );
        assert!(
            !triggered(MAY_THEN_DRAW, aim).decided_as_it_resolves(false),
            "the draw happens anyway"
        );
    }
}
