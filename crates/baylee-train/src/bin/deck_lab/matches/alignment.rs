//! Registered decks are in canonical order. One replacement can shift most
//! of the slots. Engine setup creates main-deck objects in submitted order,
//! then shuffles the slot sequence. Align before that shuffle, without
//! consulting the seed, so a change only displaces the replaced copies.

use baylee_cards::decks::DeckCard;

/// Reserve matching copies first, then fill holes in canonical order. The
/// lists contain at most 250 cards and this runs only once per comparison.
pub(super) fn align(base: &[DeckCard], trial: &mut [DeckCard]) -> Option<usize> {
    if base.len() != trial.len() {
        return None;
    }
    let mut remaining = trial.to_vec();
    let mut holes = Vec::new();
    for (old, slot) in base.iter().zip(trial) {
        if let Some(at) = remaining.iter().position(|card| card == old) {
            *slot = remaining.remove(at);
        } else {
            holes.push(slot);
        }
    }
    let aligned = base.len() - holes.len();
    for (slot, card) in holes.into_iter().zip(remaining) {
        *slot = card;
    }
    Some(aligned)
}

#[cfg(test)]
mod tests {
    use super::*;
    use baylee_cards::decks::by_name;

    #[test]
    fn a_replacement_does_not_shift_the_remaining_copies() {
        let card = |name| DeckCard::plain(by_name(name).unwrap());
        let base = ["Forest", "Forest", "Island", "Island", "Swamp"].map(card);
        let mut trial = ["Plains", "Island", "Island", "Swamp", "Forest"].map(card);
        let original = trial.clone();
        assert_eq!(align(&base[..4], &mut trial), None);
        assert_eq!(trial, original);
        assert_eq!(align(&base, &mut trial), Some(4));
        assert_eq!(
            trial,
            ["Forest", "Plains", "Island", "Island", "Swamp"].map(card)
        );
    }
}
