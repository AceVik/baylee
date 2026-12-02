#[allow(clippy::wildcard_imports)]
use super::*;

fn scourge_of_kher_ridges() -> CardIndex {
    card_index("a3ced75d-eb1b-4a56-bbe0-49e8b906f729")
}

#[test]
fn scourge_of_kher_ridges_damages_nonflyers_and_other_flyers() {
    let (p0, p1) = (PlayerId::new(0), PlayerId::new(1));
    let mut engine = Duel::new(SEED, mountain())
        .battlefield(
            0,
            &[
                scourge_of_kher_ridges(),
                grizzly_bears(),
                mountain(),
                mountain(),
                mountain(),
                mountain(),
                mountain(),
                mountain(),
                mountain(),
                mountain(),
            ],
        )
        .battlefield(1, &[grizzly_bears(), wind_drake(), glacial_wall()])
        .start();
    keep_mulligans(&mut engine);
    reach_main_phase(&mut engine, p0);

    let scourge = on_battlefield(&engine, p0, scourge_of_kher_ridges()).expect("Scourge out");
    assert!(keywords(&engine, scourge).contains(KeywordSet::FLYING));
    assert_eq!(pt(&engine, scourge), (6, 6));

    tap_mana_where(&mut engine, p0, |_| true);
    activate(&mut engine, p0, scourge_of_kher_ridges(), 0);
    pass_until(&mut engine, stack_is_empty);

    assert!(in_graveyard(&engine, p0, grizzly_bears()).is_some());
    assert!(in_graveyard(&engine, p1, grizzly_bears()).is_some());
    assert!(on_battlefield(&engine, p1, wind_drake()).is_some());
    assert!(on_battlefield(&engine, p1, glacial_wall()).is_some());

    activate(&mut engine, p0, scourge_of_kher_ridges(), 1);
    pass_until(&mut engine, stack_is_empty);

    assert!(on_battlefield(&engine, p0, scourge_of_kher_ridges()).is_some());
    assert!(in_graveyard(&engine, p1, wind_drake()).is_some());
    assert!(on_battlefield(&engine, p1, glacial_wall()).is_some());
}
