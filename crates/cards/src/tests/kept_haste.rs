//! The end of a haste that a token copy gains, as the cards print it.

use super::*;

/// "Gains haste until end of turn" ends with the turn. The scripts of these two
/// leave the end out, and `scriptgen/copy_haste.rs` alone would read a haste
/// that stays; the printed text decides.
#[test]
fn haste_printed_until_end_of_turn_ends_with_the_turn() {
    for name in ["Molten Duplication", "Devastating Onslaught"] {
        let index = decks::by_name(name).expect("a card of the pool");
        let def = by_index(index).expect("a compiled card");
        let said = format!("{:?}", def.abilities);
        assert!(said.contains("haste_until_eot: true"), "{name}: {said}");
        assert!(!said.contains("Indefinitely"), "{name}: {said}");
    }
}
