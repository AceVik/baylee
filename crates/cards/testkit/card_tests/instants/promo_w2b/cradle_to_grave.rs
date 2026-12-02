//! `cards/instants/promo_w2b/cradle_to_grave.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;
use baylee_card_testkit::card_tests::legends_kit as lk;

fn cradle_to_grave() -> CardIndex {
    card_index("a86f9b53-ff44-4b08-a8e9-beef73595de1")
}

#[test]
fn cradle_to_grave_destroys_only_nonblack_creature_that_entered_this_turn() {
    let mut engine = lk::game(
        SEED,
        &[],
        &[grizzly_bears()],
        &[cradle_to_grave()],
        &[gray_ogre(), scathe_zombies()],
    );
    let old_bears = lk::obj(&engine, lk::P1, grizzly_bears());

    // Advance to P1's main phase (Turn 2) and cast Gray Ogre (nonblack) and Scathe Zombies (black).
    reach_their_main_phase(&mut engine, lk::P1);
    lk::float(
        &mut engine,
        lk::P1,
        &[(ManaColor::Red, 3), (ManaColor::Black, 3)],
    );
    cast_with_floating(&mut engine, lk::P1, gray_ogre());
    lk::settle(&mut engine);
    cast_with_floating(&mut engine, lk::P1, scathe_zombies());
    lk::settle(&mut engine);

    let new_ogre = lk::obj(&engine, lk::P1, gray_ogre());
    let new_zombie = lk::obj(&engine, lk::P1, scathe_zombies());

    pass_until(
        &mut engine,
        |e| matches!(e.pending(), Pending::Priority { player, .. } if *player == lk::P0),
    );
    lk::float(&mut engine, lk::P0, &[(ManaColor::Black, 2)]);
    cast_with_floating(&mut engine, lk::P0, cradle_to_grave());
    let Pending::ChooseTargets { options, .. } = engine.pending().clone() else {
        panic!("expected creature target choice");
    };
    assert!(options.contains(&new_ogre));
    assert!(
        !options.contains(&old_bears),
        "creature from an earlier turn is excluded"
    );
    assert!(
        !options.contains(&new_zombie),
        "black creature entered this turn is excluded"
    );
    lk::aim(&mut engine, &[new_ogre], &[]);
    pass_until(&mut engine, stack_is_empty);

    assert!(in_graveyard(&engine, lk::P1, gray_ogre()).is_some());
    assert!(on_battlefield(&engine, lk::P1, grizzly_bears()).is_some());
    assert!(on_battlefield(&engine, lk::P1, scathe_zombies()).is_some());
}
