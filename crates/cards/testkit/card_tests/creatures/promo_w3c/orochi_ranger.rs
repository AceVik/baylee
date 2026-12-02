//! Orochi Ranger — {1}{G} — Creature — Snake Warrior Ranger (2/1)
//! "Whenever this creature deals combat damage to a creature, tap that creature and it
//!  doesn't untap during its controller's next untap step."

#[allow(clippy::wildcard_imports)]
use super::*;
use baylee_card_testkit::card_tests::legends_kit as lk;

fn orochi_ranger() -> CardIndex {
    card_index("6119fe8e-e7e2-4cc1-a44d-fe95a230db80")
}

#[test]
fn orochi_ranger_taps_damaged_creature_and_freezes_its_next_untap_step() {
    let mut e = lk::game(26, &[orochi_ranger()], &[dragon_engine()], &[], &[]);
    let ranger = lk::obj(&e, lk::P0, orochi_ranger());
    let engine = lk::obj(&e, lk::P1, dragon_engine());
    assert!(!lk::tapped(&e, engine));

    let _ = lk::attack(&mut e, &[ranger]);
    lk::block(&mut e, &[(engine, ranger)]);
    lk::through_combat(&mut e);

    assert!(on_battlefield(&e, lk::P1, dragon_engine()).is_some());
    assert!(lk::tapped(&e, engine));

    reach_their_main_phase(&mut e, lk::P1);
    assert!(lk::tapped(&e, engine));

    reach_their_main_phase(&mut e, lk::P0);
    reach_their_main_phase(&mut e, lk::P1);
    assert!(!lk::tapped(&e, engine));
}
