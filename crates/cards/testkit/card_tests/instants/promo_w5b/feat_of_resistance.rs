//! `Feat of Resistance` — `{1}{W}` instant.

#[allow(clippy::wildcard_imports)]
use super::*;

fn feat_of_resistance() -> CardIndex {
    card_index("2038f505-7b03-4c63-bc44-c5139729dd05")
}

/// Oracle: "Put a +1/+1 counter on target creature you control. It gains protection from the color of your choice until end of turn."
#[test]
fn feat_of_resistance_adds_permanent_counter_and_eot_color_protection() {
    let (p0, p1) = (PlayerId::new(0), PlayerId::new(1));
    let mut engine = Duel::new(SEED, plains())
        .hand(0, &[feat_of_resistance()])
        .hand(1, &[lightning_bolt()])
        .battlefield(0, &[plains(), plains(), index::GRIZZLY_BEARS])
        .battlefield(1, &[mountain()])
        .start();
    keep_mulligans(&mut engine);
    reach_main_phase(&mut engine, p0);

    let bears = on_battlefield(&engine, p0, index::GRIZZLY_BEARS).unwrap();

    cast_from_hand(&mut engine, p0, feat_of_resistance());
    aim_at(&mut engine, p0, bears);
    partials_w1b_kit::drive(&mut engine, stack_is_empty, |_, pending| match pending {
        Pending::ChooseColor { .. } => Some(PlayerAction::ChooseColor(ManaColor::Red)),
        _ => None,
    });

    assert_eq!(pt(&engine, bears), (3, 3));
    assert_eq!(
        engine
            .state()
            .object(bears)
            .unwrap()
            .counters
            .get(CounterKind::P1P1),
        1
    );

    // P1 cannot target Bears with Lightning Bolt this turn.
    partials_w1b_kit::let_the_engine_step(&mut engine);
    let mtn = on_battlefield(&engine, p1, mountain()).unwrap();
    engine
        .apply(p1, PlayerAction::ActivateManaAbility { source: mtn })
        .unwrap();
    cast_with_floating(&mut engine, p1, lightning_bolt());
    let Pending::ChooseTargets { options, .. } = engine.pending().clone() else {
        panic!("expected target choice, got {:?}", engine.pending());
    };
    assert!(!options.contains(&bears));
    engine
        .apply(
            p1,
            PlayerAction::ChooseTargets {
                objects: vec![],
                players: vec![p1],
            },
        )
        .unwrap();
    pass_until(&mut engine, stack_is_empty);

    // +1/+1 counter remains after end of turn.
    partials_w1b_kit::walk_to_next_own_main(&mut engine, p0);
    assert_eq!(pt(&engine, bears), (3, 3));
}
