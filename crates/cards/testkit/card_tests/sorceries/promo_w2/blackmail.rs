//! `Blackmail` (`ONS`), played.

#[allow(clippy::wildcard_imports)]
use super::*;
use baylee_core::generated::index;

fn blackmail() -> CardIndex {
    card_index("2dc6da5d-c4d1-4f2c-8f46-11a935bc0044")
}

/// `Blackmail` has target player choose three cards from their hand to reveal,
/// then lets the caster choose one of those revealed cards (including lands) to
/// discard, clamping to hand size when the target holds fewer than three cards.
#[test]
fn blackmail_reveals_three_and_discards_one_of_them_including_lands() {
    let (p0, p1) = (PlayerId::new(0), PlayerId::new(1));
    let mut engine = Duel::new(SEED, swamp())
        .battlefield(0, &[swamp()])
        .hand(0, &[blackmail()])
        .hand(
            1,
            &[
                plains(),
                index::GRIZZLY_BEARS,
                index::HILL_GIANT,
                sol_ring(),
            ],
        )
        .start();
    keep_mulligans(&mut engine);
    reach_main_phase(&mut engine, p0);

    let land_id = in_hand(&engine, p1, plains()).unwrap();
    let bear_id = in_hand(&engine, p1, index::GRIZZLY_BEARS).unwrap();
    let giant_id = in_hand(&engine, p1, index::HILL_GIANT).unwrap();
    let hidden_ring = in_hand(&engine, p1, sol_ring()).unwrap();

    cast_from_hand(&mut engine, p0, blackmail());
    engine.apply(p0, PlayerAction::ChoosePlayer(p1)).unwrap();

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
        unreachable!()
    };
    assert_eq!((player, min, max, options.len()), (p1, 3, 3, 4));
    engine
        .apply(
            p1,
            PlayerAction::ChooseObjects {
                objects: vec![land_id, bear_id, giant_id],
            },
        )
        .unwrap();

    let Pending::ChooseCards {
        player,
        options,
        min,
        max,
        ..
    } = engine.pending().clone()
    else {
        panic!("expected caster discard choice, got {:?}", engine.pending());
    };
    assert_eq!((player, min, max, options.len()), (p0, 1, 1, 3));
    assert!(
        !options.contains(&hidden_ring),
        "unrevealed card cannot be chosen"
    );
    assert!(options.contains(&land_id), "lands are legal choices");
    engine
        .apply(
            p0,
            PlayerAction::ChooseObjects {
                objects: vec![land_id],
            },
        )
        .unwrap();
    pass_until(&mut engine, |e| at_rest(e, p0));

    assert_eq!(
        engine.state().object(land_id).unwrap().zone,
        Zone::Graveyard
    );
    assert_eq!(engine.state().zones.list(ZoneLocation::Hand(p1)).len(), 3);
    assert!(
        engine
            .state()
            .zones
            .list(ZoneLocation::Hand(p1))
            .contains(&hidden_ring)
    );

    // Fewer than three cards in hand -> reveals all remaining cards (2 of 2).
    let mut small = Duel::new(SEED, swamp())
        .battlefield(0, &[swamp()])
        .hand(0, &[blackmail()])
        .hand(1, &[plains(), sol_ring()])
        .start();
    keep_mulligans(&mut small);
    reach_main_phase(&mut small, p0);
    let p_id = in_hand(&small, p1, plains()).unwrap();
    let r_id = in_hand(&small, p1, sol_ring()).unwrap();

    cast_from_hand(&mut small, p0, blackmail());
    small.apply(p0, PlayerAction::ChoosePlayer(p1)).unwrap();
    pass_until(&mut small, |e| {
        matches!(e.pending(), Pending::ChooseCards { .. })
    });
    let Pending::ChooseCards {
        player, min, max, ..
    } = small.pending().clone()
    else {
        unreachable!()
    };
    assert_eq!((player, min, max), (p1, 2, 2));
    small
        .apply(
            p1,
            PlayerAction::ChooseObjects {
                objects: vec![p_id, r_id],
            },
        )
        .unwrap();
    small
        .apply(
            p0,
            PlayerAction::ChooseObjects {
                objects: vec![r_id],
            },
        )
        .unwrap();
    pass_until(&mut small, |e| at_rest(e, p0));

    assert_eq!(small.state().object(r_id).unwrap().zone, Zone::Graveyard);
    assert_eq!(small.state().zones.list(ZoneLocation::Hand(p1)), &[p_id]);
}
