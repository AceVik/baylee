//! Jace's Defeat: a blue spell is countered, and a Jace makes you scry.

use super::*;
use baylee_card_testkit::card_tests::legends_kit as kit;
use baylee_core::generated::index;
use kit::{P0, P1};

fn card() -> CardIndex {
    card_index("8ed8e27b-2137-4e19-99bb-5e0d6d32e3af")
}

/// P1 casts `spell` in their own turn and P0 answers with the Defeat; whether
/// it could, and how many cards P0 then scries.
fn answered(spell: CardIndex, mana: &[(ManaColor, u32)]) -> (bool, Option<usize>) {
    let mut e = kit::game_now(SEED, &[], &[], &[card()], &[spell]);
    reach_their_main_phase(&mut e, P1);
    let id = in_hand(&e, P1, spell).unwrap();
    kit::float(&mut e, P1, mana);
    cast_with_floating(&mut e, P1, spell);
    kit::pass_once(&mut e);
    kit::float(&mut e, P0, &[(ManaColor::Blue, 2)]);
    if !kit::castable(&e, P0, card()) {
        return (false, None);
    }
    cast_with_floating(&mut e, P0, card());
    kit::aim(&mut e, &[id], &[]);
    pass_until(&mut e, |e| {
        matches!(e.pending(), Pending::Arrange { .. }) || stack_is_empty(e)
    });
    let mut scried = None;
    if let Pending::Arrange { player, cards, .. } = e.pending().clone() {
        assert_eq!(player, P0);
        scried = Some(cards.len());
        e.apply(player, look_answer(&cards, &[])).unwrap();
        kit::settle(&mut e);
    }
    assert_eq!(kit::zone_of(&e, id), Zone::Graveyard);
    (true, scried)
}

#[test]
fn only_a_jace_makes_you_scry() {
    let three = [(ManaColor::Blue, 3)];
    assert_eq!(answered(index::JACE_BELEREN, &three), (true, Some(2)));
    assert_eq!(
        answered(index::DIVINATION, &three),
        (true, None),
        "blue, no Jace"
    );
}

#[test]
fn a_spell_of_another_colour_is_no_target() {
    let bears = answered(index::GRIZZLY_BEARS, &[(ManaColor::Green, 2)]);
    assert_eq!(bears, (false, None));
}
