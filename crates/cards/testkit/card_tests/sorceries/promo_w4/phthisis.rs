//! `cards/sorceries/promo_w4/phthisis.rs`, played.

#[allow(clippy::wildcard_imports)] // the parent's vocabulary and helpers
use super::*;

// oracle_id = "530f088d-bfa1-4410-b1aa-ade8abdb2b7a"
fn phthisis() -> CardIndex {
    card_index("530f088d-bfa1-4410-b1aa-ade8abdb2b7a")
}

/// `Phthisis` (`{3}{B}{B}{B}{B}`, Suspend 5—`{1}{B}`): destroys target creature
/// and makes its controller lose life equal to its power plus toughness (even
/// if indestructible), and casts free after suspending for five upkeeps.
#[test]
fn phthisis_destroys_and_drains_power_plus_toughness_and_suspends() {
    let p0 = PlayerId::new(0);
    let p1 = PlayerId::new(1);

    // Case 1: cast from hand against 4/4 Fangren Hunter (loses 8) and indestructible 3/3 (loses 6).
    let mut cast = Duel::new(SEED, swamp())
        .at_revision(baylee_core::preset::RULES_REVISION)
        .battlefield(
            0,
            &[
                swamp(),
                swamp(),
                swamp(),
                swamp(),
                swamp(),
                swamp(),
                swamp(),
                swamp(),
                swamp(),
                swamp(),
                swamp(),
                swamp(),
                swamp(),
                swamp(),
            ],
        )
        .battlefield(1, &[fangren_hunter(), darksteel_gargoyle()])
        .hand(0, &[phthisis(), phthisis()])
        .start();
    keep_mulligans(&mut cast);
    reach_main_phase(&mut cast, p0);

    let swamps = all_on_battlefield(&cast, p0, swamp());
    let hunter = on_battlefield(&cast, p1, fangren_hunter()).unwrap();
    let gargoyle = on_battlefield(&cast, p1, darksteel_gargoyle()).unwrap();

    tap_mana_where(&mut cast, p0, |id| swamps[..7].contains(&id));
    cast_with_floating(&mut cast, p0, phthisis());
    aim_at(&mut cast, p0, hunter);
    pass_until(&mut cast, stack_is_empty);

    assert!(in_graveyard(&cast, p1, fangren_hunter()).is_some());
    assert_eq!(cast.state().players[1].life, 12, "4 + 4 = 8 life lost");

    tap_mana_where(&mut cast, p0, |id| swamps[7..14].contains(&id));
    cast_with_floating(&mut cast, p0, phthisis());
    aim_at(&mut cast, p0, gargoyle);
    pass_until(&mut cast, stack_is_empty);

    assert!(
        on_battlefield(&cast, p1, darksteel_gargoyle()).is_some(),
        "indestructible creature survives destruction"
    );
    assert_eq!(
        cast.state().players[1].life,
        6,
        "controller still loses 3 + 3 = 6 life even if target is indestructible"
    );

    // Case 2: suspend for {1}{B} with 5 time counters -> casts free on turn 11 upkeep.
    let mut susp = Duel::new(SEED, swamp())
        .at_revision(baylee_core::preset::RULES_REVISION)
        .battlefield(0, &[swamp(), swamp()])
        .battlefield(1, &[fangren_hunter()])
        .hand(0, &[phthisis()])
        .start();
    keep_mulligans(&mut susp);
    reach_main_phase(&mut susp, p0);

    let card = in_hand(&susp, p0, phthisis()).unwrap();
    let s_hunter = on_battlefield(&susp, p1, fangren_hunter()).unwrap();
    tap_all_mana(&mut susp, p0);
    susp.apply(p0, PlayerAction::Suspend { card }).unwrap();
    assert_eq!(susp.state().object(card).unwrap().zone, Zone::Exile);
    assert_eq!(counters_on(&susp, card, CounterKind::Time), 5);
    for _ in 0..4 {
        assert!(walk_to_own_main(&mut susp, p1));
        assert!(walk_to_own_main(&mut susp, p0));
    }

    accept_free_cast(&mut susp, p0);
    pass_until(&mut susp, |e| {
        matches!(e.pending(), Pending::ChooseTargets { .. })
    });
    assert_eq!(
        susp.state().turn.number,
        11,
        "casts on P0's fifth upkeep after suspension"
    );
    aim_at(&mut susp, p0, s_hunter);
    pass_until(&mut susp, stack_is_empty);

    assert!(in_graveyard(&susp, p1, fangren_hunter()).is_some());
    assert_eq!(susp.state().players[1].life, 12);
    assert_eq!(susp.state().object(card).unwrap().zone, Zone::Graveyard);
}
