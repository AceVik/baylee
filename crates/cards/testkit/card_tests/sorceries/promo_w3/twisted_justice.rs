//! `cards/sorceries/promo_w3/twisted_justice.rs`, played.

#[allow(clippy::wildcard_imports)] // the parent's vocabulary and helpers
use super::*;

// oracle_id = "89c5dec1-cefe-4ce3-a9df-b5cb9fa73b35"
fn twisted_justice() -> CardIndex {
    card_index("89c5dec1-cefe-4ce3-a9df-b5cb9fa73b35")
}

/// `Twisted Justice` (`{4}{U}{B}`): target player sacrifices a creature of
/// their choice, and you draw cards equal to that creature's power (or 0 if
/// they control no creatures).
#[test]
fn twisted_justice_sacrifices_creature_and_draws_equal_to_its_power() {
    let p0 = PlayerId::new(0);
    let p1 = PlayerId::new(1);

    // Case 1: P1 sacrifices 4/4 Fangren Hunter -> P0 draws 4 cards.
    let mut engine = Duel::new(SEED, island())
        .battlefield(0, &[swamp(), swamp(), swamp(), swamp(), island(), island()])
        .battlefield(1, &[fangren_hunter()])
        .hand(0, &[twisted_justice()])
        .start();
    keep_mulligans(&mut engine);
    reach_main_phase(&mut engine, p0);

    let hunter = on_battlefield(&engine, p1, fangren_hunter()).unwrap();
    let lib_before = library_size(&engine, p0);

    cast_from_hand(&mut engine, p0, twisted_justice());
    engine
        .apply(
            p0,
            PlayerAction::ChooseTargets {
                objects: vec![],
                players: vec![p1],
            },
        )
        .unwrap();

    pass_until(&mut engine, |e| {
        matches!(e.pending(), Pending::ChooseCards { .. })
    });
    let Pending::ChooseCards {
        player,
        options,
        min,
        max,
        ..
    } = engine.pending().clone()
    else {
        panic!("expected P1 sacrifice choice, got {:?}", engine.pending());
    };
    assert_eq!((player, min, max), (p1, 1, 1));
    assert_eq!(options, vec![hunter]);

    engine
        .apply(
            p1,
            PlayerAction::ChooseObjects {
                objects: vec![hunter],
            },
        )
        .unwrap();
    pass_until(&mut engine, stack_is_empty);

    assert!(in_graveyard(&engine, p1, fangren_hunter()).is_some());
    assert_eq!(
        engine.state().zones.list(ZoneLocation::Hand(p0)).len(),
        4,
        "drew 4 cards for sacrificed 4/4 Fangren Hunter"
    );
    assert_eq!(library_size(&engine, p0), lib_before - 4);

    // Case 2: P1 controls no creatures -> resolves without sacrifice and P0 draws 0.
    let mut empty = Duel::new(SEED, island())
        .battlefield(0, &[swamp(), swamp(), swamp(), swamp(), island(), island()])
        .hand(0, &[twisted_justice()])
        .start();
    keep_mulligans(&mut empty);
    reach_main_phase(&mut empty, p0);

    let empty_lib_before = library_size(&empty, p0);
    cast_from_hand(&mut empty, p0, twisted_justice());
    empty
        .apply(
            p0,
            PlayerAction::ChooseTargets {
                objects: vec![],
                players: vec![p1],
            },
        )
        .unwrap();
    pass_until(&mut empty, stack_is_empty);

    assert!(empty.state().zones.list(ZoneLocation::Hand(p0)).is_empty());
    assert_eq!(library_size(&empty, p0), empty_lib_before);
}
