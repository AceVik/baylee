//! A loyalty cost of "−X" (CR 107.3a, 601.2b, 606.4): X is announced before
//! the targets, up to the loyalty there is.
#[allow(clippy::wildcard_imports)] // shared ability vocabulary
use super::*;

impl<L: CardLookup, D: crate::engine::LoopDetection> Engine<L, D> {
    /// The loyalty `printed` takes or gives, where the X of "−X" is what was
    /// announced and 0 before that: what can be activated at all can be
    /// activated for 0.
    pub(super) fn printed_loyalty_cost(&self, printed: i8) -> i8 {
        if printed == AbilityDef::LOYALTY_MINUS_X {
            -i8::try_from(self.activation_x.unwrap_or(0)).unwrap_or(i8::MAX)
        } else {
            printed
        }
    }

    /// Asks for the X of a "−X" loyalty ability whose cost at X = 0 is
    /// `at_zero`, where `loyalty` counters stand on the source. False when
    /// there is no X to ask for, or it has been announced.
    pub(super) fn announce_loyalty_x(
        &mut self,
        player: PlayerId,
        source: ObjectId,
        ability_index: u32,
        loyalty: u16,
        at_zero: i8,
    ) -> bool {
        if self.activation_x.is_some()
            || !matches!(
                self.activation_definition(source, ability_index),
                Some(AbilityDef::Loyalty {
                    cost: AbilityDef::LOYALTY_MINUS_X,
                    ..
                })
            )
        {
            return false;
        }
        let max = (i32::from(loyalty) + i32::from(at_zero)).clamp(0, i32::from(i8::MAX));
        let max = self.targets_for_loyalty_x(player, source, ability_index, max.unsigned_abs());
        self.pending_plan = Some(PlanKind::ChooseActivationX {
            source,
            ability_index,
        });
        self.pending = Pending::ChooseNumber {
            player,
            min: 0,
            max,
            reason: crate::choice::NumberPrompt::X,
        };
        self.awaiting_answer = true;
        true
    }

    /// The greatest X up to `most` for which "X target ..." finds X targets:
    /// a greater one could be announced, and the ability would then be taken
    /// back (CR 601.2c, 601.2e).
    fn targets_for_loyalty_x(
        &self,
        player: PlayerId,
        source: ObjectId,
        ability_index: u32,
        most: u32,
    ) -> u32 {
        let Some(AbilityDef::Loyalty {
            targets: Some(req), ..
        }) = self.activation_definition(source, ability_index)
        else {
            return most;
        };
        if req.bounds(1).0 == req.bounds(0).0 {
            return most;
        }
        let context = self.ability_rule_context(source, ability_index);
        let wall_only = self.activation_wall_only(source, ability_index);
        (0..=most)
            .rev()
            .find(|&x| {
                let objects = eval::target_options_in_domain(
                    &req.spec,
                    &self.state,
                    player,
                    context,
                    Some(x),
                    wall_only,
                );
                let players =
                    eval::target_player_options_from(&self.state, &req.spec, player, context);
                objects.len() + players.len() >= req.bounds(x).0 as usize
            })
            .unwrap_or(0)
    }
}
