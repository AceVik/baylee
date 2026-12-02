#[allow(clippy::wildcard_imports)]
use super::*;

fn kavu_primarch() -> CardIndex {
    card_index("09537e9f-6c8e-4849-9d35-d4f3950a64d7")
}

#[test]
fn kavu_primarch_convokes_untapped_green_creature() {
    let p0 = PlayerId::new(0);
    let mut engine = Duel::new(SEED, forest())
        .battlefield(0, &[forest(), forest(), forest(), llanowar_elves()])
        .hand(0, &[kavu_primarch()])
        .start();
    keep_mulligans(&mut engine);
    reach_main_phase(&mut engine, p0);

    let elves = on_battlefield(&engine, p0, llanowar_elves()).expect("Elves out");
    let primarch_card = in_hand(&engine, p0, kavu_primarch()).expect("Primarch in hand");
    tap_mana_where(&mut engine, p0, |id| id != elves);
    assert!(priority_offer(&engine).castable.contains(&primarch_card));

    cast_with_floating(&mut engine, p0, kavu_primarch());
    if matches!(engine.pending(), Pending::ChooseCastMode { .. }) {
        let slot = choose_cast_kind(&engine, CastModeKind::Normal);
        engine.apply(p0, PlayerAction::ChooseMode(slot)).unwrap();
    }
    let (opts, _) = tap_to_pay_question(&engine).expect("Convoke prompt");
    assert!(opts.contains(&elves));
    engine
        .apply(
            p0,
            PlayerAction::ChooseTargets {
                objects: vec![elves],
                players: vec![],
            },
        )
        .unwrap();
    pass_until(&mut engine, stack_is_empty);

    let kavu = on_battlefield(&engine, p0, kavu_primarch()).expect("Kavu entered");
    assert!(is_tapped(&engine, elves));
    assert_eq!(counters_on(&engine, kavu, CounterKind::P1P1), 0);
    assert_eq!(pt(&engine, kavu), (3, 3));
}

#[test]
fn kavu_primarch_kicked_enters_with_four_p1p1_counters() {
    let p0 = PlayerId::new(0);
    let mut engine = Duel::new(SEED, forest())
        .battlefield(0, &[forest(); 8])
        .hand(0, &[kavu_primarch()])
        .start();
    keep_mulligans(&mut engine);
    reach_main_phase(&mut engine, p0);

    cast_from_hand(&mut engine, p0, kavu_primarch());
    match engine.pending().clone() {
        Pending::YesNo { .. } => {
            engine.apply(p0, PlayerAction::YesNo(true)).unwrap();
        }
        Pending::ChooseCastMode { .. } => {
            let slot = choose_cast_kind(&engine, CastModeKind::Kicked);
            engine.apply(p0, PlayerAction::ChooseMode(slot)).unwrap();
        }
        other => panic!("expected Kicker choice, got {other:?}"),
    }
    if tap_to_pay_question(&engine).is_some() {
        engine
            .apply(
                p0,
                PlayerAction::ChooseTargets {
                    objects: vec![],
                    players: vec![],
                },
            )
            .unwrap();
    }
    pass_until(&mut engine, stack_is_empty);

    let kavu = on_battlefield(&engine, p0, kavu_primarch()).expect("Kavu entered kicked");
    assert_eq!(counters_on(&engine, kavu, CounterKind::P1P1), 4);
    assert_eq!(pt(&engine, kavu), (7, 7));
}
