//! `Bamboozle` (`ODY`), played.

#[allow(clippy::wildcard_imports)]
use super::*;

fn bamboozle() -> CardIndex {
    card_index("a1eccd85-d243-4d27-bf49-d3ac816159e4")
}

/// `Bamboozle` reveals the top four cards of target player's library, lets the
/// caster put two of them into that player's graveyard, and puts the other two
/// back on top of that player's library in the caster's chosen order.
#[test]
fn bamboozle_reveals_top_four_mills_two_and_reorders_rest_on_top() {
    let (p0, p1) = (PlayerId::new(0), PlayerId::new(1));
    let mut engine = Duel::new(SEED, island())
        .battlefield(0, &[island(); 3])
        .hand(0, &[bamboozle()])
        .hand(1, &[plains(), swamp(), mountain(), forest()])
        .start();
    keep_mulligans(&mut engine);
    reach_main_phase(&mut engine, p0);

    let c_plains = hand_to_library_top(&mut engine, p1, plains());
    let c_swamp = hand_to_library_top(&mut engine, p1, swamp());
    let c_mountain = hand_to_library_top(&mut engine, p1, mountain());
    let c_forest = hand_to_library_top(&mut engine, p1, forest());
    let log_start = engine.state().journal.entries().len();

    cast_from_hand(&mut engine, p0, bamboozle());
    let Pending::ChoosePlayer { .. } = engine.pending() else {
        panic!("expected ChoosePlayer, got {:?}", engine.pending());
    };
    engine.apply(p0, PlayerAction::ChoosePlayer(p1)).unwrap();

    pass_until(&mut engine, |e| {
        matches!(e.pending(), Pending::ChooseCards { .. })
    });
    let revealed_four = engine.state().journal.entries()[log_start..]
        .iter()
        .any(|entry| {
            matches!(
                &entry.event,
                GameEvent::Revealed { player, cards } if *player == p1 && cards.len() == 4
            )
        });
    assert!(revealed_four, "top four cards of target library revealed");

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
    assert_eq!((player, min, max, options.len()), (p0, 2, 2, 4));
    engine
        .apply(
            p0,
            PlayerAction::ChooseObjects {
                objects: vec![c_plains, c_forest],
            },
        )
        .unwrap();

    let Pending::Arrange {
        player,
        cards,
        piles,
        prompt,
    } = engine.pending().clone()
    else {
        panic!("expected Arrange for top two, got {:?}", engine.pending());
    };
    assert_eq!(player, p0);
    assert_eq!(prompt, ArrangePrompt::Order);
    assert_eq!(piles.len(), 1);
    assert_eq!(piles[0].place, ArrangePlace::LibraryTop);
    assert_eq!(cards.len(), 2);
    assert!(cards.contains(&c_swamp) && cards.contains(&c_mountain));

    // List top-to-bottom: Swamp on top, Mountain second from top.
    engine
        .apply(
            p0,
            PlayerAction::Arrange {
                piles: vec![vec![c_swamp, c_mountain]],
            },
        )
        .unwrap();
    pass_until(&mut engine, |e| at_rest(e, p0));

    let gy = engine.state().zones.list(ZoneLocation::Graveyard(p1));
    assert!(gy.contains(&c_plains) && gy.contains(&c_forest));
    assert_eq!(gy.len(), 2);

    let lib = engine.state().zones.list(ZoneLocation::Library(p1));
    assert_eq!(lib[lib.len() - 1], c_swamp, "Swamp placed on top");
    assert_eq!(lib[lib.len() - 2], c_mountain, "Mountain placed second");
}
