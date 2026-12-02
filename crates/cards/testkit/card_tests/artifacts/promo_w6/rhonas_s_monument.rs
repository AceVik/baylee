//! Rhonas's Monument behavioral tests.

#[allow(clippy::wildcard_imports)]
use super::*;

fn rhonas_s_monument() -> CardIndex {
    card_index("b9a7c722-6b24-4383-ac6e-2a30f7834269")
}

fn grizzly_bears() -> CardIndex {
    card_index("14c8f55d-d177-4c25-a931-ebeb9e6062a0")
}

#[test]
fn rhonass_monument_discounts_green_creatures_and_pumps_trample_on_creature_cast() {
    let (p0, p1) = (PlayerId::new(0), PlayerId::new(1));
    let mut engine = Duel::new(SEED, forest())
        .battlefield(0, &[rhonas_s_monument(), llanowar_elves(), forest()])
        .hand(0, &[grizzly_bears()])
        .start();
    keep_mulligans(&mut engine);
    reach_main_phase(&mut engine, p0);

    let elves = on_battlefield(&engine, p0, llanowar_elves()).expect("Elves on board");

    // Tap only the single Forest ({G}); Grizzly Bears ({1}{G}) casts thanks to {1} discount.
    tap_all_mana(&mut engine, p0);
    cast_with_floating(&mut engine, p0, grizzly_bears());
    pass_until(&mut engine, |e| {
        matches!(e.pending(), Pending::ChooseTargets { .. })
    });
    engine
        .apply(
            p0,
            PlayerAction::ChooseTargets {
                objects: vec![elves],
                players: Vec::new(),
            },
        )
        .expect("pump Elves");
    pass_until(&mut engine, stack_is_empty);

    assert!(on_battlefield(&engine, p0, grizzly_bears()).is_some());
    assert_eq!(pt(&engine, elves), (3, 3));
    assert!(keywords(&engine, elves).contains(KeywordSet::TRAMPLE));

    reach_their_main_phase(&mut engine, p1);
    assert_eq!(pt(&engine, elves), (1, 1));
    assert!(!keywords(&engine, elves).contains(KeywordSet::TRAMPLE));
}
