//! "Exile a nonland card from their hand or the chosen creature": one choice
//! over cards an opponent holds and a permanent they have out.

use super::{DecisionContext, Effect, HeuristicAgent, ObjectId, PlayerView};
use baylee_cards_dsl::{ChooseMove, ChooseZone};

/// How much more a permanent weighs than the same card still held: it has
/// been paid for.
const PAID_FOR: i64 = 100;

/// Whether a choice like that, which takes what is chosen away, is among
/// `effects` or inside one of them.
fn asked_by(effects: &[Effect]) -> bool {
    effects.iter().any(|effect| {
        let (one, other) = effect.branches();
        matches!(
            effect,
            Effect::ChooseCard {
                zone: ChooseZone::HandOrTargets(_),
                movement: ChooseMove::Exile,
                ..
            } | Effect::ChooseCardEx {
                zone: ChooseZone::HandOrTargets(_),
                movement: ChooseMove::Exile,
                ..
            }
        ) || asked_by(one)
            || asked_by(other)
    })
}

/// The best an opponent would lose, and nothing where only this side would.
pub(super) fn choose(
    agent: &HeuristicAgent,
    view: &PlayerView,
    options: &[ObjectId],
    context: &DecisionContext<'_>,
) -> Option<Vec<ObjectId>> {
    if !asked_by(context.effects) {
        return None;
    }
    let best = options
        .iter()
        .filter_map(|id| view.object(*id))
        .filter(|object| agent.hostile(object.owner, view.seat))
        .max_by_key(|object| {
            let held = !view.battlefield.iter().any(|o| o.id == object.id);
            (
                crate::tactics::material(object) - if held { PAID_FOR } else { 0 },
                std::cmp::Reverse(object.id),
            )
        });
    Some(best.map(|object| object.id).into_iter().collect())
}
