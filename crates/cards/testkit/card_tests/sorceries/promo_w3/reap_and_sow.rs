//! `cards/sorceries/promo_w3/reap_and_sow.rs`, played.

#[allow(clippy::wildcard_imports)] // the parent's vocabulary and helpers
use super::*;

// oracle_id = "efce3575-66ee-412f-af5b-961fd242bbde"
fn reap_and_sow() -> CardIndex {
    card_index("efce3575-66ee-412f-af5b-961fd242bbde")
}

/// `Reap and Sow` (`{3}{G}`, Entwine `{1}{G}`): Mode 0 destroys target land,
/// Mode 1 searches for any land card (including nonbasic) onto the battlefield
/// untapped, and Entwine does both for `{4}{G}{G}`.
#[test]
fn reap_and_sow_plays_destroy_mode_search_mode_and_entwine() {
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
                forest(),
                forest(),
                forest(),
                forest(),
                forest(),
                forest(),
            ],
        )
        .battlefield(1, &[plains(), island()])
        .hand(
            0,
            &[reap_and_sow(), reap_and_sow(), reap_and_sow(), badlands()],
        )
        .start();
    keep_mulligans(&mut engine);
    reach_main_phase(&mut engine, p0);

    let badlands_id = in_hand(&engine, p0, badlands()).unwrap();
    hand_to_library_top(&mut engine, p0, badlands());

    let p0_forests = all_on_battlefield(&engine, p0, forest());
    let p1_plains = on_battlefield(&engine, p1, plains()).unwrap();
    let p1_island = on_battlefield(&engine, p1, island()).unwrap();

    // 1. Mode 0: destroy target land only.
    tap_mana_where(&mut engine, p0, |id| p0_forests[..4].contains(&id));
    cast_with_floating(&mut engine, p0, reap_and_sow());
    let m0 = choose_cast_kind(&engine, CastModeKind::Mode(0));
    engine.apply(p0, PlayerAction::ChooseMode(m0)).unwrap();
    aim_at(&mut engine, p0, p1_plains);
    pass_until(&mut engine, stack_is_empty);

    assert!(in_graveyard(&engine, p1, plains()).is_some());
    assert_eq!(lands_of(&engine, p0).len(), 14);

    // 2. Mode 1: search for any land (including nonbasic Badlands) onto battlefield untapped.
    tap_mana_where(&mut engine, p0, |id| p0_forests[4..8].contains(&id));
    cast_with_floating(&mut engine, p0, reap_and_sow());
    let m1 = choose_cast_kind(&engine, CastModeKind::Mode(1));
    engine.apply(p0, PlayerAction::ChooseMode(m1)).unwrap();
    pass_until(&mut engine, |e| {
        matches!(e.pending(), Pending::ChooseCards { .. })
    });
    let Pending::ChooseCards { options, .. } = engine.pending().clone() else {
        panic!("expected library search prompt, got {:?}", engine.pending());
    };
    assert!(
        options.contains(&badlands_id),
        "nonbasic Badlands is a legal land choice for Reap and Sow"
    );
    engine
        .apply(
            p0,
            PlayerAction::ChooseObjects {
                objects: vec![badlands_id],
            },
        )
        .unwrap();
    pass_until(&mut engine, stack_is_empty);

    assert_eq!(
        engine.state().object(badlands_id).unwrap().zone,
        Zone::Battlefield
    );
    assert!(
        !is_tapped(&engine, badlands_id),
        "searched land enters untapped"
    );
    assert!(
        on_battlefield(&engine, p1, island()).is_some(),
        "Mode 1 does not destroy a land"
    );

    // 3. Entwine ({4}{G}{G} = 6 mana): destroy P1's Island AND fetch a Forest untapped.
    tap_mana_where(&mut engine, p0, |id| p0_forests[8..14].contains(&id));
    cast_with_floating(&mut engine, p0, reap_and_sow());
    let both = choose_cast_kind(&engine, CastModeKind::Modes(3));
    engine.apply(p0, PlayerAction::ChooseMode(both)).unwrap();
    aim_at(&mut engine, p0, p1_island);
    pass_until(&mut engine, |e| {
        matches!(e.pending(), Pending::ChooseCards { .. })
    });
    let Pending::ChooseCards { options, .. } = engine.pending().clone() else {
        panic!(
            "expected entwined search prompt, got {:?}",
            engine.pending()
        );
    };
    let fetched = options[0];
    engine
        .apply(
            p0,
            PlayerAction::ChooseObjects {
                objects: vec![fetched],
            },
        )
        .unwrap();
    pass_until(&mut engine, stack_is_empty);

    assert!(in_graveyard(&engine, p1, island()).is_some());
    assert_eq!(
        engine.state().object(fetched).unwrap().zone,
        Zone::Battlefield
    );
    assert!(!is_tapped(&engine, fetched));
}
