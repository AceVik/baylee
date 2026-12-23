//! The Tarrasque, played: cast, it attacks at once and fights; put onto the battlefield it has no haste.

use super::*;
use baylee_card_testkit::card_tests::legends_kit as kit;
use baylee_core::generated::index;
use kit::{P0, P1};

fn card() -> CardIndex {
    card_index("bfd66214-e576-4a7e-8559-4e4e51d56b98")
}

#[test]
fn cast_it_has_haste_and_fights_as_it_attacks() {
    let mut e = kit::game_now(SEED, &[gray_ogre()], &[serra_angel()], &[card()], &[]);
    let angel = kit::obj(&e, P1, serra_angel());
    kit::float(&mut e, P0, &[(ManaColor::Green, 9)]);
    cast_with_floating(&mut e, P0, card());
    kit::settle(&mut e);
    let tarrasque = kit::obj(&e, P0, card());
    assert!(keywords(&e, tarrasque).contains(baylee_cards_dsl::KeywordSet::HASTE));
    kit::attackers_offered(&mut e);
    e.apply(
        P0,
        PlayerAction::DeclareAttackers {
            attackers: vec![(tarrasque, Defender::Player(P1))],
        },
    )
    .unwrap();
    assert_eq!(
        pass_until_targets(&mut e, P0),
        vec![angel],
        "a creature the defender controls"
    );
    kit::aim(&mut e, &[angel], &[]);
    kit::settle(&mut e);
    assert_eq!(kit::zone_of(&e, angel), Zone::Graveyard);
    assert_eq!(kit::damage_on(&e, tarrasque), 4, "the Angel hit back");
}

#[test]
fn ward_ten_counters_a_bolt() {
    let mut e = kit::game_now(SEED, &[], &[], &[card()], &[index::TERROR]);
    kit::float(&mut e, P0, &[(ManaColor::Green, 9)]);
    cast_with_floating(&mut e, P0, card());
    kit::settle(&mut e);
    let tarrasque = kit::obj(&e, P0, card());
    kit::to_step(&mut e, P1, Step::End);
    kit::float(&mut e, P1, &[(ManaColor::Black, 2)]);
    kit::cast_at(&mut e, P1, index::TERROR, &[tarrasque], &[]);
    assert_eq!(
        kit::zone_of(&e, tarrasque),
        Zone::Battlefield,
        "ten mana were not there"
    );
}

#[test]
fn not_cast_it_has_neither() {
    let e = kit::game_now(SEED, &[card()], &[], &[], &[]);
    let tarrasque = kit::obj(&e, P0, card());
    assert!(!keywords(&e, tarrasque).contains(baylee_cards_dsl::KeywordSet::HASTE));
}
