//! Life-loss replacements apply to results, never to damage amounts.

use super::{DamageWork, GameState, KeywordSet};
use baylee_cards_dsl::Modifier;
use baylee_core::ids::PlayerId;

/// Remaining damage life loss permitted for each life total in this event.
pub(super) struct LifeLossBudgets(Vec<Option<i64>>);

// Both heads draw on the same allowance, including simultaneous lifelink.
fn pool(state: &GameState, player: PlayerId) -> usize {
    usize::from(
        state
            .other_head(player)
            .map_or(player, |other| other.min(player))
            .get(),
    )
}

impl LifeLossBudgets {
    pub(super) fn new(work: &DamageWork, state: &GameState) -> Self {
        let mut budgets: Vec<_> = state
            .players
            .iter()
            .map(|player| {
                floor(state, player.id).map(|minimum| i64::from(player.life) - i64::from(minimum))
            })
            .collect();
        // CR 120.4c–d (2026-09-25), including the Worship/Awe Strike
        // example: simultaneous gains participate in the event's net life
        // change before the floor replaces its life-loss result. Lich's
        // draws are not gains and cannot enlarge this allowance.
        for (player, amount) in work.life_gains.iter().copied().chain(
            work.parts
                .iter()
                .filter(|part| part.keywords.contains(KeywordSet::LIFELINK))
                .map(|part| (part.controller, part.view.amount)),
        ) {
            if !state.has_left(player)
                && !state.life_total_cant_change(player)
                && !state.cant_gain_life(player)
                && !state.life_gain_is_replaced(player)
                && let Some(budget) = &mut budgets[pool(state, player)]
            {
                *budget =
                    budget.saturating_add(i64::from(i32::try_from(amount).unwrap_or(i32::MAX)));
            }
        }
        for budget in budgets.iter_mut().flatten() {
            *budget = (*budget).max(0);
        }
        Self(budgets)
    }

    /// The life this damage costs, with everything that happens instead.
    /// Twice the loss before the floor and not after it: the player who loses
    /// it puts them in order (CR 616.1), and the other order only costs more.
    pub(super) fn loss(&mut self, state: &GameState, player: PlayerId, amount: u32) -> i32 {
        if state.damage_costs_no_life(player) {
            return 0;
        }
        let amount = i32::try_from(amount).unwrap_or(i32::MAX);
        let amount = state.life_lost_instead(player, amount);
        let Some(budget) = &mut self.0[pool(state, player)] else {
            return amount;
        };
        let loss = i64::from(amount).min(*budget);
        *budget -= loss;
        i32::try_from(loss).expect("loss is bounded by an i32 damage result")
    }
}

fn floor(state: &GameState, player: PlayerId) -> Option<i32> {
    state
        .effects
        .iter()
        .filter_map(|effect| {
            let Modifier::DamageLifeLossFloor { players, minimum } = effect.modifier else {
                return None;
            };
            crate::eval::players_for_source(players, state, effect.controller, effect.source)
                .is_some_and(|players| state.affected_head(player, &players))
                .then_some(minimum)
        })
        .max()
}

#[cfg(test)]
#[path = "life_result_tests.rs"]
mod tests;
