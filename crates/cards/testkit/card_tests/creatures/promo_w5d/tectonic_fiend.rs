#[allow(clippy::wildcard_imports)]
use super::*;

fn tectonic_fiend() -> CardIndex {
    card_index("ead1bcc4-6bf7-4ace-b705-e3095e6a716c")
}

#[test]
fn tectonic_fiend_pays_echo_and_must_attack_each_combat() {
    let (p0, p1) = (PlayerId::new(0), PlayerId::new(1));
    let mut engine = Duel::new(SEED, mountain())
        .battlefield(0, &[mountain(); 6])
        .hand(0, &[tectonic_fiend()])
        .start();
    keep_mulligans(&mut engine);
    reach_main_phase(&mut engine, p0);

    cast_from_hand(&mut engine, p0, tectonic_fiend());
    pass_until(&mut engine, stack_is_empty);

    let fiend = on_battlefield(&engine, p0, tectonic_fiend()).expect("Tectonic Fiend out");
    assert_eq!(pt(&engine, fiend), (7, 7));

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
    engine.apply(p0, PlayerAction::YesNo(true)).unwrap();
    pass_until(&mut engine, stack_is_empty);
    assert!(on_battlefield(&engine, p0, tectonic_fiend()).is_some());

    pass_until(&mut engine, |e| {
        matches!(e.pending(), Pending::ChooseAttackers { .. })
    });
    assert!(
        engine
            .apply(p0, PlayerAction::DeclareAttackers { attackers: vec![] })
            .is_err(),
        "Tectonic Fiend must attack each combat if able"
    );
    engine
        .apply(
            p0,
            PlayerAction::DeclareAttackers {
                attackers: vec![(fiend, Defender::Player(p1))],
            },
        )
        .expect("attacking with Tectonic Fiend succeeds");
}

#[test]
fn tectonic_fiend_sacrificed_when_echo_declined() {
    let (p0, p1) = (PlayerId::new(0), PlayerId::new(1));
    let mut engine = Duel::new(SEED, mountain())
        .battlefield(0, &[mountain(); 6])
        .hand(0, &[tectonic_fiend()])
        .start();
    keep_mulligans(&mut engine);
    reach_main_phase(&mut engine, p0);

    cast_from_hand(&mut engine, p0, tectonic_fiend());
    pass_until(&mut engine, stack_is_empty);

    reach_their_main_phase(&mut engine, p1);
    pass_until(&mut engine, |e| {
        matches!(e.pending(), Pending::YesNo { .. })
    });
    engine.apply(p0, PlayerAction::YesNo(false)).unwrap();
    pass_until(&mut engine, stack_is_empty);

    assert!(in_graveyard(&engine, p0, tectonic_fiend()).is_some());
}
