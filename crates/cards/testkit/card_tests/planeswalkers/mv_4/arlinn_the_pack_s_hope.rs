//! Arlinn, the Pack's Hope, played: flash and a counter by day, a Werewolf by night.

use super::*;
use baylee_card_testkit::card_tests::legends_kit as kit;
use baylee_core::generated::index;
use kit::{P0, P1};

fn card() -> CardIndex {
    card_index("f227ce07-7e96-4a36-ab7c-9be6e777d649")
}

#[test]
fn until_your_next_turn_creatures_have_flash_and_enter_larger() {
    let mut e = kit::game_now(
        SEED,
        &[card()],
        &[],
        &[gray_ogre(), index::HILL_GIANT, index::ELITE_VANGUARD],
        &[],
    );
    kit::use_ability(&mut e, P0, card(), 0, &[], &[]);
    kit::float(&mut e, P0, &[(ManaColor::Red, 3)]);
    cast_with_floating(&mut e, P0, gray_ogre());
    kit::settle(&mut e);
    assert_eq!(
        pt(&e, kit::obj(&e, P0, gray_ogre())),
        (3, 3),
        "one additional +1/+1 counter"
    );

    kit::to_step(&mut e, P0, Step::Upkeep);
    assert_eq!(e.state().turn.active, P1);
    kit::float(&mut e, P0, &[(ManaColor::Red, 4)]);
    assert!(
        kit::castable(&e, P0, index::HILL_GIANT),
        "as though it had flash"
    );
    cast_with_floating(&mut e, P0, index::HILL_GIANT);
    kit::settle(&mut e);
    assert_eq!(pt(&e, kit::obj(&e, P0, index::HILL_GIANT)), (4, 4));

    pass_until(&mut e, |e| {
        e.state().turn.active == P0
            && e.state().turn.step == Step::Upkeep
            && matches!(e.pending(), Pending::Priority { player, .. } if *player == P0)
    });
    kit::float(&mut e, P0, &[(ManaColor::White, 1)]);
    assert!(
        !kit::castable(&e, P0, index::ELITE_VANGUARD),
        "your next turn has begun"
    );
}

#[test]
fn three_loyalty_is_two_wolves() {
    let mut e = kit::game_now(SEED, &[card()], &[], &[], &[]);
    kit::use_ability(&mut e, P0, card(), 1, &[], &[]);
    let wolves = tokens_of(&e, P0);
    assert_eq!(wolves.len(), 2);
    assert!(wolves.iter().all(|&w| pt(&e, w) == (2, 2)));
}

/// A turn without spells brings the night, and with it the other face.
fn at_night() -> (Engine<RegistryLookup>, ObjectId) {
    let mut e = kit::game_now(SEED, &[card()], &[], &[], &[]);
    let arlinn = kit::obj(&e, P0, card());
    kit::next_main(&mut e, P0);
    assert_eq!(
        e.state().object(arlinn).unwrap().face_index,
        1,
        "it became night"
    );
    (e, arlinn)
}

#[test]
fn at_night_arlinn_makes_mana() {
    let (mut e, _) = at_night();
    kit::use_ability(&mut e, P0, card(), 0, &[], &[]);
    assert_eq!(kit::pool_of(&e, P0, ManaColor::Red), 1);
    assert_eq!(kit::pool_of(&e, P0, ManaColor::Green), 1);
}

#[test]
fn at_night_arlinn_fights_as_a_werewolf() {
    let (mut e, arlinn) = at_night();
    kit::use_ability(&mut e, P0, card(), 1, &[], &[]);
    assert_eq!(pt(&e, arlinn), (5, 5));
    let now = e.state().object(arlinn).unwrap().characteristics().types;
    assert!(now.contains(TypeSet::CREATURE) && !now.contains(TypeSet::PLANESWALKER));
    let offer = kit::attack(&mut e, &[arlinn]);
    assert!(offer.is_empty(), "nobody can block");
    kit::block(&mut e, &[]);
    kit::through_combat(&mut e);
    assert_eq!(kit::life(&e, P1), 15);
}
