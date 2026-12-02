#[allow(clippy::wildcard_imports)]
use super::*;

fn diamond_faerie() -> CardIndex {
    card_index("7a25ccf3-0fe1-447c-bdf4-57ec31b19a0f")
}

fn boreal_centaur() -> CardIndex {
    card_index("2b548f9a-c160-427d-9bb4-1fe940f8ab28")
}

fn snow_covered_island() -> CardIndex {
    card_index("5b2460a5-6ae5-4cad-ba94-1a9e98e6e4c0")
}

#[test]
fn diamond_faerie_pumps_only_snow_creatures_you_control() {
    let (p0, p1) = (PlayerId::new(0), PlayerId::new(1));
    let mut engine = Duel::new(SEED, island())
        .battlefield(
            0,
            &[
                diamond_faerie(),
                boreal_centaur(),
                grizzly_bears(),
                snow_covered_island(),
                plains(),
            ],
        )
        .battlefield(1, &[boreal_centaur()])
        .start();
    keep_mulligans(&mut engine);
    reach_main_phase(&mut engine, p0);

    let faerie = on_battlefield(&engine, p0, diamond_faerie()).expect("Diamond Faerie out");
    let my_centaur = on_battlefield(&engine, p0, boreal_centaur()).expect("P0 Centaur out");
    let bear = on_battlefield(&engine, p0, grizzly_bears()).expect("P0 Bear out");
    let their_centaur = on_battlefield(&engine, p1, boreal_centaur()).expect("P1 Centaur out");
    assert!(keywords(&engine, faerie).contains(KeywordSet::FLYING));

    tap_all_mana(&mut engine, p0);
    activate(&mut engine, p0, diamond_faerie(), 0);
    pass_until(&mut engine, stack_is_empty);

    assert_eq!(pt(&engine, faerie), (4, 4));
    assert_eq!(pt(&engine, my_centaur), (3, 3));
    assert_eq!(pt(&engine, bear), (2, 2));
    assert_eq!(pt(&engine, their_centaur), (2, 2));

    reach_their_main_phase(&mut engine, p1);
    assert_eq!(pt(&engine, faerie), (3, 3));
    assert_eq!(pt(&engine, my_centaur), (2, 2));
}
