//! `cards/sorceries/promo_w4/divine_congregation.rs`, played.

#[allow(clippy::wildcard_imports)] // the parent's vocabulary and helpers
use super::*;
use baylee_core::generated::index;

// oracle_id = "a2fc892b-3840-45a0-bb1c-0d2cf7d14f2f"
fn divine_congregation() -> CardIndex {
    card_index("a2fc892b-3840-45a0-bb1c-0d2cf7d14f2f")
}

/// `Divine Congregation` (`{3}{W}`, Suspend 5—`{1}{W}`): gains 2 life for each
/// creature target player controls, and suspends for `{1}{W}` with five time
/// counters to cast free on the fifth upkeep.
#[test]
fn divine_congregation_gains_two_per_target_players_creature_and_suspends() {
    let p0 = PlayerId::new(0);
    let p1 = PlayerId::new(1);

    // Case 1: cast from hand targeting opponent with 3 creatures -> +6 life.
    let mut cast = Duel::new(SEED, plains())
        .at_revision(baylee_core::preset::RULES_REVISION)
        .battlefield(
            0,
            &[plains(), plains(), plains(), plains(), index::GRIZZLY_BEARS],
        )
        .battlefield(
            1,
            &[
                index::GRIZZLY_BEARS,
                index::HILL_GIANT,
                index::SAVANNAH_LIONS,
            ],
        )
        .hand(0, &[divine_congregation()])
        .start();
    keep_mulligans(&mut cast);
    reach_main_phase(&mut cast, p0);

    cast_from_hand(&mut cast, p0, divine_congregation());
    let Pending::ChoosePlayer { player, options } = cast.pending().clone() else {
        panic!("expected player target choice, got {:?}", cast.pending());
    };
    assert_eq!(player, p0);
    assert!(options.contains(&p0) && options.contains(&p1));
    cast.apply(p0, PlayerAction::ChoosePlayer(p1)).unwrap();
    pass_until(&mut cast, stack_is_empty);

    assert_eq!(cast.state().players[0].life, 26);

    // Case 2: suspend for {1}{W} with 5 time counters -> casts free on turn 11.
    let mut susp = Duel::new(SEED, plains())
        .at_revision(baylee_core::preset::RULES_REVISION)
        .battlefield(0, &[plains(), plains()])
        .battlefield(1, &[index::GRIZZLY_BEARS, index::HILL_GIANT])
        .hand(0, &[divine_congregation()])
        .start();
    keep_mulligans(&mut susp);
    reach_main_phase(&mut susp, p0);

    let card = in_hand(&susp, p0, divine_congregation()).unwrap();
    tap_all_mana(&mut susp, p0);
    assert!(priority_offer(&susp).suspendable.contains(&card));
    susp.apply(p0, PlayerAction::Suspend { card }).unwrap();
    assert_eq!(susp.state().object(card).unwrap().zone, Zone::Exile);
    assert_eq!(counters_on(&susp, card, CounterKind::Time), 5);
    for _ in 0..4 {
        assert!(walk_to_own_main(&mut susp, p1));
        assert!(walk_to_own_main(&mut susp, p0));
    }

    accept_free_cast(&mut susp, p0);
    pass_until(&mut susp, |e| {
        matches!(e.pending(), Pending::ChoosePlayer { .. })
    });
    assert_eq!(
        susp.state().turn.number,
        11,
        "casts on P0's fifth upkeep after suspension"
    );
    susp.apply(p0, PlayerAction::ChoosePlayer(p1)).unwrap();
    pass_until(&mut susp, stack_is_empty);

    assert_eq!(susp.state().players[0].life, 24);
    assert_eq!(susp.state().object(card).unwrap().zone, Zone::Graveyard);
}
