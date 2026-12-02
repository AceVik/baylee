//! `Syphon Mind` (`ONS`), played.

#[allow(clippy::wildcard_imports)]
use super::*;

fn syphon_mind() -> CardIndex {
    card_index("abc37d6c-6300-47b5-a679-9db5b83eb54f")
}

/// `Syphon Mind` makes each other player discard a card (never the caster) and
/// draws one card for each card actually discarded (0 if opponents have empty
/// hands).
#[test]
fn syphon_mind_makes_opponent_discard_and_draws_for_cards_discarded() {
    let (p0, p1) = (PlayerId::new(0), PlayerId::new(1));

    // Opponent holds 2 cards -> opponent discards 1, caster keeps own hand and draws 1.
    let mut engine = Duel::new(SEED, swamp())
        .battlefield(0, &[swamp(); 4])
        .hand(0, &[syphon_mind(), plains()])
        .hand(1, &[island(), mountain()])
        .start();
    keep_mulligans(&mut engine);
    reach_main_phase(&mut engine, p0);

    let p0_keep = in_hand(&engine, p0, plains()).unwrap();
    let p1_discard = in_hand(&engine, p1, island()).unwrap();
    let p0_lib = library_size(&engine, p0);

    cast_from_hand(&mut engine, p0, syphon_mind());
    pass_until(&mut engine, |e| {
        matches!(e.pending(), Pending::ChooseCards { .. })
    });
    let Pending::ChooseCards {
        player, min, max, ..
    } = engine.pending().clone()
    else {
        unreachable!()
    };
    assert_eq!((player, min, max), (p1, 1, 1));
    engine
        .apply(
            p1,
            PlayerAction::ChooseObjects {
                objects: vec![p1_discard],
            },
        )
        .unwrap();
    pass_until(&mut engine, |e| at_rest(e, p0));

    assert_eq!(
        engine.state().object(p1_discard).unwrap().zone,
        Zone::Graveyard
    );
    assert_eq!(engine.state().zones.list(ZoneLocation::Hand(p1)).len(), 1);
    assert_eq!(library_size(&engine, p0), p0_lib - 1);
    assert_eq!(engine.state().zones.list(ZoneLocation::Hand(p0)).len(), 2);
    assert!(
        engine
            .state()
            .zones
            .list(ZoneLocation::Hand(p0))
            .contains(&p0_keep)
    );

    // Opponent has empty hand -> 0 cards discarded -> caster draws 0.
    let mut empty = Duel::new(SEED, swamp())
        .battlefield(0, &[swamp(); 4])
        .hand(0, &[syphon_mind()])
        .start();
    keep_mulligans(&mut empty);
    reach_main_phase(&mut empty, p0);

    let lib_empty = library_size(&empty, p0);
    cast_from_hand(&mut empty, p0, syphon_mind());
    pass_until(&mut empty, |e| at_rest(e, p0));

    assert_eq!(library_size(&empty, p0), lib_empty);
    assert!(empty.state().zones.list(ZoneLocation::Hand(p0)).is_empty());
}
