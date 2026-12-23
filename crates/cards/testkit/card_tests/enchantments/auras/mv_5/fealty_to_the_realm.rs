//! Fealty to the Realm: control of the enchanted creature goes with the
//! crown, and it never attacks the Aura's controller.

use super::*;
use baylee_card_testkit::card_tests::legends_kit as kit;
use baylee_core::generated::index;
use kit::{P0, P1};

fn card() -> CardIndex {
    card_index("c0128941-240a-4ca1-9816-b32f47523fdb")
}

#[test]
fn the_monarch_controls_the_creature_whoever_it_is() {
    let own = [index::GRIZZLY_BEARS];
    let mut e = kit::game_now(SEED, &own, &[index::HILL_GIANT], &[card()], &[]);
    let giant = kit::obj(&e, P1, index::HILL_GIANT);
    let bears = kit::obj(&e, P0, index::GRIZZLY_BEARS);
    kit::float(&mut e, P0, &[(ManaColor::Blue, 5)]);
    cast_with_floating(&mut e, P0, card());
    kit::aim(&mut e, &[giant], &[]);
    let owner = |e: &Engine<RegistryLookup>| e.state().object(giant).unwrap().controller;
    pass_until(&mut e, |e| on_battlefield(e, P0, card()).is_some());
    assert_eq!(owner(&e), P1, "nobody is the monarch yet");
    kit::settle(&mut e);
    assert_eq!(e.state().monarch, Some(P0));
    assert_eq!(owner(&e), P0);

    // The Giant came under player 0's control this turn; the next turn
    // belongs to player 1, whose attack with nothing changes no crown.
    kit::next_main(&mut e, P0);
    let offered = kit::attackers_offered(&mut e);
    assert!(offered.contains(&giant) && offered.contains(&bears));
}

/// Combat damage to the monarch moves the crown (CR 726.2), and with it the
/// creature, which must attack then, but not the Aura's controller.
#[test]
fn the_crown_takes_the_creature_along() {
    let theirs = [index::HILL_GIANT, index::GRIZZLY_BEARS];
    let mut e = kit::game_now(SEED, &[], &theirs, &[card()], &[]);
    let giant = kit::obj(&e, P1, index::HILL_GIANT);
    let bears = kit::obj(&e, P1, index::GRIZZLY_BEARS);
    kit::float(&mut e, P0, &[(ManaColor::Blue, 5)]);
    kit::cast_at(&mut e, P0, card(), &[giant], &[]);
    kit::next_main(&mut e, P1);
    let offered = kit::attackers_offered(&mut e);
    assert!(offered.contains(&bears) && !offered.contains(&giant));
    e.apply(
        P1,
        PlayerAction::DeclareAttackers {
            attackers: vec![(bears, Defender::Player(P0))],
        },
    )
    .unwrap();
    pass_until(&mut e, |e| e.state().monarch == Some(P1));
    assert_eq!(e.state().object(giant).unwrap().controller, P1);
    kit::next_main(&mut e, P0);
    kit::next_main(&mut e, P1);
    let offered = kit::attackers_offered(&mut e);
    assert!(
        !offered.contains(&giant),
        "the Aura's controller is the only one to attack"
    );
}
