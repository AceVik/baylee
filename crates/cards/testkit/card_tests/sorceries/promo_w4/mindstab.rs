//! `cards/sorceries/promo_w4/mindstab.rs`, played.

#[allow(clippy::wildcard_imports)] // the parent's vocabulary and helpers
use super::*;

// oracle_id = "338c06ec-47b5-47e7-9fe1-39ff381b36a5"
fn mindstab() -> CardIndex {
    card_index("338c06ec-47b5-47e7-9fe1-39ff381b36a5")
}

/// `Mindstab` (`{5}{B}`, Suspend 4—`{B}`): forces target player to discard
/// three cards when cast from hand, and suspends for `{B}` with four time
/// counters to cast free on the fourth upkeep.
#[test]
fn mindstab_makes_target_player_discard_three_from_hand_and_suspend() {
    let p0 = PlayerId::new(0);
    let p1 = PlayerId::new(1);

    // Case 1: cast from hand for {5}{B}.
    let mut cast = Duel::new(SEED, swamp())
        .at_revision(baylee_core::preset::RULES_REVISION)
        .battlefield(0, &[swamp(), swamp(), swamp(), swamp(), swamp(), swamp()])
        .hand(0, &[mindstab()])
        .hand(1, &[plains(), island(), mountain(), forest()])
        .start();
    keep_mulligans(&mut cast);
    reach_main_phase(&mut cast, p0);

    cast_from_hand(&mut cast, p0, mindstab());
    cast.apply(p0, PlayerAction::ChoosePlayer(p1)).unwrap();
    pass_until(&mut cast, |e| {
        matches!(e.pending(), Pending::ChooseCards { .. })
    });

    let Pending::ChooseCards {
        player,
        options,
        min,
        max,
        ..
    } = cast.pending().clone()
    else {
        panic!("expected P1 discard prompt, got {:?}", cast.pending());
    };
    assert_eq!((player, min, max), (p1, 3, 3));
    cast.apply(
        p1,
        PlayerAction::ChooseObjects {
            objects: options[..3].to_vec(),
        },
    )
    .unwrap();
    pass_until(&mut cast, stack_is_empty);

    assert_eq!(cast.state().zones.list(ZoneLocation::Hand(p1)).len(), 1);
    assert_eq!(
        cast.state().zones.list(ZoneLocation::Graveyard(p1)).len(),
        3
    );

    // Case 2: suspend for {B} with 4 time counters -> casts free on turn 9 upkeep.
    let mut susp = Duel::new(SEED, swamp())
        .at_revision(baylee_core::preset::RULES_REVISION)
        .battlefield(0, &[swamp()])
        .hand(0, &[mindstab()])
        .hand(1, &[plains(), island()])
        .start();
    keep_mulligans(&mut susp);
    reach_main_phase(&mut susp, p0);

    let card = in_hand(&susp, p0, mindstab()).unwrap();
    tap_all_mana(&mut susp, p0);
    susp.apply(p0, PlayerAction::Suspend { card }).unwrap();
    assert_eq!(susp.state().object(card).unwrap().zone, Zone::Exile);
    assert_eq!(counters_on(&susp, card, CounterKind::Time), 4);
    for _ in 0..3 {
        assert!(walk_to_own_main(&mut susp, p1));
        assert!(walk_to_own_main(&mut susp, p0));
    }

    accept_free_cast(&mut susp, p0);
    pass_until(&mut susp, |e| {
        matches!(e.pending(), Pending::ChoosePlayer { .. })
    });
    assert_eq!(
        susp.state().turn.number,
        9,
        "casts on P0's fourth upkeep after suspension"
    );
    let p1_hand_before = susp.state().zones.list(ZoneLocation::Hand(p1)).len();
    susp.apply(p0, PlayerAction::ChoosePlayer(p1)).unwrap();

    pass_until(&mut susp, |e| {
        matches!(e.pending(), Pending::ChooseCards { .. })
    });
    let Pending::ChooseCards {
        player,
        options,
        min,
        max,
        ..
    } = susp.pending().clone()
    else {
        panic!("expected P1 discard prompt, got {:?}", susp.pending());
    };
    assert_eq!((player, min, max), (p1, 3, 3));
    susp.apply(
        p1,
        PlayerAction::ChooseObjects {
            objects: options[..3].to_vec(),
        },
    )
    .unwrap();
    pass_until(&mut susp, stack_is_empty);

    assert_eq!(
        susp.state().zones.list(ZoneLocation::Hand(p1)).len(),
        p1_hand_before - 3
    );
    assert_eq!(susp.state().object(card).unwrap().zone, Zone::Graveyard);
}
