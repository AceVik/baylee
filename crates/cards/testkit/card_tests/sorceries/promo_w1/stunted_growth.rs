//! `crates/cards/sets/1995/src/ice/stunted_growth.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;

fn stunted_growth() -> CardIndex {
    card_index("e3480c8f-15ad-451b-bb34-b129805569e1")
}

/// Stunted Growth ({3}{G}{G}) makes target player choose three cards from
/// their hand and put them on top of their library in their chosen order,
/// without revealing those cards.
#[test]
fn stunted_growth_puts_three_chosen_hand_cards_on_top_in_target_players_order() {
    let (p0, p1) = (PlayerId::new(0), PlayerId::new(1));
    let mut engine = Duel::new(4043, forest())
        .battlefield(0, &[forest(); 5])
        .hand(0, &[stunted_growth()])
        .hand(1, &[plains(), island(), swamp(), mountain()])
        .start();
    keep_mulligans(&mut engine);
    reach_main_phase(&mut engine, p0);

    let p1_plains = in_hand(&engine, p1, plains()).expect("P1 Plains");
    let p1_island = in_hand(&engine, p1, island()).expect("P1 Island");
    let p1_swamp = in_hand(&engine, p1, swamp()).expect("P1 Swamp");
    let p1_mountain = in_hand(&engine, p1, mountain()).expect("P1 Mountain");
    let p1_lib_before = library_size(&engine, p1);
    let journal_before = engine.state().journal.len();

    cast_from_hand(&mut engine, p0, stunted_growth());
    let Pending::ChoosePlayer { player, options } = engine.pending().clone() else {
        panic!("expected target player choice, got {:?}", engine.pending());
    };
    assert_eq!(player, p0);
    assert_eq!(options, vec![p0, p1], "any player may be targeted");
    engine.apply(p0, PlayerAction::ChoosePlayer(p1)).unwrap();

    pass_until(&mut engine, |e| {
        matches!(e.pending(), Pending::ChooseCards { .. })
    });
    let Pending::ChooseCards {
        player,
        options,
        min,
        max,
        prompt,
        ..
    } = engine.pending().clone()
    else {
        unreachable!("stopped on ChooseCards")
    };
    assert_eq!(player, p1, "the targeted player chooses their own cards");
    assert_eq!(prompt, ChoicePrompt::PutBackOnTop);
    assert_eq!((min, max), (3, 3));
    assert_eq!(options.len(), 4);

    engine
        .apply(
            p1,
            PlayerAction::ChooseObjects {
                objects: vec![p1_plains, p1_island, p1_swamp],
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
        panic!(
            "expected top-library order choice, got {:?}",
            engine.pending()
        );
    };
    assert_eq!(player, p1, "the targeted player chooses the top order");
    assert_eq!(prompt, ArrangePrompt::Order);
    assert_eq!(cards.len(), 3);
    assert_eq!(
        piles,
        vec![ArrangePile::all_of(ArrangePlace::LibraryTop, 3)]
    );

    let top_order = vec![p1_swamp, p1_plains, p1_island];
    engine
        .apply(
            p1,
            PlayerAction::Arrange {
                piles: vec![top_order.clone()],
            },
        )
        .unwrap();
    pass_until(&mut engine, |e| at_rest(e, p0));

    assert_eq!(
        engine.state().zones.list(ZoneLocation::Hand(p1)),
        &vec![p1_mountain]
    );
    assert_eq!(library_size(&engine, p1), p1_lib_before + 3);
    let actual_top: Vec<ObjectId> = engine
        .state()
        .zones
        .list(ZoneLocation::Library(p1))
        .iter()
        .rev()
        .take(3)
        .copied()
        .collect();
    assert_eq!(actual_top, top_order);
    assert!(
        !engine.state().journal.entries()[journal_before..]
            .iter()
            .any(|e| matches!(e.event, GameEvent::Revealed { .. })),
        "cards placed on top from hand are not revealed"
    );
    assert!(in_graveyard(&engine, p0, stunted_growth()).is_some());
}
