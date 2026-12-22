//! `cards/creatures/mv_2/leeching_licid.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;
use baylee_card_testkit::card_tests::legends_kit as lk;
use baylee_card_testkit::card_tests::licid_kit;
fn leeching_licid() -> CardIndex {
    card_index("bcb5af89-a304-4de0-86af-b3f4cfabafc4")
}

/// The Licid's own sentences, and "At the beginning of the upkeep of enchanted
/// creature's controller, this creature deals 1 damage to that player": the
/// opponent whose creature it enchants loses 1 in their upkeep, nobody in the
/// Licid's controller's, and nobody once the effect has ended. Below revision
/// 6 the Licid was a body.
#[test]
fn leeching_licid_drains_the_controller_of_the_creature_it_enchants() {
    let black = [(ManaColor::Black, 1)];
    licid_kit::lifecycle(leeching_licid(), &black, &black, lk::P1, |_, _, _| {});

    let mut e = lk::game_now(SEED, &[leeching_licid()], &[gray_ogre()], &[], &[]);
    let lives = |e: &Engine<RegistryLookup>| (lk::life(e, lk::P0), lk::life(e, lk::P1));
    let ogre = lk::obj(&e, lk::P1, gray_ogre());
    let licid = licid_kit::enchant(&mut e, leeching_licid(), &black, ogre);
    reach_their_main_phase(&mut e, lk::P1);
    assert_eq!(lives(&e), (20, 19));
    reach_their_main_phase(&mut e, lk::P0);
    assert_eq!(lives(&e), (20, 19), "that player's upkeep only");
    lk::float(&mut e, lk::P0, &black);
    let action = licid_kit::end_offer(&e, licid).expect("the effect may be ended");
    e.apply(lk::P0, PlayerAction::TakeGrantedAction { id: action })
        .unwrap();
    reach_their_main_phase(&mut e, lk::P1);
    assert_eq!(lives(&e), (20, 19), "a creature drains nobody");

    assert!(lk::offers_no_ability_at(5, leeching_licid()));
}
