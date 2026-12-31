//! `cards/sorceries/promo_w4/wheel_of_fate.rs`, played.

#[allow(clippy::wildcard_imports)] // the parent's vocabulary and helpers
use super::*;
use baylee_core::color::{Color, ColorSet};

// oracle_id = "15e4938d-1cd3-4670-9de5-2dc10abe4c19"
fn wheel_of_fate() -> CardIndex {
    card_index("15e4938d-1cd3-4670-9de5-2dc10abe4c19")
}

/// `Wheel of Fate` (no mana cost, red color indicator, Suspend 4—`{1}{R}`):
/// cannot be cast normally from hand, suspends for `{1}{R}` with four time
/// counters, and on the fourth upkeep casts free so each player discards their
/// hand and draws seven cards.
#[test]
fn wheel_of_fate_is_red_uncastable_from_hand_and_wheels_after_suspend_four() {
    let p0 = PlayerId::new(0);
    let p1 = PlayerId::new(1);
    let mut engine = Duel::new(SEED, mountain())
        .at_revision(baylee_core::preset::RULES_REVISION)
        .battlefield(0, &[mountain(), mountain()])
        .hand(0, &[wheel_of_fate(), plains()])
        .hand(1, &[island(), forest()])
        .start();
    keep_mulligans(&mut engine);
    reach_main_phase(&mut engine, p0);

    let card = in_hand(&engine, p0, wheel_of_fate()).unwrap();
    let p0_plains = in_hand(&engine, p0, plains()).unwrap();
    let p1_island = in_hand(&engine, p1, island()).unwrap();

    assert_eq!(
        engine
            .state()
            .object(card)
            .unwrap()
            .characteristics()
            .colors,
        ColorSet::from_slice(&[Color::Red]),
        "Wheel of Fate is red via color indicator"
    );

    tap_all_mana(&mut engine, p0);
    let offer = priority_offer(&engine);
    assert!(
        !offer.castable.contains(&card),
        "Wheel of Fate has no mana cost and cannot be cast normally from hand"
    );
    assert!(
        offer.suspendable.contains(&card),
        "Suspend 4—{{1}}{{R}} is offered"
    );

    engine.apply(p0, PlayerAction::Suspend { card }).unwrap();
    assert_eq!(engine.state().object(card).unwrap().zone, Zone::Exile);
    assert_eq!(counters_on(&engine, card, CounterKind::Time), 4);
    for _ in 0..3 {
        assert!(walk_to_own_main(&mut engine, p1));
        assert!(walk_to_own_main(&mut engine, p0));
    }

    // Turns 3, 5, 7, 9 are P0's four upkeeps; on turn 9 upkeep Wheel of Fate resolves.
    accept_free_cast(&mut engine, p0);
    pass_until(&mut engine, |e| {
        e.state().turn.number == 9
            && e.state().object(card).unwrap().zone == Zone::Graveyard
            && stack_is_empty(e)
    });

    assert_eq!(
        engine.state().object(p0_plains).unwrap().zone,
        Zone::Graveyard,
        "P0 discarded prior hand"
    );
    assert_eq!(
        engine.state().object(p1_island).unwrap().zone,
        Zone::Graveyard,
        "P1 discarded prior hand"
    );
    assert_eq!(
        engine.state().zones.list(ZoneLocation::Hand(p0)).len(),
        7,
        "P0 drew seven fresh cards"
    );
    assert_eq!(
        engine.state().zones.list(ZoneLocation::Hand(p1)).len(),
        7,
        "P1 drew seven fresh cards"
    );
}
