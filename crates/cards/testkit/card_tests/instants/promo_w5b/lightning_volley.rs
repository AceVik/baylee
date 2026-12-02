//! `Lightning Volley` — `{3}{R}` instant.

#[allow(clippy::wildcard_imports)]
use super::*;

fn lightning_volley() -> CardIndex {
    card_index("93b6083b-f49a-4641-b76f-8ccbec22f91d")
}

/// Oracle: "Until end of turn, creatures you control gain \"{T}: This creature deals 1 damage to any target.\""
#[test]
fn lightning_volley_grants_ping_ability_only_until_eot() {
    let (p0, p1) = (PlayerId::new(0), PlayerId::new(1));
    let mut engine = Duel::new(SEED, mountain())
        .hand(0, &[lightning_volley()])
        .battlefield(
            0,
            &[
                mountain(),
                mountain(),
                mountain(),
                mountain(),
                index::GRIZZLY_BEARS,
                index::ELITE_VANGUARD,
            ],
        )
        .battlefield(1, &[index::LLANOWAR_ELVES])
        .start();
    keep_mulligans(&mut engine);
    reach_main_phase(&mut engine, p0);
    partials_w1b_kit::walk_to_next_own_main(&mut engine, p0);

    let bears = on_battlefield(&engine, p0, index::GRIZZLY_BEARS).unwrap();
    let vanguard = on_battlefield(&engine, p0, index::ELITE_VANGUARD).unwrap();
    let opp_elves = on_battlefield(&engine, p1, index::LLANOWAR_ELVES).unwrap();

    cast_from_hand(&mut engine, p0, lightning_volley());
    pass_until(&mut engine, stack_is_empty);

    assert!(!partials_w1b_kit::offered(&engine, bears).is_empty());
    assert!(!partials_w1b_kit::offered(&engine, vanguard).is_empty());
    assert!(partials_w1b_kit::offered(&engine, opp_elves).is_empty());

    // Ping opponent's 1/1 Llanowar Elves with Bears, and ping P1 directly with Vanguard.
    partials_w1b_kit::activate_object(&mut engine, p0, bears, 0);
    aim_at(&mut engine, p0, opp_elves);
    pass_until(&mut engine, stack_is_empty);
    assert!(in_graveyard(&engine, p1, index::LLANOWAR_ELVES).is_some());

    partials_w1b_kit::activate_object(&mut engine, p0, vanguard, 0);
    engine
        .apply(
            p0,
            PlayerAction::ChooseTargets {
                objects: vec![],
                players: vec![p1],
            },
        )
        .unwrap();
    pass_until(&mut engine, stack_is_empty);
    assert_eq!(life_of(&engine, p1), 19);

    partials_w1b_kit::walk_to_next_own_main(&mut engine, p0);
    assert!(partials_w1b_kit::offered(&engine, bears).is_empty());
}
