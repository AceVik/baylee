#[allow(clippy::wildcard_imports)]
use super::*;

fn sliver_legion() -> CardIndex {
    card_index("47657df2-0e58-46c8-87e2-cc752708a612")
}

fn frenzy_sliver() -> CardIndex {
    card_index("d512d4ae-5db3-4fe5-8017-6a942004712d")
}

fn sidewinder_sliver() -> CardIndex {
    card_index("de8ccd32-f537-4a11-8dc4-e48836a0b139")
}

#[test]
fn sliver_legion_pumps_all_slivers_by_other_slivers_on_battlefield() {
    let (p0, p1) = (PlayerId::new(0), PlayerId::new(1));
    let mut engine = Duel::new(SEED, plains())
        .battlefield(0, &[sliver_legion(), frenzy_sliver(), mountain()])
        .battlefield(1, &[sidewinder_sliver()])
        .hand(0, &[lightning_bolt()])
        .start();
    keep_mulligans(&mut engine);
    reach_main_phase(&mut engine, p0);

    let legion = on_battlefield(&engine, p0, sliver_legion()).expect("Sliver Legion out");
    let frenzy = on_battlefield(&engine, p0, frenzy_sliver()).expect("Frenzy Sliver out");
    let side = on_battlefield(&engine, p1, sidewinder_sliver()).expect("Sidewinder out");

    assert_eq!(pt(&engine, legion), (9, 9));
    assert_eq!(pt(&engine, frenzy), (3, 3));
    assert_eq!(pt(&engine, side), (3, 3));

    cast_from_hand(&mut engine, p0, lightning_bolt());
    engine
        .apply(
            p0,
            PlayerAction::ChooseTargets {
                objects: vec![side],
                players: vec![],
            },
        )
        .unwrap();
    pass_until(&mut engine, stack_is_empty);

    assert!(in_graveyard(&engine, p1, sidewinder_sliver()).is_some());
    assert_eq!(pt(&engine, legion), (8, 8));
    assert_eq!(pt(&engine, frenzy), (2, 2));
}
