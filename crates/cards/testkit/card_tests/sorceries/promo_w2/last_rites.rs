//! `Last Rites` (`ODY`), played.

#[allow(clippy::wildcard_imports)]
use super::*;
use baylee_core::generated::index;

fn last_rites() -> CardIndex {
    card_index("3196e1f4-7f94-4eb6-ae2b-ed11ba392552")
}

/// `Last Rites` lets the caster discard any number of cards, reveals target
/// player's hand, and forces that player to discard that many nonland cards
/// chosen by the caster (skipping lands, and still revealing when discarding 0).
#[test]
fn last_rites_discards_any_number_then_strips_matching_nonlands() {
    let (p0, p1) = (PlayerId::new(0), PlayerId::new(1));

    // Discard 2 cards -> strip 2 nonlands from opponent, leaving their land untouched.
    let mut engine = Duel::new(SEED, swamp())
        .battlefield(0, &[swamp(); 3])
        .hand(0, &[last_rites(), plains(), island(), forest()])
        .hand(1, &[plains(), index::GRIZZLY_BEARS, sol_ring()])
        .start();
    keep_mulligans(&mut engine);
    reach_main_phase(&mut engine, p0);

    let d1 = in_hand(&engine, p0, plains()).unwrap();
    let d2 = in_hand(&engine, p0, island()).unwrap();
    let keep = in_hand(&engine, p0, forest()).unwrap();
    let opp_land = in_hand(&engine, p1, plains()).unwrap();
    let opp_bear = in_hand(&engine, p1, index::GRIZZLY_BEARS).unwrap();
    let opp_ring = in_hand(&engine, p1, sol_ring()).unwrap();

    cast_from_hand(&mut engine, p0, last_rites());
    engine.apply(p0, PlayerAction::ChoosePlayer(p1)).unwrap();

    pass_until(&mut engine, |e| {
        matches!(e.pending(), Pending::ChooseCards { .. })
    });
    let Pending::ChooseCards {
        player,
        min,
        max,
        prompt,
        ..
    } = engine.pending().clone()
    else {
        unreachable!()
    };
    assert_eq!(
        (player, min, max, prompt),
        (p0, 0, 3, ChoicePrompt::Discard)
    );
    engine
        .apply(
            p0,
            PlayerAction::ChooseObjects {
                objects: vec![d1, d2],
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
        panic!("expected nonland strip choice, got {:?}", engine.pending());
    };
    assert_eq!((player, min, max, options.len()), (p0, 2, 2, 2));
    assert!(options.contains(&opp_bear) && options.contains(&opp_ring));
    assert!(!options.contains(&opp_land), "lands cannot be chosen");

    engine
        .apply(
            p0,
            PlayerAction::ChooseObjects {
                objects: vec![opp_bear, opp_ring],
            },
        )
        .unwrap();
    pass_until(&mut engine, |e| at_rest(e, p0));

    assert_eq!(engine.state().zones.list(ZoneLocation::Hand(p0)), &[keep]);
    assert_eq!(
        engine.state().zones.list(ZoneLocation::Hand(p1)),
        &[opp_land]
    );
    assert_eq!(
        engine.state().object(opp_bear).unwrap().zone,
        Zone::Graveyard
    );
    assert_eq!(
        engine.state().object(opp_ring).unwrap().zone,
        Zone::Graveyard
    );

    // Discard 0 cards -> opponent still reveals hand, discards nothing.
    let mut zero = Duel::new(SEED, swamp())
        .battlefield(0, &[swamp(); 3])
        .hand(0, &[last_rites(), forest()])
        .hand(1, &[sol_ring()])
        .start();
    keep_mulligans(&mut zero);
    reach_main_phase(&mut zero, p0);
    let log_start = zero.state().journal.entries().len();

    cast_from_hand(&mut zero, p0, last_rites());
    zero.apply(p0, PlayerAction::ChoosePlayer(p1)).unwrap();
    pass_until(&mut zero, |e| {
        matches!(e.pending(), Pending::ChooseCards { .. })
    });
    zero.apply(p0, PlayerAction::ChooseObjects { objects: vec![] })
        .unwrap();
    pass_until(&mut zero, |e| at_rest(e, p0));

    let revealed = zero.state().journal.entries()[log_start..]
        .iter()
        .any(|entry| matches!(entry.event, GameEvent::Revealed { player, .. } if player == p1));
    assert!(
        revealed,
        "target player still reveals hand when 0 discarded"
    );
    assert_eq!(zero.state().zones.list(ZoneLocation::Hand(p1)).len(), 1);
}
