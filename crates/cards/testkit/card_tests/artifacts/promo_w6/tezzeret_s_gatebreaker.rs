//! Tezzeret's Gatebreaker behavioral tests.

#[allow(clippy::wildcard_imports)]
use super::*;

fn tezzeret_s_gatebreaker() -> CardIndex {
    card_index("eb35d7e5-eddd-4e02-99ac-1a42cd575041")
}

#[test]
fn tezzerets_gatebreaker_digs_top_5_for_blue_or_artifact_and_makes_team_unblockable() {
    let (p0, p1) = (PlayerId::new(0), PlayerId::new(1));
    let mut engine = Duel::new(SEED, island())
        .battlefield(
            0,
            &[
                hill_giant(),
                island(),
                island(),
                island(),
                island(),
                island(),
                island(),
                mountain(),
                mountain(),
                mountain(),
                mountain(),
            ],
        )
        .battlefield(1, &[serra_angel()])
        .hand(
            0,
            &[
                tezzeret_s_gatebreaker(),
                mountain(),
                mountain(),
                mountain(),
                ornithopter(),
                unsummon(),
            ],
        )
        .start();
    keep_mulligans(&mut engine);
    reach_main_phase(&mut engine, p0);

    // Arrange top 5 cards of library: Unsummon (blue), Ornithopter (artifact), and 3 Mountains.
    let m1 = hand_to_library_top(&mut engine, p0, mountain());
    let thopter_top = hand_to_library_top(&mut engine, p0, ornithopter());
    let _ = hand_to_library_top(&mut engine, p0, mountain());
    let unsummon_top = hand_to_library_top(&mut engine, p0, unsummon());
    let _ = hand_to_library_top(&mut engine, p0, mountain());

    // Cast Tezzeret's Gatebreaker ({4}).
    let four_mountains = all_on_battlefield(&engine, p0, mountain());
    tap_mana_where(&mut engine, p0, |id| four_mountains.contains(&id));
    cast_with_floating(&mut engine, p0, tezzeret_s_gatebreaker());
    pass_until(&mut engine, |e| {
        matches!(e.pending(), Pending::ChooseCards { .. })
    });

    let Pending::ChooseCards {
        options, min, max, ..
    } = engine.pending().clone()
    else {
        panic!("expected ChooseCards for top 5, got {:?}", engine.pending());
    };
    assert_eq!((min, max), (0, 1));
    assert!(options.contains(&unsummon_top));
    assert!(options.contains(&thopter_top));
    assert!(
        !options.contains(&m1),
        "Mountain is neither blue nor artifact"
    );

    engine
        .apply(
            p0,
            PlayerAction::ChooseObjects {
                objects: vec![unsummon_top],
            },
        )
        .expect("put Unsummon into hand");
    pass_until(&mut engine, stack_is_empty);

    assert!(in_hand(&engine, p0, unsummon()).is_some());

    // Activate {5}{U}, {T}, Sacrifice: Creatures you control can't be blocked this turn.
    let giant = on_battlefield(&engine, p0, hill_giant()).expect("Hill Giant on board");
    let angel = on_battlefield(&engine, p1, serra_angel()).expect("Serra Angel on board");
    tap_all_mana(&mut engine, p0);
    activate(&mut engine, p0, tezzeret_s_gatebreaker(), 1);
    assert!(on_battlefield(&engine, p0, tezzeret_s_gatebreaker()).is_none());
    pass_until(&mut engine, stack_is_empty);

    assert!(keywords(&engine, giant).contains(KeywordSet::UNBLOCKABLE));
    assert!(
        !baylee_engine::combat::can_block(engine.state(), p1, angel, giant),
        "Hill Giant cannot be blocked this turn"
    );
}

#[test]
fn tezzeret_s_gatebreaker_late_blocking_rule() {
    baylee_card_testkit::card_tests::blocking_rule::later(
        card_index("eb35d7e5-eddd-4e02-99ac-1a42cd575041"),
        baylee_card_testkit::card_tests::blocking_rule::Source::Activation,
    );
}
