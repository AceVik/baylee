//! Effective power used to pay crew, saddle and teamwork, with one reusable
//! effect index. The bonus of `CrewSaddlePowerBonus` is for the first two only.
use crate::{effects, layers::LayerPlan, state::GameState};
use baylee_cards_dsl::{CostPart, Layer, Modifier, TapUse};
use baylee_core::ids::ObjectId;

pub(crate) struct PowerPayment<'a> {
    state: &'a GameState,
    plan: Option<LayerPlan>,
    /// What the creatures are tapped for, when the source is the Vehicle or the
    /// Mount a rule can be about.
    act: Option<TapUse>,
}

impl<'a> PowerPayment<'a> {
    pub(crate) fn new(state: &'a GameState, source: ObjectId, part: &CostPart) -> Self {
        use baylee_core::generated::subtypes::{artifact, creature};
        let named = match part {
            CostPart::Crew(_) => Some((artifact::VEHICLE, TapUse::CrewVehicle)),
            CostPart::Saddle(_) => Some((creature::MOUNT, TapUse::SaddleMount)),
            _ => None,
        };
        let act = named
            .filter(|(subtype, _)| {
                state
                    .object(source)
                    .is_some_and(|o| o.characteristics().subtypes.contains(*subtype))
            })
            .map(|(_, act)| act);
        let relevant = act.is_some()
            && state
                .effects
                .iter()
                .any(|effect| matches!(effect.modifier, Modifier::CrewSaddlePowerBonus(_)));
        Self {
            state,
            plan: relevant.then(|| LayerPlan::build(&state.effects)),
            act,
        }
    }

    pub(crate) fn weight(&self, id: ObjectId) -> i32 {
        let Some(object) = self.state.object(id) else {
            return 0;
        };
        let power = i32::from(object.characteristics().power.unwrap_or(0));
        let (base, by_toughness) = self.act.map_or((power, false), |act| {
            crate::static_rules::tapped_worth(self.state, object, act, power)
        });
        if by_toughness {
            return base;
        }
        let Some(plan) = &self.plan else {
            return base;
        };
        let total = plan.effects_for(&self.state.effects, Layer::Text, id).fold(
            i64::from(base),
            |power, effect| {
                if let Modifier::CrewSaddlePowerBonus(bonus) = effect.modifier
                    && effects::applies_to(self.state, effect, object)
                {
                    power + i64::from(bonus)
                } else {
                    power
                }
            },
        );
        i32::try_from(total.clamp(i64::from(i32::MIN), i64::from(i32::MAX)))
            .expect("clamped power weight")
    }

    /// With no upper count limit, positive contributions are the maximum.
    /// Stop once the threshold is met; negative powers never help feasibility.
    pub(crate) fn can_reach(&self, options: &[ObjectId], target: u8) -> bool {
        let mut remaining = i32::from(target);
        for &id in options {
            if remaining <= 0 {
                return true;
            }
            remaining = remaining.saturating_sub(self.weight(id).max(0));
        }
        remaining <= 0
    }
}
