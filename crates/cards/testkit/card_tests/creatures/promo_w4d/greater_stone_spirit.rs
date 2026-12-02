#[allow(clippy::wildcard_imports)]
use super::*;

fn greater_stone_spirit() -> CardIndex {
    card_index("b36c66d3-24ae-4291-8f8b-8716e354975e")
}

#[test]
fn greater_stone_spirit_cannot_be_blocked_by_flyers() {
    let (p0, p1) = (PlayerId::new(0), PlayerId::new(1));
    let mut engine = Duel::new(SEED, mountain())
        .battlefield(0, &[greater_stone_spirit()])
        .battlefield(1, &[wind_drake(), savannah_lions()])
        .start();
    keep_mulligans(&mut engine);
    reach_main_phase(&mut engine, p0);

    let spirit =
        on_battlefield(&engine, p0, greater_stone_spirit()).expect("Greater Stone Spirit out");
    let drake = on_battlefield(&engine, p1, wind_drake()).expect("Wind Drake out");
    let lions = on_battlefield(&engine, p1, savannah_lions()).expect("Lions out");

    let blockers = attack_and_collect_blocks(&mut engine, spirit, p1);
    assert!(!blockers.iter().any(|b| b.blocker == drake));
    assert!(blockers.iter().any(|b| b.blocker == lions));
}

#[test]
fn greater_stone_spirit_grants_toughness_pump_and_firebreathing() {
    let p0 = PlayerId::new(0);
    let mut engine = Duel::new(SEED, mountain())
        .battlefield(
            0,
            &[
                greater_stone_spirit(),
                grizzly_bears(),
                mountain(),
                mountain(),
                mountain(),
                mountain(),
            ],
        )
        .start();
    keep_mulligans(&mut engine);
    reach_main_phase(&mut engine, p0);

    let bear = on_battlefield(&engine, p0, grizzly_bears()).expect("Bear out");
    assert_eq!(pt(&engine, bear), (2, 2));

    tap_all_mana(&mut engine, p0);
    activate(&mut engine, p0, greater_stone_spirit(), 1);
    engine
        .apply(
            p0,
            PlayerAction::ChooseTargets {
                objects: vec![bear],
                players: vec![],
            },
        )
        .unwrap();
    pass_until(&mut engine, stack_is_empty);

    assert_eq!(pt(&engine, bear), (2, 4));
    let Pending::Priority { legal, .. } = engine.pending().clone() else {
        panic!("expected priority");
    };
    let (source, ability_index) = legal
        .abilities
        .iter()
        .copied()
        .find(|(id, _)| *id == bear)
        .expect("Bear was granted firebreathing ability");
    engine
        .apply(
            p0,
            PlayerAction::ActivateAbility {
                source,
                ability_index,
            },
        )
        .unwrap();
    pass_until(&mut engine, stack_is_empty);

    assert_eq!(pt(&engine, bear), (3, 4));
}
