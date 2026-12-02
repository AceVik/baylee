//! `crates/cards/sets/1998/src/p02/eye_spy.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;

fn eye_spy() -> CardIndex {
    card_index("0fef3f4f-18b6-452c-a634-c870709abcf5")
}

/// Eye Spy ({U}) looks at the top card of target player's library and lets
/// the caster put that card into their graveyard or leave it on top.
#[test]
fn eye_spy_may_put_top_card_in_graveyard_or_leave_it_on_top() {
    let (p0, p1) = (PlayerId::new(0), PlayerId::new(1));

    // Branch 1: target opponent, put their top card into their graveyard.
    let mut mill = Duel::new(4013, forest())
        .battlefield(0, &[island()])
        .hand(0, &[eye_spy()])
        .hand(1, &[sol_ring()])
        .start();
    keep_mulligans(&mut mill);
    reach_main_phase(&mut mill, p0);

    let p1_top = hand_to_library_top(&mut mill, p1, sol_ring());
    let p1_lib_before = library_size(&mill, p1);
    cast_from_hand(&mut mill, p0, eye_spy());
    let Pending::ChoosePlayer { player, options } = mill.pending().clone() else {
        panic!("expected target player choice, got {:?}", mill.pending());
    };
    assert_eq!(player, p0);
    assert_eq!(options, vec![p0, p1], "any player may be targeted");
    mill.apply(p0, PlayerAction::ChoosePlayer(p1)).unwrap();

    pass_until(&mut mill, |e| {
        matches!(e.pending(), Pending::ChooseCards { .. })
    });
    let Pending::ChooseCards {
        player,
        options,
        min,
        max,
        ..
    } = mill.pending().clone()
    else {
        unreachable!("stopped on ChooseCards")
    };
    assert_eq!(player, p0);
    assert_eq!((min, max), (0, 1));
    assert_eq!(options, vec![p1_top]);
    mill.apply(
        p0,
        PlayerAction::ChooseObjects {
            objects: vec![p1_top],
        },
    )
    .unwrap();
    pass_until(&mut mill, |e| at_rest(e, p0));

    assert!(in_graveyard(&mill, p1, sol_ring()).is_some());
    assert_eq!(library_size(&mill, p1), p1_lib_before - 1);
    assert!(in_graveyard(&mill, p0, eye_spy()).is_some());

    // Branch 2: target self and decline, leaving the card on top of the library.
    let mut keep = Duel::new(4014, forest())
        .battlefield(0, &[island()])
        .hand(0, &[eye_spy(), sol_ring()])
        .start();
    keep_mulligans(&mut keep);
    reach_main_phase(&mut keep, p0);

    let p0_top = hand_to_library_top(&mut keep, p0, sol_ring());
    let p0_lib_before = library_size(&keep, p0);
    cast_from_hand(&mut keep, p0, eye_spy());
    keep.apply(p0, PlayerAction::ChoosePlayer(p0)).unwrap();

    pass_until(&mut keep, |e| {
        matches!(e.pending(), Pending::ChooseCards { .. })
    });
    let Pending::ChooseCards {
        player,
        options,
        min,
        max,
        ..
    } = keep.pending().clone()
    else {
        unreachable!("stopped on ChooseCards")
    };
    assert_eq!(player, p0);
    assert_eq!((min, max), (0, 1));
    assert_eq!(options, vec![p0_top]);
    keep.apply(p0, PlayerAction::ChooseObjects { objects: vec![] })
        .unwrap();
    pass_until(&mut keep, |e| at_rest(e, p0));

    assert_eq!(library_size(&keep, p0), p0_lib_before);
    assert_eq!(
        keep.state()
            .zones
            .list(ZoneLocation::Library(p0))
            .last()
            .copied(),
        Some(p0_top),
        "declining leaves the looked-at card on top of the library"
    );
    assert!(in_graveyard(&keep, p0, sol_ring()).is_none());
}
