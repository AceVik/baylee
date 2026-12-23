//! Danny Pink, played: a pupil's first counter of the turn is a card.

use super::*;
use baylee_card_testkit::card_tests::legends_kit as kit;
use baylee_core::generated::index;
use kit::P0;

fn card() -> CardIndex {
    card_index("92cda790-7907-47d1-8e5a-d3364c1e881f")
}

#[test]
fn a_creature_mentored_draws_a_card_once_a_turn() {
    let mut e = kit::game_now(
        SEED,
        &[card(), gray_ogre()],
        &[],
        &[index::BATTLEGROWTH, index::BATTLEGROWTH],
        &[],
    );
    let danny = kit::obj(&e, P0, card());
    let ogre = kit::obj(&e, P0, gray_ogre());
    kit::attack(&mut e, &[danny, ogre]);
    let hand = kit::cards_in_hand(&e, P0);
    kit::aim(&mut e, &[ogre], &[]);
    kit::settle(&mut e);
    assert_eq!(
        counters_on(&e, ogre, baylee_cards_dsl::CounterKind::P1P1),
        1,
        "mentored"
    );
    assert_eq!(kit::cards_in_hand(&e, P0), hand + 1);
    kit::float(&mut e, P0, &[(ManaColor::Green, 2)]);
    kit::cast_at(&mut e, P0, index::BATTLEGROWTH, &[ogre], &[]);
    assert_eq!(
        kit::cards_in_hand(&e, P0),
        hand,
        "the second time this turn: only the card was spent"
    );
    kit::cast_at(&mut e, P0, index::BATTLEGROWTH, &[danny], &[]);
    assert_eq!(kit::cards_in_hand(&e, P0), hand, "he has it too");
}
