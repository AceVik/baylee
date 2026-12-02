#[allow(clippy::wildcard_imports)]
use super::*;

fn tarox_bladewing() -> CardIndex {
    card_index("e195f2f8-2db7-46b8-948c-c3c27f2e5825")
}

#[test]
fn tarox_bladewing_grandeur_doubles_power_and_toughness_for_turn() {
    let (p0, p1) = (PlayerId::new(0), PlayerId::new(1));
    let mut engine = Duel::new(SEED, mountain())
        .battlefield(0, &[mountain(); 5])
        .hand(0, &[tarox_bladewing(), tarox_bladewing(), plains()])
        .start();
    keep_mulligans(&mut engine);
    reach_main_phase(&mut engine, p0);

    cast_from_hand(&mut engine, p0, tarox_bladewing());
    pass_until(&mut engine, stack_is_empty);

    let dragon = on_battlefield(&engine, p0, tarox_bladewing()).expect("Tarox out");
    let discard = in_hand(&engine, p0, tarox_bladewing()).expect("second Tarox in hand");
    let non_tarox = in_hand(&engine, p0, plains()).expect("Plains in hand");
    assert!(keywords(&engine, dragon).contains(KeywordSet::FLYING));
    assert!(keywords(&engine, dragon).contains(KeywordSet::HASTE));
    assert_eq!(pt(&engine, dragon), (4, 3));

    activate(&mut engine, p0, tarox_bladewing(), 0);
    let Pending::ChooseCards { options, .. } = engine.pending().clone() else {
        panic!("expected Grandeur discard ChooseCards");
    };
    assert!(options.contains(&discard) && !options.contains(&non_tarox));
    engine
        .apply(
            p0,
            PlayerAction::ChooseObjects {
                objects: vec![discard],
            },
        )
        .unwrap();
    pass_until(&mut engine, stack_is_empty);

    assert_eq!(pt(&engine, dragon), (8, 7));

    let blockers = attack_and_collect_blocks(&mut engine, dragon, p1);
    assert!(blockers.is_empty());
    engine
        .apply(p1, PlayerAction::DeclareBlockers { blockers: vec![] })
        .unwrap();
    pass_until(&mut engine, |e| {
        matches!(e.state().turn.phase, Phase::SecondMain)
    });
    assert_eq!(engine.state().players[1].life, 12);

    reach_their_main_phase(&mut engine, p1);
    assert_eq!(pt(&engine, dragon), (4, 3));
}
