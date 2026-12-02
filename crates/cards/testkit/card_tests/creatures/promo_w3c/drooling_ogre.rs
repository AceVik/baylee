//! Drooling Ogre — {1}{R} — Creature — Ogre (3/3)
//! "Whenever a player casts an artifact spell, that player gains control of this creature."

#[allow(clippy::wildcard_imports)]
use super::*;
use baylee_card_testkit::card_tests::legends_kit as lk;

fn drooling_ogre() -> CardIndex {
    card_index("97b37822-b030-4792-bcd7-c84499f51b18")
}

fn welding_jar() -> CardIndex {
    card_index("e4a6c421-bef1-4360-a2dc-ae9c61d86b2f")
}

fn iron_myr() -> CardIndex {
    card_index("6c5cbab6-ee27-46f5-97a7-df85698d1e9f")
}

#[test]
fn drooling_ogre_changes_control_indefinitely_when_a_player_casts_an_artifact() {
    let mut e = lk::game(
        7,
        &[drooling_ogre()],
        &[],
        &[lightning_bolt(), welding_jar()],
        &[iron_myr()],
    );
    let ogre = lk::obj(&e, lk::P0, drooling_ogre());
    assert_eq!(e.state().object(ogre).unwrap().controller, lk::P0);

    lk::float(&mut e, lk::P0, &[(ManaColor::Red, 1)]);
    lk::cast_at(&mut e, lk::P0, lightning_bolt(), &[], &[lk::P1]);
    assert_eq!(e.state().object(ogre).unwrap().controller, lk::P0);

    reach_their_main_phase(&mut e, lk::P1);
    lk::float(&mut e, lk::P1, &[(ManaColor::Colorless, 2)]);
    cast_with_floating(&mut e, lk::P1, iron_myr());
    lk::settle(&mut e);
    assert_eq!(e.state().object(ogre).unwrap().controller, lk::P1);

    reach_their_main_phase(&mut e, lk::P0);
    assert_eq!(e.state().object(ogre).unwrap().controller, lk::P1);

    cast_with_floating(&mut e, lk::P0, welding_jar());
    lk::settle(&mut e);
    assert_eq!(e.state().object(ogre).unwrap().controller, lk::P0);
}
