//! Dragon Man: as strong as the greatest thing you built, and back for a card.

use super::*;
use baylee_card_testkit::card_tests::legends_kit as kit;
use baylee_core::generated::index;
use kit::P0;

const MAN: CardIndex = index::DRAGON_MAN_REFORMED_ROBOT;
const STONE: CardIndex = index::MIND_STONE;
const TIDINGS: CardIndex = index::TIDINGS;
const SERRA: CardIndex = index::SERRA_ANGEL;

/// "Dragon Man's power is equal to the greatest mana value among noncreature
/// permanents you control and noncreature cards in your graveyard": no
/// creature counts, nor what the other seat has.
#[test]
fn his_power_is_the_greatest_noncreature_mana_value() {
    let mut e = kit::game_now(
        SEED,
        &[MAN, STONE, SERRA],
        &[index::GILDED_LOTUS],
        &[TIDINGS, SERRA],
        &[],
    );
    let man = kit::obj(&e, P0, MAN);
    assert_eq!(pt(&e, man), (2, 5));
    kit::into_graveyard(&mut e, P0, SERRA);
    assert_eq!(pt(&e, man), (2, 5));
    kit::into_graveyard(&mut e, P0, TIDINGS);
    assert_eq!(pt(&e, man), (5, 5));
}

/// "You may cast this card from your graveyard by discarding a card in
/// addition to paying its other costs."
#[test]
fn he_comes_back_for_his_cost_and_a_card() {
    let mut e = kit::game_now(SEED, &[], &[], &[MAN, TIDINGS], &[]);
    let man = kit::into_graveyard(&mut e, P0, MAN);
    let tidings = in_hand(&e, P0, TIDINGS).unwrap();
    kit::float(&mut e, P0, &[(ManaColor::White, 2), (ManaColor::Blue, 2)]);
    e.apply(P0, PlayerAction::CastSpell { card: man }).unwrap();
    kit::resolve_with(&mut e, &[tidings]);
    assert_eq!(kit::zone_of(&e, man), Zone::Battlefield);
    assert_eq!(kit::zone_of(&e, tidings), Zone::Graveyard);
    assert_eq!((pt(&e, man), kit::pool_total(&e, P0)), ((5, 5), 0));
}

/// Without a card to discard he stays where he is.
#[test]
fn an_empty_hand_does_not_bring_him_back() {
    let mut e = kit::game_now(SEED, &[], &[], &[MAN], &[]);
    let man = kit::into_graveyard(&mut e, P0, MAN);
    kit::float(&mut e, P0, &[(ManaColor::White, 2), (ManaColor::Blue, 2)]);
    let Pending::Priority { legal, .. } = e.pending() else {
        panic!("priority expected, got {:?}", e.pending());
    };
    assert!(!legal.castable.contains(&man));
}
