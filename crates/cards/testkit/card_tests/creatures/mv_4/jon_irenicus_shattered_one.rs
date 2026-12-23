//! Jon Irenicus, Shattered One — {2}{U}{B} — Legendary Creature — Elf Wizard (3/3)
//! A gift that has to fight, and pays you for it.

use super::*;
use baylee_card_testkit::card_tests::legends_kit as kit;
use baylee_core::generated::index;
use kit::{P0, P1};

fn card() -> CardIndex {
    card_index("c5c19d6e-16d5-4d24-be2d-c63646bdf00c")
}

/// The end step trigger: first the opponent, then the creature or none.
#[track_caller]
fn give(e: &mut Engine<RegistryLookup>, creature: &[ObjectId]) {
    pass_until(e, |e| matches!(e.pending(), Pending::ChooseTargets { .. }));
    assert_eq!(e.state().turn.step, Step::End);
    if let Pending::ChooseTargets { player_options, .. } = e.pending()
        && !player_options.is_empty()
    {
        kit::aim(e, &[], &[P1]);
    }
    let Pending::ChooseTargets { min, .. } = e.pending() else {
        panic!("the creature was expected, got {:?}", e.pending())
    };
    assert_eq!(*min, 0, "up to one");
    kit::aim(e, creature, &[]);
    kit::settle(e);
}

/// "At the beginning of your end step, target opponent gains control of up to
/// one target creature you control. Put two +1/+1 counters on it and tap it.
/// It's goaded for the rest of the game and it gains "This creature can't be
/// sacrificed."" and "Whenever a creature you own but don't control attacks,
/// you draw a card."
#[test]
fn the_gift_must_attack_cannot_be_sacrificed_and_draws_for_you() {
    let (bears, rites) = (index::GRIZZLY_BEARS, index::VILLAGE_RITES);
    let mut e = kit::game_now(SEED, &[card(), bears], &[], &[], &[rites]);
    let gift = kit::obj(&e, P0, bears);
    give(&mut e, &[gift]);
    assert_eq!(e.state().object(gift).unwrap().controller, P1);
    assert_eq!(pt(&e, gift), (4, 4));
    assert!(kit::tapped(&e, gift));

    kit::next_main(&mut e, P1);
    kit::float(&mut e, P1, &[(ManaColor::Black, 1)]);
    assert!(!kit::castable(&e, P1, rites), "it can't be sacrificed");
    assert!(kit::attackers_offered(&mut e).contains(&gift));
    let nobody = PlayerAction::DeclareAttackers { attackers: vec![] };
    assert!(e.apply(P1, nobody).is_err(), "it is goaded");
    let held = kit::cards_in_hand(&e, P0);
    let attackers = vec![(gift, Defender::Player(P0))];
    e.apply(P1, PlayerAction::DeclareAttackers { attackers })
        .unwrap();
    kit::settle(&mut e);
    assert_eq!(kit::cards_in_hand(&e, P0), held + 1);
}

/// With no creature named nothing happens, least of all to him.
#[test]
fn without_a_creature_nothing_happens() {
    let mut e = kit::game_now(SEED, &[card()], &[], &[], &[]);
    let jon = kit::obj(&e, P0, card());
    give(&mut e, &[]);
    assert_eq!(pt(&e, jon), (3, 3));
    assert!(!kit::tapped(&e, jon));
    assert_eq!(e.state().object(jon).unwrap().controller, P0);
}
