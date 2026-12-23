//! `cards/creatures/mv_2/stinging_licid.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;
use baylee_card_testkit::card_tests::legends_kit as lk;
use baylee_card_testkit::card_tests::licid_kit;
fn stinging_licid() -> CardIndex {
    card_index("c6e48eaf-02f8-43b3-90bf-970d4e412fa6")
}

/// The Licid's own sentences (this one costs {1}{U} and ends for {U}), and
/// "Whenever enchanted creature becomes tapped, this creature deals 2 damage
/// to that creature's controller": the opponent's enchanted Ogre stings them
/// as it attacks, another creature becoming tapped does not. Below revision 6
/// the Licid was a body.
#[test]
fn stinging_licid_hurts_the_controller_when_the_enchanted_creature_taps() {
    let cost = [(ManaColor::Blue, 1), (ManaColor::Colorless, 1)];
    licid_kit::lifecycle(
        stinging_licid(),
        &cost,
        &[(ManaColor::Blue, 1)],
        lk::P0,
        |_, _, _| {},
    );

    for enchanted_attacks in [true, false] {
        let mut e = lk::game_now(
            SEED,
            &[stinging_licid()],
            &[gray_ogre(), baylee_core::generated::index::HILL_GIANT],
            &[],
            &[],
        );
        let ogre = lk::obj(&e, lk::P1, gray_ogre());
        let giant = lk::obj(&e, lk::P1, baylee_core::generated::index::HILL_GIANT);
        licid_kit::enchant(&mut e, stinging_licid(), &cost, ogre);
        reach_their_main_phase(&mut e, lk::P1);
        let attacker = if enchanted_attacks { ogre } else { giant };
        lk::attack(&mut e, &[attacker]);
        assert!(lk::tapped(&e, attacker));
        let theirs = if enchanted_attacks { 18 } else { 20 };
        assert_eq!((lk::life(&e, lk::P0), lk::life(&e, lk::P1)), (20, theirs));
    }

    assert!(lk::offers_no_ability_at(5, stinging_licid()));
}
