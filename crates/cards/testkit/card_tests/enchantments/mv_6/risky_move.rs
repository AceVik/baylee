//! Risky Move, played: it goes round the table, and whoever gets it from another player may lose a creature by it.

use super::*;
use baylee_card_testkit::card_tests::legends_kit as kit;
use kit::{P0, P1};

fn card() -> CardIndex {
    card_index("1a4c03ab-519a-4840-893a-769dfc5cf161")
}

#[test]
fn it_changes_hands_each_upkeep_and_a_lost_flip_takes_a_creature() {
    let (mut won, mut lost) = (0, 0);
    for seed in 1..40 {
        let mut e = kit::game_now(seed, &[gray_ogre()], &[grizzly_bears()], &[card()], &[]);
        let bears = kit::obj(&e, P1, grizzly_bears());
        kit::float(&mut e, P0, &[(ManaColor::Red, 6)]);
        kit::cast_at(&mut e, P0, card(), &[], &[]);
        let id = kit::obj(&e, P0, card());
        pass_until(&mut e, |e| {
            e.state().turn.active == P1 && e.state().turn.step == Step::Upkeep
        });
        kit::resolve_with(&mut e, &[bears]);
        let holder = |e: &Engine<RegistryLookup>, id| e.state().object(id).unwrap().controller;
        assert_eq!(holder(&e, id), P1, "that player gains control of it");
        if holder(&e, bears) == P0 {
            lost += 1
        } else {
            won += 1
        }
        if won > 0 && lost > 0 {
            return;
        }
    }
    panic!("one side of the coin never fell: {won} won, {lost} lost");
}

#[test]
fn your_own_upkeep_with_it_in_hand_changes_nothing() {
    let mut e = kit::game_now(SEED, &[card(), gray_ogre()], &[], &[], &[]);
    let [id, ogre] = [card(), gray_ogre()].map(|c| kit::obj(&e, P0, c));
    pass_until(&mut e, |e| {
        e.state().turn.active == P1 && e.state().turn.phase == Phase::FirstMain
    });
    assert_eq!(e.state().object(id).unwrap().controller, P1);
    pass_until(&mut e, |e| {
        e.state().turn.active == P0 && e.state().turn.step == Step::Upkeep
    });
    kit::resolve_with(&mut e, &[ogre]);
    assert_eq!(
        e.state().object(id).unwrap().controller,
        P0,
        "back again, and a flip for the Ogre"
    );
}
