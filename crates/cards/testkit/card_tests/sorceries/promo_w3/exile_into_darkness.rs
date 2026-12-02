//! `cards/sorceries/promo_w3/exile_into_darkness.rs`, played.

#[allow(clippy::wildcard_imports)] // the parent's vocabulary and helpers
use super::*;
use baylee_core::generated::index;

// oracle_id = "bfa21cbc-8a04-4456-bf02-bae6b514d50a"
fn exile_into_darkness() -> CardIndex {
    card_index("bfa21cbc-8a04-4456-bf02-bae6b514d50a")
}

/// `Exile into Darkness` (`{4}{B}`): target player sacrifices a creature of
/// their choice with mana value 3 or less, ignoring higher mana values.
#[test]
fn exile_into_darkness_forces_sacrifice_of_creature_with_mv_three_or_less() {
    let p0 = PlayerId::new(0);
    let p1 = PlayerId::new(1);
    let mut engine = Duel::new(SEED, swamp())
        .battlefield(0, &[swamp(), swamp(), swamp(), swamp(), swamp()])
        .battlefield(
            1,
            &[index::GRIZZLY_BEARS, index::HILL_GIANT, fangren_hunter()],
        )
        .hand(0, &[exile_into_darkness()])
        .start();
    keep_mulligans(&mut engine);
    reach_main_phase(&mut engine, p0);

    let bears = on_battlefield(&engine, p1, index::GRIZZLY_BEARS).unwrap();

    cast_from_hand(&mut engine, p0, exile_into_darkness());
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
        panic!("expected P1 sacrifice prompt, got {:?}", engine.pending());
    };
    assert_eq!((player, min, max), (p1, 1, 1));
    assert_eq!(
        options,
        vec![bears],
        "only MV <= 3 creatures are legal sacrifice options"
    );

    engine
        .apply(
            p1,
            PlayerAction::ChooseObjects {
                objects: vec![bears],
            },
        )
        .unwrap();
    pass_until(&mut engine, stack_is_empty);

    assert!(in_graveyard(&engine, p1, index::GRIZZLY_BEARS).is_some());
    assert!(on_battlefield(&engine, p1, index::HILL_GIANT).is_some());
    assert!(on_battlefield(&engine, p1, fangren_hunter()).is_some());
}

/// `Exile into Darkness` graveyard upkeep trigger: fires only when you have
/// strictly more cards in hand than each opponent, letting you return it to hand.
#[test]
fn exile_into_darkness_returns_from_graveyard_only_with_strictly_larger_hand() {
    let p0 = PlayerId::new(0);
    let p1 = PlayerId::new(1);

    // Case 1: equal hand sizes (2 vs 2 after P1's draw) — does not trigger.
    let mut tied = Duel::new(SEED, swamp())
        .hand(0, &[exile_into_darkness(), swamp(), swamp()])
        .hand(1, &[plains()])
        .start();
    keep_mulligans(&mut tied);
    reach_main_phase(&mut tied, p0);
    hand_to_graveyard(&mut tied, p0, exile_into_darkness());

    reach_their_main_phase(&mut tied, p1);
    reach_main_phase(&mut tied, p0);
    assert!(
        in_graveyard(&tied, p0, exile_into_darkness()).is_some(),
        "equal hand size at upkeep must not return Exile into Darkness"
    );

    // Case 2: P0 has strictly more cards (4 vs 2 after P1's draw) — triggers and returns.
    let mut ahead = Duel::new(SEED, swamp())
        .hand(
            0,
            &[exile_into_darkness(), swamp(), swamp(), swamp(), swamp()],
        )
        .hand(1, &[plains()])
        .start();
    keep_mulligans(&mut ahead);
    reach_main_phase(&mut ahead, p0);
    hand_to_graveyard(&mut ahead, p0, exile_into_darkness());

    reach_their_main_phase(&mut ahead, p1);
    pass_until(&mut ahead, |e| matches!(e.pending(), Pending::YesNo { .. }));

    let Pending::YesNo { player, .. } = ahead.pending().clone() else {
        panic!("expected YesNo return prompt, got {:?}", ahead.pending());
    };
    assert_eq!(player, p0);
    ahead.apply(p0, PlayerAction::YesNo(true)).unwrap();
    pass_until(&mut ahead, stack_is_empty);

    assert!(
        in_hand(&ahead, p0, exile_into_darkness()).is_some(),
        "Exile into Darkness returned from graveyard to hand"
    );
    assert!(in_graveyard(&ahead, p0, exile_into_darkness()).is_none());
}
