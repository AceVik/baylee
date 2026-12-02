#[allow(clippy::wildcard_imports)]
use super::*;

fn shinen_of_stars_light() -> CardIndex {
    card_index("d43f813b-3607-4bc3-b996-3dbad6977bd8")
}

#[test]
fn shinen_of_stars_light_first_strike_and_channel_wins_mirror_combat() {
    let (p0, p1) = (PlayerId::new(0), PlayerId::new(1));
    let mut engine = Duel::new(SEED, plains())
        .battlefield(
            0,
            &[shinen_of_stars_light(), grizzly_bears(), plains(), plains()],
        )
        .battlefield(1, &[grizzly_bears()])
        .hand(0, &[shinen_of_stars_light()])
        .start();
    keep_mulligans(&mut engine);
    reach_main_phase(&mut engine, p0);

    let shinen = on_battlefield(&engine, p0, shinen_of_stars_light()).expect("Shinen out");
    let my_bear = on_battlefield(&engine, p0, grizzly_bears()).expect("P0 Bear out");
    let their_bear = on_battlefield(&engine, p1, grizzly_bears()).expect("P1 Bear out");
    assert!(keywords(&engine, shinen).contains(KeywordSet::FIRST_STRIKE));

    tap_all_mana(&mut engine, p0);
    activate(&mut engine, p0, shinen_of_stars_light(), 0);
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

    assert!(in_graveyard(&engine, p0, shinen_of_stars_light()).is_some());
    assert!(keywords(&engine, my_bear).contains(KeywordSet::FIRST_STRIKE));

    let blockers = attack_and_collect_blocks(&mut engine, my_bear, p1);
    assert!(blockers.iter().any(|b| b.blocker == their_bear));
    engine
        .apply(
            p1,
            PlayerAction::DeclareBlockers {
                blockers: vec![(their_bear, my_bear)],
            },
        )
        .unwrap();
    pass_until(&mut engine, |e| {
        matches!(e.state().turn.phase, Phase::SecondMain)
    });

    assert!(on_battlefield(&engine, p0, grizzly_bears()).is_some());
    assert!(in_graveyard(&engine, p1, grizzly_bears()).is_some());
}
