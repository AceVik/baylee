#[allow(clippy::wildcard_imports)]
use super::*;

fn henchfiend_of_ukor() -> CardIndex {
    card_index("91b5688d-4dd6-477b-998f-bdc7612de37a")
}

#[test]
fn henchfiend_of_ukor_haste_hybrid_pump_and_echo_payment() {
    let (p0, p1) = (PlayerId::new(0), PlayerId::new(1));
    let mut engine = Duel::new(SEED, mountain())
        .battlefield(
            0,
            &[
                mountain(),
                mountain(),
                mountain(),
                mountain(),
                mountain(),
                swamp(),
                swamp(),
            ],
        )
        .hand(0, &[henchfiend_of_ukor()])
        .start();
    keep_mulligans(&mut engine);
    reach_main_phase(&mut engine, p0);

    tap_all_mana_but(&mut engine, p0, Some(swamp()));
    cast_with_floating(&mut engine, p0, henchfiend_of_ukor());
    pass_until(&mut engine, stack_is_empty);

    let fiend = on_battlefield(&engine, p0, henchfiend_of_ukor()).expect("Henchfiend entered");
    assert!(keywords(&engine, fiend).contains(KeywordSet::HASTE));
    assert_eq!(pt(&engine, fiend), (3, 2));

    activate(&mut engine, p0, henchfiend_of_ukor(), 1);
    pass_until(&mut engine, stack_is_empty);
    assert_eq!(pt(&engine, fiend), (4, 2));

    tap_all_mana(&mut engine, p0);
    activate(&mut engine, p0, henchfiend_of_ukor(), 1);
    pass_until(&mut engine, stack_is_empty);
    assert_eq!(pt(&engine, fiend), (5, 2));

    reach_their_main_phase(&mut engine, p1);
    pass_until(&mut engine, |e| {
        e.state().turn.active == p0
            && e.state().turn.step == baylee_engine::turn::Step::Upkeep
            && matches!(e.pending(), Pending::Priority { .. })
    });
    tap_all_mana(&mut engine, p0);
    pass_until(&mut engine, |e| {
        matches!(e.pending(), Pending::YesNo { .. })
    });
    let before = engine.state().players[0].mana_pool.total();
    engine.apply(p0, PlayerAction::YesNo(true)).unwrap();
    pass_until(&mut engine, stack_is_empty);

    assert!(on_battlefield(&engine, p0, henchfiend_of_ukor()).is_some());
    assert_eq!(engine.state().players[0].mana_pool.total(), before - 2);
}

#[test]
fn henchfiend_of_ukor_sacrificed_when_echo_declined() {
    let (p0, p1) = (PlayerId::new(0), PlayerId::new(1));
    let mut engine = Duel::new(SEED, mountain())
        .battlefield(0, &[mountain(), mountain(), mountain(), mountain()])
        .hand(0, &[henchfiend_of_ukor()])
        .start();
    keep_mulligans(&mut engine);
    reach_main_phase(&mut engine, p0);

    cast_from_hand(&mut engine, p0, henchfiend_of_ukor());
    pass_until(&mut engine, stack_is_empty);

    reach_their_main_phase(&mut engine, p1);
    pass_until(&mut engine, |e| {
        matches!(e.pending(), Pending::YesNo { .. })
    });
    engine.apply(p0, PlayerAction::YesNo(false)).unwrap();
    pass_until(&mut engine, stack_is_empty);

    assert!(in_graveyard(&engine, p0, henchfiend_of_ukor()).is_some());
}
