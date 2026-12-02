//! `crates/cards/sets/1996/src/mir/superior_numbers.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;
use baylee_core::generated::index;

fn superior_numbers() -> CardIndex {
    card_index("b98177b5-599f-41b0-aa1e-4769d7005bbd")
}

/// Superior Numbers ({G}{G}) deals damage to target creature equal to the
/// excess of creatures you control over creatures target opponent controls.
#[test]
fn superior_numbers_deals_damage_equal_to_excess_creatures_you_control() {
    let (p0, p1) = (PlayerId::new(0), PlayerId::new(1));
    let mut engine = Duel::new(4044, forest())
        .battlefield(
            0,
            &[
                forest(),
                forest(),
                index::GRIZZLY_BEARS,
                index::GRIZZLY_BEARS,
                index::GRIZZLY_BEARS,
                index::GRIZZLY_BEARS,
            ],
        )
        .battlefield(1, &[fangren_hunter(), index::GRIZZLY_BEARS])
        .hand(0, &[superior_numbers()])
        .start();
    keep_mulligans(&mut engine);
    reach_main_phase(&mut engine, p0);

    let hunter = on_battlefield(&engine, p1, fangren_hunter()).expect("P1 4/4 Hunter");

    cast_from_hand(&mut engine, p0, superior_numbers());
    let Pending::ChoosePlayer { player, options } = engine.pending().clone() else {
        panic!(
            "expected target opponent choice, got {:?}",
            engine.pending()
        );
    };
    assert_eq!(player, p0);
    assert_eq!(options, vec![p1], "must target an opponent");
    engine.apply(p0, PlayerAction::ChoosePlayer(p1)).unwrap();

    let Pending::ChooseTargets {
        player,
        options,
        min,
        max,
        ..
    } = engine.pending().clone()
    else {
        panic!(
            "expected target creature choice, got {:?}",
            engine.pending()
        );
    };
    assert_eq!(player, p0);
    assert_eq!((min, max), (1, 1));
    assert!(options.contains(&hunter));
    engine
        .apply(
            p0,
            PlayerAction::ChooseTargets {
                objects: vec![hunter],
                players: vec![],
            },
        )
        .unwrap();

    pass_until(&mut engine, |e| at_rest(e, p0));

    assert_eq!(
        engine
            .state()
            .object(hunter)
            .expect("Hunter survives")
            .damage,
        2,
        "4 own creatures minus 2 opposing creatures = 2 damage"
    );
    assert!(in_graveyard(&engine, p0, superior_numbers()).is_some());
}

/// When you do not control more creatures than target opponent, Superior
/// Numbers deals zero damage.
#[test]
fn superior_numbers_deals_zero_when_opponent_has_more_creatures() {
    let (p0, p1) = (PlayerId::new(0), PlayerId::new(1));
    let mut engine = Duel::new(4045, forest())
        .battlefield(0, &[forest(), forest(), index::GRIZZLY_BEARS])
        .battlefield(1, &[fangren_hunter(), index::GRIZZLY_BEARS])
        .hand(0, &[superior_numbers()])
        .start();
    keep_mulligans(&mut engine);
    reach_main_phase(&mut engine, p0);

    let hunter = on_battlefield(&engine, p1, fangren_hunter()).expect("P1 Hunter");
    cast_from_hand(&mut engine, p0, superior_numbers());
    engine.apply(p0, PlayerAction::ChoosePlayer(p1)).unwrap();
    engine
        .apply(
            p0,
            PlayerAction::ChooseTargets {
                objects: vec![hunter],
                players: vec![],
            },
        )
        .unwrap();
    pass_until(&mut engine, |e| at_rest(e, p0));

    assert_eq!(
        engine
            .state()
            .object(hunter)
            .expect("Hunter untouched")
            .damage,
        0
    );
}
