//! `cards/sorceries/promo_w4/rift_bolt.rs`, played.

#[allow(clippy::wildcard_imports)] // the parent's vocabulary and helpers
use super::*;
use baylee_core::generated::index;

// oracle_id = "2b8afa9f-4236-4c02-a8d5-3c145caecfd6"
fn rift_bolt() -> CardIndex {
    card_index("2b8afa9f-4236-4c02-a8d5-3c145caecfd6")
}

/// `Rift Bolt` (`{2}{R}`, Suspend 1—`{R}`): deals 3 damage to any target when
/// cast from hand or when cast free on your next upkeep from suspend 1.
#[test]
fn rift_bolt_deals_three_from_hand_and_after_suspend_one() {
    let p0 = PlayerId::new(0);
    let p1 = PlayerId::new(1);

    // Case 1: cast from hand for {2}{R} targeting opponent.
    let mut cast = Duel::new(SEED, mountain())
        .at_revision(baylee_core::preset::RULES_REVISION)
        .battlefield(0, &[mountain(), mountain(), mountain()])
        .hand(0, &[rift_bolt()])
        .start();
    keep_mulligans(&mut cast);
    reach_main_phase(&mut cast, p0);

    cast_from_hand(&mut cast, p0, rift_bolt());
    cast.apply(
        p0,
        PlayerAction::ChooseTargets {
            objects: vec![],
            players: vec![p1],
        },
    )
    .unwrap();
    pass_until(&mut cast, stack_is_empty);
    assert_eq!(cast.state().players[1].life, 17);

    // Case 2: suspend for {R} with 1 time counter -> casts free on turn 3 upkeep to kill 3/3.
    let mut susp = Duel::new(SEED, mountain())
        .at_revision(baylee_core::preset::RULES_REVISION)
        .battlefield(0, &[mountain()])
        .battlefield(1, &[index::HILL_GIANT])
        .hand(0, &[rift_bolt()])
        .start();
    keep_mulligans(&mut susp);
    reach_main_phase(&mut susp, p0);

    let card = in_hand(&susp, p0, rift_bolt()).unwrap();
    let giant = on_battlefield(&susp, p1, index::HILL_GIANT).unwrap();
    tap_all_mana(&mut susp, p0);
    susp.apply(p0, PlayerAction::Suspend { card }).unwrap();
    assert_eq!(susp.state().object(card).unwrap().zone, Zone::Exile);
    assert_eq!(counters_on(&susp, card, CounterKind::Time), 1);

    accept_free_cast(&mut susp, p0);
    pass_until(&mut susp, |e| {
        matches!(e.pending(), Pending::ChooseTargets { .. })
    });
    assert_eq!(
        susp.state().turn.number,
        3,
        "casts on P0's very next upkeep after Suspend 1"
    );
    aim_at(&mut susp, p0, giant);
    pass_until(&mut susp, stack_is_empty);

    assert!(in_graveyard(&susp, p1, index::HILL_GIANT).is_some());
    assert_eq!(susp.state().object(card).unwrap().zone, Zone::Graveyard);
}
