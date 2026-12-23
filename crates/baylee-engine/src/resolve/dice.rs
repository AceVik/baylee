//! Dice rolling and `Modifier::RollAdditionalDieIgnoreLowest` (CR 706).

use crate::event::GameEvent;
use crate::state::GameState;
use baylee_cards_dsl::{DiceRollMode, Modifier};
use baylee_core::ids::PlayerId;

/// Aggregated result and per-die statistics of a dice roll instruction (`CR 706.2`).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(crate) struct DiceRollOutcome {
    /// Final modified roll result (`CR 706.2`).
    pub value: u32,
    /// Number of kept natural results that are even.
    pub even: u32,
    /// Number of kept natural results that are odd.
    pub odd: u32,
    /// Number of kept natural results equal to `sides`.
    pub max_face: u32,
    /// Number of distinct values among kept natural results.
    pub distinct: u32,
}

/// Roll `count` `sides`-sided dice for `player` with dynamic modifiers and
/// aggregation `mode` (`CR 706.1–6`).
#[allow(clippy::too_many_lines)]
pub(crate) fn roll_dice_ex(
    state: &mut GameState,
    player: PlayerId,
    count: u32,
    sides: u8,
    add_modifier: u32,
    sub_modifier: u32,
    mode: DiceRollMode,
) -> DiceRollOutcome {
    if count == 0 || sides == 0 {
        return DiceRollOutcome::default();
    }
    let extra = state
        .effects
        .iter()
        .filter(|fx| {
            fx.controller == player
                && matches!(fx.modifier, Modifier::RollAdditionalDieIgnoreLowest)
        })
        .count();
    let total_dice = usize::try_from(count)
        .unwrap_or(usize::MAX)
        .saturating_add(extra);
    let mut rolls: Vec<(u32, bool)> = (0..total_dice)
        .map(|_| ((state.rng.below(u64::from(sides)) as u32) + 1, false))
        .collect();
    // CR 706.6: ignored rolls are considered never to have happened, so they
    // neither contribute to the result nor emit `GameEvent::DiceRolled`.
    for _ in 0..extra {
        if let Some((lowest_idx, _)) = rolls
            .iter()
            .enumerate()
            .filter(|(_, (_, ignored))| !*ignored)
            .min_by_key(|(idx, (value, _))| (*value, *idx))
        {
            rolls[lowest_idx].1 = true;
        }
    }
    if mode == DiceRollMode::Highest
        && let Some((best_idx, _)) = rolls
            .iter()
            .enumerate()
            .filter(|(_, (_, ignored))| !*ignored)
            .max_by_key(|(idx, (value, _))| (*value, std::cmp::Reverse(*idx)))
    {
        for (idx, (_, ignored)) in rolls.iter_mut().enumerate() {
            if idx != best_idx {
                *ignored = true;
            }
        }
    }

    let mut sum = 0_u32;
    let mut min_kept = u32::MAX;
    let mut max_kept = 0_u32;
    let mut kept_count = 0_u32;
    let mut even = 0_u32;
    let mut odd = 0_u32;
    let mut max_face = 0_u32;
    let mut distinct_vals: Vec<u32> = Vec::new();
    let face_count = u32::from(sides);
    for (natural, ignored) in rolls {
        if !ignored {
            state.journal.record(GameEvent::DiceRolled {
                player,
                sides: face_count,
                result: natural,
            });
            sum = sum.saturating_add(natural);
            min_kept = min_kept.min(natural);
            max_kept = max_kept.max(natural);
            kept_count = kept_count.saturating_add(1);
            if natural % 2 == 0 {
                even = even.saturating_add(1);
            } else {
                odd = odd.saturating_add(1);
            }
            if natural == face_count {
                max_face = max_face.saturating_add(1);
            }
            distinct_vals.push(natural);
        }
    }
    distinct_vals.sort_unstable();
    distinct_vals.dedup();
    let distinct = u32::try_from(distinct_vals.len()).unwrap_or(u32::MAX);

    let base = match mode {
        DiceRollMode::Sum | DiceRollMode::Highest => sum,
        DiceRollMode::Difference => {
            if kept_count == 0 {
                0
            } else {
                max_kept.saturating_sub(min_kept)
            }
        }
    };
    let value: u32 = i64::from(base)
        .saturating_add(i64::from(add_modifier))
        .saturating_sub(i64::from(sub_modifier))
        .max(0)
        .try_into()
        .unwrap_or(u32::MAX);
    if kept_count > 0 {
        let max_result = if kept_count == 1 { value } else { max_kept };
        state.journal.record(GameEvent::DiceBatchRolled {
            player,
            total: value,
            max_result,
        });
        state.note_chance(player);
    }
    DiceRollOutcome {
        value,
        even,
        odd,
        max_face,
        distinct,
    }
}

/// Roll `count` `sides`-sided dice for `player`, applying active
/// `Modifier::RollAdditionalDieIgnoreLowest` replacements (CR 706.6),
/// journalling each kept natural roll via `GameEvent::DiceRolled`, and adding
/// `modifier` (clamped at `0`, CR 706.2).
pub(super) fn roll_dice(
    state: &mut GameState,
    player: PlayerId,
    count: u32,
    sides: u8,
    modifier: i8,
) -> u32 {
    let (add_mod, sub_mod) = if modifier >= 0 {
        (u32::from(modifier.unsigned_abs()), 0)
    } else {
        (0, u32::from(modifier.unsigned_abs()))
    };
    roll_dice_ex(
        state,
        player,
        count,
        sides,
        add_mod,
        sub_mod,
        DiceRollMode::Sum,
    )
    .value
}

/// Roll `count` `sides`-sided dice as a permanent enters (`CR 706.7`).
pub(crate) fn roll_dice_for_entry(
    state: &mut GameState,
    player: PlayerId,
    count: u32,
    sides: u8,
) -> u32 {
    roll_dice_ex(state, player, count, sides, 0, 0, DiceRollMode::Sum).value
}
