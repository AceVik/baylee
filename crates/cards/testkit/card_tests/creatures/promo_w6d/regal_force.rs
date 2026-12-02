//! Behavioral tests for Regal Force.

#[allow(clippy::wildcard_imports)]
use super::*;

fn regal_force() -> CardIndex {
    card_index("e264ffe3-0252-49d6-b990-dbb3654325a5")
}

#[test]
fn regal_force_draws_for_each_green_creature_you_control_only() {
    let p0 = PlayerId::new(0);
    let mut engine = Duel::new(SEED, forest())
        .battlefield(
            0,
            &[
                llanowar_elves(),
                gray_ogre(),
                forest(),
                forest(),
                forest(),
                forest(),
                forest(),
                forest(),
                forest(),
            ],
        )
        .battlefield(1, &[llanowar_elves()])
        .hand(0, &[regal_force()])
        .start();
    keep_mulligans(&mut engine);
    reach_main_phase(&mut engine, p0);

    let lib_before = library_size(&engine, p0);
    for land in all_on_battlefield(&engine, p0, forest()) {
        engine
            .apply(p0, PlayerAction::ActivateManaAbility { source: land })
            .unwrap();
    }
    cast_with_floating(&mut engine, p0, regal_force());
    pass_until(&mut engine, stack_is_empty);

    let force = on_battlefield(&engine, p0, regal_force()).expect("regal force on board");
    assert_eq!(pt(&engine, force), (5, 5));

    // Only p0's Llanowar Elves + Regal Force count (2 cards drawn; ignores red Ogre & opp Elf).
    assert_eq!(engine.state().zones.list(ZoneLocation::Hand(p0)).len(), 2);
    assert_eq!(library_size(&engine, p0), lib_before - 2);
}
