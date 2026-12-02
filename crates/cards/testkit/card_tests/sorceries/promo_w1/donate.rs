//! `crates/cards/sets/1999/src/uds/donate.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;
use baylee_core::generated::index;

fn donate() -> CardIndex {
    card_index("049d1fb2-cce7-40e7-a633-e84cf9782d89")
}

/// Donate ({2}{U}) targets any player and a permanent you control (never an
/// opponent's permanent), and gives that player indefinite control of it.
#[test]
fn donate_gives_target_player_permanent_control_of_target_permanent_you_control() {
    let (p0, p1) = (PlayerId::new(0), PlayerId::new(1));
    let mut engine = Duel::new(4012, forest())
        .battlefield(0, &[island(), island(), island(), index::GRIZZLY_BEARS])
        .battlefield(1, &[index::HILL_GIANT])
        .hand(0, &[donate()])
        .start();
    keep_mulligans(&mut engine);
    reach_main_phase(&mut engine, p0);

    let bears = on_battlefield(&engine, p0, index::GRIZZLY_BEARS).expect("P0 Bears");
    let giant = on_battlefield(&engine, p1, index::HILL_GIANT).expect("P1 Giant");

    cast_from_hand(&mut engine, p0, donate());
    let Pending::ChoosePlayer { player, options } = engine.pending().clone() else {
        panic!("expected target player choice, got {:?}", engine.pending());
    };
    assert_eq!(player, p0);
    assert_eq!(options, vec![p0, p1], "any player may be targeted");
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
            "expected second target choice (permanent you control), got {:?}",
            engine.pending()
        );
    };
    assert_eq!(player, p0);
    assert_eq!((min, max), (1, 1));
    assert!(options.contains(&bears));
    assert!(
        !options.contains(&giant),
        "Donate may only target a permanent you control"
    );
    engine
        .apply(
            p0,
            PlayerAction::ChooseTargets {
                objects: vec![bears],
                players: vec![],
            },
        )
        .unwrap();

    pass_until(&mut engine, |e| at_rest(e, p0));

    assert_eq!(
        engine
            .state()
            .object(bears)
            .expect("Bears exists")
            .controller,
        p1
    );
    assert_eq!(
        on_battlefield(&engine, p1, index::GRIZZLY_BEARS),
        Some(bears)
    );
    assert!(on_battlefield(&engine, p0, index::GRIZZLY_BEARS).is_none());
    assert!(in_graveyard(&engine, p0, donate()).is_some());

    // Control change is indefinite, not until end of turn.
    reach_their_main_phase(&mut engine, p1);
    assert_eq!(
        engine
            .state()
            .object(bears)
            .expect("Bears exists")
            .controller,
        p1
    );
}
