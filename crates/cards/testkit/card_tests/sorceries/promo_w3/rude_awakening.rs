//! `cards/sorceries/promo_w3/rude_awakening.rs`, played.

#[allow(clippy::wildcard_imports)] // the parent's vocabulary and helpers
use super::*;

// oracle_id = "685a7f67-6809-4386-990f-c52d1846a584"
fn rude_awakening() -> CardIndex {
    card_index("685a7f67-6809-4386-990f-c52d1846a584")
}

/// `Rude Awakening` (`{4}{G}`, Entwine `{2}{G}`): Mode 0 untaps all lands you
/// control, Mode 1 animates your lands into 2/2 creatures that are still lands
/// until end of turn, and Entwine does both for `{6}{G}{G}`.
#[test]
fn rude_awakening_plays_untap_mode_animate_mode_and_entwine() {
    let p0 = PlayerId::new(0);
    let p1 = PlayerId::new(1);
    let mut engine = Duel::new(SEED, forest())
        .battlefield(
            0,
            &[
                forest(),
                forest(),
                forest(),
                forest(),
                forest(),
                forest(),
                forest(),
                forest(),
            ],
        )
        .battlefield(1, &[plains()])
        .hand(0, &[rude_awakening(), rude_awakening(), rude_awakening()])
        .start();
    keep_mulligans(&mut engine);
    reach_main_phase(&mut engine, p0);

    let p0_forests = all_on_battlefield(&engine, p0, forest());
    let p1_plains = on_battlefield(&engine, p1, plains()).unwrap();

    // 1. Mode 0: tap 5 Forests to cast -> untaps all of them, none animated.
    tap_mana_where(&mut engine, p0, |id| p0_forests[..5].contains(&id));
    cast_with_floating(&mut engine, p0, rude_awakening());
    let m0 = choose_cast_kind(&engine, CastModeKind::Mode(0));
    engine.apply(p0, PlayerAction::ChooseMode(m0)).unwrap();
    pass_until(&mut engine, stack_is_empty);

    for &land in &p0_forests {
        assert!(!is_tapped(&engine, land), "Mode 0 untapped all your lands");
        assert!(
            !engine
                .state()
                .object(land)
                .unwrap()
                .characteristics()
                .types
                .contains(TypeSet::CREATURE),
            "Mode 0 does not animate lands"
        );
    }

    // 2. Mode 1: tap 5 Forests to cast -> animates all your lands into 2/2
    //    creatures that are still lands (leaving tapped ones tapped, P1 untouched).
    tap_mana_where(&mut engine, p0, |id| p0_forests[..5].contains(&id));
    cast_with_floating(&mut engine, p0, rude_awakening());
    let m1 = choose_cast_kind(&engine, CastModeKind::Mode(1));
    engine.apply(p0, PlayerAction::ChooseMode(m1)).unwrap();
    pass_until(&mut engine, stack_is_empty);

    assert!(is_tapped(&engine, p0_forests[0]), "Mode 1 does not untap");
    for &land in &p0_forests {
        let types = engine.state().object(land).unwrap().characteristics().types;
        assert!(types.contains(TypeSet::CREATURE) && types.contains(TypeSet::LAND));
        assert_eq!(pt(&engine, land), (2, 2));
    }
    assert!(
        !engine
            .state()
            .object(p1_plains)
            .unwrap()
            .characteristics()
            .types
            .contains(TypeSet::CREATURE),
        "opponent's lands are unaffected"
    );

    // Animation wears off at end of turn.
    reach_their_main_phase(&mut engine, p1);
    assert!(
        !engine
            .state()
            .object(p0_forests[0])
            .unwrap()
            .characteristics()
            .types
            .contains(TypeSet::CREATURE),
        "land animation wore off at end of turn"
    );

    // 3. Entwine ({6}{G}{G} = 8 mana): untaps ALL 8 Forests AND animates them into 2/2s.
    reach_their_main_phase(&mut engine, p0);
    tap_all_mana(&mut engine, p0);
    cast_with_floating(&mut engine, p0, rude_awakening());
    let both = choose_cast_kind(&engine, CastModeKind::Modes(3));
    engine.apply(p0, PlayerAction::ChooseMode(both)).unwrap();
    pass_until(&mut engine, stack_is_empty);

    for &land in &p0_forests {
        assert!(!is_tapped(&engine, land), "Entwine untapped every Forest");
        let types = engine.state().object(land).unwrap().characteristics().types;
        assert!(types.contains(TypeSet::CREATURE) && types.contains(TypeSet::LAND));
        assert_eq!(pt(&engine, land), (2, 2));
    }
}
