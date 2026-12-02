#[allow(clippy::wildcard_imports)]
use super::*;

fn shinen_of_fear_s_chill() -> CardIndex {
    card_index("72e61b73-980c-4ee4-b529-a367897620ec")
}

#[test]
fn shinen_of_fear_s_chill_cannot_block() {
    let (p0, p1) = (PlayerId::new(0), PlayerId::new(1));
    let mut engine = Duel::new(SEED, swamp())
        .battlefield(0, &[grizzly_bears()])
        .battlefield(1, &[shinen_of_fear_s_chill()])
        .start();
    keep_mulligans(&mut engine);
    reach_main_phase(&mut engine, p0);

    let bear = on_battlefield(&engine, p0, grizzly_bears()).expect("Bear out");
    let shinen = on_battlefield(&engine, p1, shinen_of_fear_s_chill()).expect("Shinen out");
    assert!(keywords(&engine, shinen).contains(KeywordSet::CANT_BLOCK));

    let blockers = attack_and_collect_blocks(&mut engine, bear, p1);
    assert!(
        !blockers.iter().any(|b| b.blocker == shinen),
        "Shinen of Fear's Chill cannot block: {blockers:?}"
    );
}

#[test]
fn shinen_of_fear_s_chill_channel_stops_target_creature_from_blocking() {
    let (p0, p1) = (PlayerId::new(0), PlayerId::new(1));
    let mut engine = Duel::new(SEED, swamp())
        .battlefield(0, &[grizzly_bears(), swamp(), plains()])
        .battlefield(1, &[grizzly_bears()])
        .hand(0, &[shinen_of_fear_s_chill()])
        .start();
    keep_mulligans(&mut engine);
    reach_main_phase(&mut engine, p0);

    let my_bear = on_battlefield(&engine, p0, grizzly_bears()).expect("P0 Bear out");
    let their_bear = on_battlefield(&engine, p1, grizzly_bears()).expect("P1 Bear out");

    tap_all_mana(&mut engine, p0);
    activate(&mut engine, p0, shinen_of_fear_s_chill(), 1);
    let Pending::ChooseTargets { options, .. } = engine.pending().clone() else {
        panic!("expected ChooseTargets for Channel");
    };
    assert!(options.contains(&their_bear));
    engine
        .apply(
            p0,
            PlayerAction::ChooseTargets {
                objects: vec![their_bear],
                players: vec![],
            },
        )
        .unwrap();
    pass_until(&mut engine, stack_is_empty);

    assert!(in_graveyard(&engine, p0, shinen_of_fear_s_chill()).is_some());
    assert!(keywords(&engine, their_bear).contains(KeywordSet::CANT_BLOCK));

    let blockers = attack_and_collect_blocks(&mut engine, my_bear, p1);
    assert!(
        !blockers.iter().any(|b| b.blocker == their_bear),
        "channeled Bear cannot block this turn: {blockers:?}"
    );
}
