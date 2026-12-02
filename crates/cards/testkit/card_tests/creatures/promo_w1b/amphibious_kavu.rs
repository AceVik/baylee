//! `crates/cards/sets/2001/src/pls/amphibious_kavu.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;
use baylee_card_testkit::card_tests::legends_kit as lk;
use baylee_core::generated::index;

fn amphibious_kavu() -> CardIndex {
    card_index("9c9b1871-e776-4373-ba89-e009131cb6f7")
}

/// Amphibious Kavu ({2}{G} 2/2 Kavu):
/// "Whenever this creature blocks or becomes blocked by one or more blue
/// and/or black creatures, this creature gets +3/+3 until end of turn."
#[test]
fn amphibious_kavu_triggers_once_for_multiple_blue_or_black_blockers() {
    let mut e = lk::game(
        SEED,
        &[amphibious_kavu()],
        &[index::MERFOLK_OF_THE_PEARL_TRIDENT, index::SCATHE_ZOMBIES],
        &[],
        &[],
    );
    let kavu = lk::obj(&e, lk::P0, amphibious_kavu());
    let merfolk = lk::obj(&e, lk::P1, index::MERFOLK_OF_THE_PEARL_TRIDENT);
    let zombies = lk::obj(&e, lk::P1, index::SCATHE_ZOMBIES);

    let _ = lk::attack(&mut e, &[kavu]);
    lk::block(&mut e, &[(merfolk, kavu), (zombies, kavu)]);
    lk::settle(&mut e);

    // "One or more" triggers exactly once -> +3/+3 (5/5), not +6/+6 (8/8).
    assert_eq!(pt(&e, kavu), (5, 5));

    // Divide 5 combat damage across the two blockers (2 + 3 kills both).
    pass_until(&mut e, |e| {
        matches!(e.pending(), Pending::ChooseNumber { .. })
    });
    e.apply(lk::P0, PlayerAction::ChooseNumber(2)).unwrap();
    lk::through_combat(&mut e);

    assert!(in_graveyard(&e, lk::P1, index::MERFOLK_OF_THE_PEARL_TRIDENT).is_some());
    assert!(in_graveyard(&e, lk::P1, index::SCATHE_ZOMBIES).is_some());
    assert!(on_battlefield(&e, lk::P0, amphibious_kavu()).is_some());
    assert_eq!(pt(&e, kavu), (5, 5), "pump lasts until end of turn");

    reach_their_main_phase(&mut e, lk::P1);
    assert_eq!(pt(&e, kavu), (2, 2), "pump expires at end of turn");
}

/// Blocking a black creature grants +3/+3, whereas blocking a green creature
/// does not trigger the ability.
#[test]
fn amphibious_kavu_pumps_when_blocking_black_but_not_green() {
    // Blocks black 2/2 Scathe Zombies -> becomes 5/5 and survives.
    let mut e_black = lk::game(
        SEED,
        &[amphibious_kavu()],
        &[index::SCATHE_ZOMBIES],
        &[],
        &[],
    );
    let kavu_b = lk::obj(&e_black, lk::P0, amphibious_kavu());
    let zombies = lk::obj(&e_black, lk::P1, index::SCATHE_ZOMBIES);
    reach_their_main_phase(&mut e_black, lk::P1);
    let _ = lk::attack(&mut e_black, &[zombies]);
    lk::block(&mut e_black, &[(kavu_b, zombies)]);
    lk::through_combat(&mut e_black);

    assert!(in_graveyard(&e_black, lk::P1, index::SCATHE_ZOMBIES).is_some());
    assert!(on_battlefield(&e_black, lk::P0, amphibious_kavu()).is_some());
    assert_eq!(pt(&e_black, kavu_b), (5, 5));

    // Blocks green 2/2 Grizzly Bears -> stays 2/2 and both creatures die.
    let mut e_green = lk::game(
        SEED,
        &[amphibious_kavu()],
        &[index::GRIZZLY_BEARS],
        &[],
        &[],
    );
    let kavu_g = lk::obj(&e_green, lk::P0, amphibious_kavu());
    let bears = lk::obj(&e_green, lk::P1, index::GRIZZLY_BEARS);
    reach_their_main_phase(&mut e_green, lk::P1);
    let _ = lk::attack(&mut e_green, &[bears]);
    lk::block(&mut e_green, &[(kavu_g, bears)]);
    lk::through_combat(&mut e_green);

    assert!(in_graveyard(&e_green, lk::P0, amphibious_kavu()).is_some());
    assert!(in_graveyard(&e_green, lk::P1, index::GRIZZLY_BEARS).is_some());
}
