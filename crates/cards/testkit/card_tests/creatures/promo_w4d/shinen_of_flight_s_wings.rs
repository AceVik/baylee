#[allow(clippy::wildcard_imports)]
use super::*;

fn shinen_of_flight_s_wings() -> CardIndex {
    card_index("5fa542e5-d3a7-45d3-ac1d-32546fbfe784")
}

#[test]
fn shinen_of_flight_s_wings_has_flying_and_channel_grants_flying() {
    let (p0, p1) = (PlayerId::new(0), PlayerId::new(1));
    let mut engine = Duel::new(SEED, island())
        .battlefield(0, &[shinen_of_flight_s_wings(), grizzly_bears(), island()])
        .battlefield(1, &[grizzly_bears()])
        .hand(0, &[shinen_of_flight_s_wings()])
        .start();
    keep_mulligans(&mut engine);
    reach_main_phase(&mut engine, p0);

    let shinen = on_battlefield(&engine, p0, shinen_of_flight_s_wings()).expect("Shinen out");
    let my_bear = on_battlefield(&engine, p0, grizzly_bears()).expect("P0 Bear out");
    let their_bear = on_battlefield(&engine, p1, grizzly_bears()).expect("P1 Bear out");
    assert!(keywords(&engine, shinen).contains(KeywordSet::FLYING));
    assert!(!keywords(&engine, my_bear).contains(KeywordSet::FLYING));

    tap_all_mana(&mut engine, p0);
    activate(&mut engine, p0, shinen_of_flight_s_wings(), 0);
    engine
        .apply(
            p0,
            PlayerAction::ChooseTargets {
                objects: vec![my_bear],
                players: vec![],
            },
        )
        .unwrap();
    pass_until(&mut engine, stack_is_empty);

    assert!(in_graveyard(&engine, p0, shinen_of_flight_s_wings()).is_some());
    assert!(keywords(&engine, my_bear).contains(KeywordSet::FLYING));

    let blockers = attack_and_collect_blocks(&mut engine, my_bear, p1);
    assert!(
        !blockers.iter().any(|b| b.blocker == their_bear),
        "non-flying Bear cannot block flying Bear: {blockers:?}"
    );
}
