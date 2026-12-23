//! Thousand-Faced Shadow, played: by ninjutsu it copies another attacker, cast it copies nothing.

use super::*;
use baylee_card_testkit::card_tests::legends_kit as kit;
use kit::{P0, P1};

fn card() -> CardIndex {
    card_index("98636623-bbc6-4935-a2bb-2234691eb6d8")
}

/// "When this creature enters from your hand, if it's attacking, create a token that's a copy of
/// another target attacking creature. The token enters tapped and attacking."
#[test]
fn by_ninjutsu_it_copies_another_attacker() {
    let mut e = kit::game_now(SEED, &[ornithopter(), gray_ogre()], &[], &[card()], &[]);
    let thopter = kit::obj(&e, P0, ornithopter());
    let ogre = kit::obj(&e, P0, gray_ogre());
    kit::attack(&mut e, &[thopter, ogre]);
    kit::block(&mut e, &[]);
    kit::float(&mut e, P0, &[(ManaColor::Blue, 4)]);
    activate(&mut e, P0, card(), 0);
    kit::choose(&mut e, &[thopter]);

    let offered = pass_until_targets(&mut e, P0);
    assert_eq!(offered, vec![ogre], "only another attacking creature");
    kit::aim(&mut e, &[ogre], &[]);
    kit::settle(&mut e);
    kit::through_combat(&mut e);
    assert_eq!(
        kit::life(&e, P1),
        20 - 1 - 2 - 2,
        "the Shadow, the Ogre and its copy hit"
    );
}

#[test]
fn cast_in_the_main_phase_it_is_not_attacking() {
    let mut e = kit::game_now(SEED, &[gray_ogre()], &[], &[card()], &[]);
    kit::float(&mut e, P0, &[(ManaColor::Blue, 1)]);
    cast_with_floating(&mut e, P0, card());
    kit::settle(&mut e);
    assert!(on_battlefield(&e, P0, card()).is_some());
    assert!(stack_is_empty(&e), "nothing triggered");
}
