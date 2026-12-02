//! `cards/creatures/promo_w6f/crabapple_cohort.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;
use baylee_card_testkit::card_tests::legends_kit as lk;

fn crabapple_cohort() -> CardIndex {
    card_index("470f0043-3ffe-470b-981f-425f0583a87e")
}

/// Crabapple Cohort ({4}{G} 4/4 Treefolk Warrior):
/// "This creature gets +1/+1 as long as you control another green creature."
#[test]
fn crabapple_cohort_gets_plus_one_only_with_another_green_creature_you_control() {
    let mut e = lk::game(
        SEED,
        &[crabapple_cohort(), gray_ogre()],
        &[grizzly_bears()],
        &[llanowar_elves()],
        &[],
    );
    let cohort = lk::obj(&e, lk::P0, crabapple_cohort());

    // Alone (with a red ally and an opponent's green creature): base 4/4.
    assert_eq!(pt(&e, cohort), (4, 4));

    // Cast Llanowar Elves: now you control another green creature -> 5/5.
    lk::float(&mut e, lk::P0, &[(ManaColor::Green, 1)]);
    cast_with_floating(&mut e, lk::P0, llanowar_elves());
    lk::settle(&mut e);
    let elf = lk::obj(&e, lk::P0, llanowar_elves());
    assert_eq!(pt(&e, cohort), (5, 5));

    // Removing the other green creature reverts it to 4/4.
    kill(&mut e, elf);
    assert_eq!(pt(&e, cohort), (4, 4));
}
