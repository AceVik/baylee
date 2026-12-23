//! "Exile any number of black cards from your graveyard with fifteen or more
//! black mana symbols among their mana costs" (`CostPart::ExileForSymbols`).
//!
//! The question states no sum. It asks for as many cards as are needed at
//! least, and an answer that falls short is kept and the rest asked for, so
//! that no choice that reaches the number is ever refused, however many cards
//! it names.
use super::ObjectId;
use crate::state::GameState;
use baylee_cards_dsl::CostPart;
use baylee_core::color::ColorSet;

/// How many symbols that count `cards` have together.
pub(crate) fn among(state: &GameState, part: &CostPart, cards: &[ObjectId]) -> u32 {
    let CostPart::ExileForSymbols { color, .. } = part else {
        return 0;
    };
    let color = ColorSet::from_slice(&[*color]);
    cards
        .iter()
        .filter_map(|&id| state.object(id))
        .map(|card| crate::eval::mana_symbols_of(card, color))
        .fold(0, u32::saturating_add)
}

/// Whether `cards` are enough. Any other part has nothing to count.
pub(crate) fn enough(state: &GameState, part: &CostPart, cards: &[ObjectId]) -> bool {
    match part {
        CostPart::ExileForSymbols { least, .. } => among(state, part, cards) >= u32::from(*least),
        _ => true,
    }
}

/// The last of `answers`, taken back out, where it falls short of its part.
pub(crate) fn take_short(
    state: &GameState,
    parts: &[CostPart],
    answers: &mut Vec<Vec<ObjectId>>,
) -> Vec<ObjectId> {
    let short = answers.last().is_some_and(|cards| {
        super::asking_parts(parts)
            .nth(answers.len() - 1)
            .is_some_and(|part| !enough(state, part, cards))
    });
    if short {
        answers.pop().unwrap_or_default()
    } else {
        Vec::new()
    }
}

/// The fewest of `options` that make up what `have` is short of; `None` when
/// all of them together do not.
pub(crate) fn fewest(
    state: &GameState,
    part: &CostPart,
    have: &[ObjectId],
    options: &[ObjectId],
) -> Option<usize> {
    let CostPart::ExileForSymbols { least, .. } = part else {
        return Some(1);
    };
    let mut missing = u32::from(*least).saturating_sub(among(state, part, have));
    let mut each: Vec<u32> = options
        .iter()
        .map(|&id| among(state, part, &[id]))
        .collect();
    each.sort_unstable_by(|a, b| b.cmp(a));
    let mut taken = 0;
    for symbols in each {
        if missing == 0 {
            break;
        }
        missing = missing.saturating_sub(symbols);
        taken += 1;
    }
    (missing == 0).then_some(taken)
}
