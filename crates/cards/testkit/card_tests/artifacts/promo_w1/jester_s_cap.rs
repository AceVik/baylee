#[allow(clippy::wildcard_imports)]
use super::*;

fn jester_s_cap() -> CardIndex {
    card_index("8783a94a-d0b2-4291-a550-dbcf8e16bf4b")
}

#[test]
fn jester_s_cap_searches_target_players_library_exiles_three_and_shuffles() {
    let p0 = PlayerId::new(0);
    let p1 = PlayerId::new(1);
    let mut engine = Duel::new(SEED, forest())
        .battlefield(0, &[jester_s_cap(), forest(), forest()])
        .hand(1, &[lightning_bolt(), giant_growth(), disenchant()])
        .start();
    keep_mulligans(&mut engine);
    reach_main_phase(&mut engine, p0);

    let bolt = hand_to_library_top(&mut engine, p1, lightning_bolt());
    let growth = hand_to_library_top(&mut engine, p1, giant_growth());
    let dis = hand_to_library_top(&mut engine, p1, disenchant());
    let p1_lib_before = library_size(&engine, p1);

    tap_all_mana(&mut engine, p0);
    activate(&mut engine, p0, jester_s_cap(), 0);
    engine
        .apply(
            p0,
            PlayerAction::ChooseTargets {
                objects: vec![],
                players: vec![p1],
            },
        )
        .unwrap();
    assert!(in_graveyard(&engine, p0, jester_s_cap()).is_some());

    let choice = pass_to_card_choice(&mut engine);
    let Pending::ChooseCards {
        player,
        min,
        max,
        options,
        ..
    } = choice
    else {
        unreachable!();
    };
    assert_eq!(player, p0, "controller of Jester's Cap searches");
    assert_eq!((min, max), (3, 3));
    for card in [bolt, growth, dis] {
        assert!(options.contains(&card));
    }

    engine
        .apply(
            p0,
            PlayerAction::ChooseObjects {
                objects: vec![bolt, growth, dis],
            },
        )
        .unwrap();
    pass_until(&mut engine, stack_is_empty);

    let p1_exile = engine.state().zones.list(ZoneLocation::Exile(p1));
    assert_eq!(p1_exile.len(), 3);
    for card in [bolt, growth, dis] {
        assert!(p1_exile.contains(&card));
    }
    assert_eq!(library_size(&engine, p1), p1_lib_before - 3);
}
