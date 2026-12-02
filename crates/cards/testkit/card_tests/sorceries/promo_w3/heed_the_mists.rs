//! `cards/sorceries/promo_w3/heed_the_mists.rs`, played.

#[allow(clippy::wildcard_imports)] // the parent's vocabulary and helpers
use super::*;
use baylee_core::generated::subtypes;

// oracle_id = "49330aaf-c005-4e07-ae3a-2579bea3c326"
fn heed_the_mists() -> CardIndex {
    card_index("49330aaf-c005-4e07-ae3a-2579bea3c326")
}

/// `Heed the Mists` (`{3}{U}{U}`, Sorcery — Arcane): mills the top card of your
/// library and draws cards equal to that card's mana value (including 0 for a land).
#[test]
fn heed_the_mists_mills_top_card_and_draws_equal_to_its_mana_value() {
    let p0 = PlayerId::new(0);
    let mut engine = Duel::new(SEED, island())
        .battlefield(
            0,
            &[
                island(),
                island(),
                island(),
                island(),
                island(),
                island(),
                island(),
                island(),
                island(),
                island(),
            ],
        )
        .hand(
            0,
            &[
                heed_the_mists(),
                heed_the_mists(),
                fangren_hunter(),
                plains(),
            ],
        )
        .start();
    keep_mulligans(&mut engine);
    reach_main_phase(&mut engine, p0);

    let spell_id = in_hand(&engine, p0, heed_the_mists()).unwrap();
    assert!(
        engine
            .state()
            .object(spell_id)
            .unwrap()
            .characteristics()
            .subtypes
            .contains(subtypes::spell::ARCANE),
        "Heed the Mists has the Arcane subtype"
    );

    // Put MV-5 Fangren Hunter on top of library.
    hand_to_library_top(&mut engine, p0, fangren_hunter());
    let lands = all_on_battlefield(&engine, p0, island());
    let hand_before = engine.state().zones.list(ZoneLocation::Hand(p0)).len();

    tap_mana_where(&mut engine, p0, |id| lands[..5].contains(&id));
    cast_with_floating(&mut engine, p0, heed_the_mists());
    pass_until(&mut engine, stack_is_empty);

    assert!(
        in_graveyard(&engine, p0, fangren_hunter()).is_some(),
        "top card was milled into graveyard"
    );
    assert_eq!(
        engine.state().zones.list(ZoneLocation::Hand(p0)).len(),
        hand_before - 1 + 5,
        "drew 5 cards for MV-5 Fangren Hunter"
    );

    // Put MV-0 Plains on top of library -> mills it and draws 0 cards.
    hand_to_library_top(&mut engine, p0, plains());
    let hand_before_zero = engine.state().zones.list(ZoneLocation::Hand(p0)).len();
    tap_all_mana(&mut engine, p0);
    cast_with_floating(&mut engine, p0, heed_the_mists());
    pass_until(&mut engine, stack_is_empty);

    assert!(in_graveyard(&engine, p0, plains()).is_some());
    assert_eq!(
        engine.state().zones.list(ZoneLocation::Hand(p0)).len(),
        hand_before_zero - 1,
        "milling a MV-0 land draws 0 cards"
    );
}
