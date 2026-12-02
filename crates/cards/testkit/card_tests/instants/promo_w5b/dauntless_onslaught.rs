//! `Dauntless Onslaught` — `{2}{W}` instant.

#[allow(clippy::wildcard_imports)]
use super::*;

fn dauntless_onslaught() -> CardIndex {
    card_index("ce29f71a-6662-4be4-9915-5a4be87288e0")
}

/// Oracle: "Up to two target creatures each get +2/+2 until end of turn."
#[test]
fn dauntless_onslaught_pumps_up_to_two_creatures_until_eot() {
    let (p0, p1) = (PlayerId::new(0), PlayerId::new(1));
    let mut engine = Duel::new(SEED, plains())
        .hand(0, &[dauntless_onslaught()])
        .battlefield(
            0,
            &[
                plains(),
                plains(),
                plains(),
                index::GRIZZLY_BEARS,
                index::ELITE_VANGUARD,
            ],
        )
        .battlefield(1, &[index::HILL_GIANT])
        .start();
    keep_mulligans(&mut engine);
    reach_main_phase(&mut engine, p0);

    let bears = on_battlefield(&engine, p0, index::GRIZZLY_BEARS).unwrap();
    let vanguard = on_battlefield(&engine, p0, index::ELITE_VANGUARD).unwrap();
    let opp_giant = on_battlefield(&engine, p1, index::HILL_GIANT).unwrap();

    cast_from_hand(&mut engine, p0, dauntless_onslaught());
    let Pending::ChooseTargets { min, max, .. } = engine.pending().clone() else {
        panic!("expected target choice, got {:?}", engine.pending());
    };
    assert_eq!((min, max), (0, 2));
    engine
        .apply(
            p0,
            PlayerAction::ChooseTargets {
                objects: vec![bears, vanguard],
                players: vec![],
            },
        )
        .unwrap();
    pass_until(&mut engine, stack_is_empty);

    assert_eq!(pt(&engine, bears), (4, 4));
    assert_eq!(pt(&engine, vanguard), (4, 3));
    assert_eq!(pt(&engine, opp_giant), (3, 3));

    partials_w1b_kit::walk_to_next_own_main(&mut engine, p0);
    assert_eq!(pt(&engine, bears), (2, 2));
    assert_eq!(pt(&engine, vanguard), (2, 1));
}
