//! "Counter that spell or ability unless its controller pays …" about one
//! that is no longer there to be countered.
//!
//! Ward asks for its price when it resolves, not when it triggers. Two warded
//! creatures targeted by one spell are two triggers, and after the first has
//! countered the spell the second names nothing (`CR 702.21a`, `CR 701.6a`):
//! it has nothing to counter, so nobody owes anything.
use super::Resolution;
use crate::choice::Pending;
use crate::state::GameState;
use crate::zone::Zone;
use baylee_cards_dsl::{Effect, PlayerRel};
use baylee_core::ids::ObjectId;

/// Whether `op` asks the controller of what it is about to pay, and does
/// nothing but counter that object when they do not.
pub(crate) fn counters_unless_paid(op: &Effect) -> bool {
    let (player, unpaid) = match op {
        Effect::PlayerMayPayOr { player, effect, .. }
        | Effect::PlayerMayPayLifeOr { player, effect, .. }
        | Effect::PlayerMaySacrificeNOr { player, effect, .. }
        | Effect::PlayerMayPayCostOr { player, effect, .. }
        | Effect::PlayerMayPayManaOr { player, effect, .. }
        | Effect::PlayerMayWaterbendOr { player, effect, .. }
        | Effect::PlayerMayGetPoisonOr { player, effect, .. } => (*player, *effect),
        Effect::PlayerMayPayManaAndLifeEachThenElse {
            player,
            paid: [],
            unpaid: [effect],
            ..
        } => (*player, effect),
        _ => return false,
    };
    player == PlayerRel::ControllerOfTarget
        && (matches!(
            unpaid,
            Effect::CounterTargetSpellOrAbility | Effect::CounterTargetSpell
        ) || counters_unless_paid(unpaid))
}

/// One instruction, but for a price nobody owes any more.
pub(super) fn exec(state: &mut GameState, res: &mut Resolution, op: Effect) -> Option<Pending> {
    if nothing_left_to_counter(state, res, &op) {
        return None;
    }
    super::exec(state, res, op)
}

/// Whether `op` is such a price for something that has left the stack.
///
/// From rules revision 7. Below it the player was asked for each trigger, and
/// one more refusal "countered" the card in the graveyard once more.
fn nothing_left_to_counter(state: &GameState, res: &Resolution, op: &Effect) -> bool {
    // COMPAT(rules_revision 7): below it the price was asked all the same.
    state.rules_revision >= 7
        && counters_unless_paid(op)
        && !res
            .targets
            .iter()
            .any(|&target| still_on_stack(state, res, target))
}

/// Whether the object this resolution is about is on the stack and is still
/// the one it was about: a card cast again since is a new object (`CR 400.7`).
pub(super) fn still_on_stack(state: &GameState, res: &Resolution, target: ObjectId) -> bool {
    state.object(target).is_some_and(|object| {
        object.zone == Zone::Stack
            && (0..)
                .map_while(|index| state.recorded_target_reference(res.on_stack, false, index))
                .find(|reference| reference.object == target)
                .is_none_or(|reference| reference.version == object.version)
    })
}
