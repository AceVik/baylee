//! `cards/sorceries/promo_w3/inner_fire.rs`, played.

#[allow(clippy::wildcard_imports)] // the parent's vocabulary and helpers
use super::*;

// oracle_id = "27348fe5-21d4-40f7-9feb-bba2c2321008"
fn inner_fire() -> CardIndex {
    card_index("27348fe5-21d4-40f7-9feb-bba2c2321008")
}

/// `Inner Fire` (`{3}{R}`): adds `{R}` for each card in your hand on resolution
/// (excluding `Inner Fire` itself, and adding zero if your hand is empty).
#[test]
fn inner_fire_adds_red_mana_equal_to_remaining_hand_size() {
    let p0 = PlayerId::new(0);
    let mut engine = Duel::new(SEED, mountain())
        .battlefield(
            0,
            &[
                mountain(),
                mountain(),
                mountain(),
                mountain(),
                mountain(),
                mountain(),
                mountain(),
                mountain(),
            ],
        )
        .hand(
            0,
            &[inner_fire(), inner_fire(), plains(), island(), swamp()],
        )
        .start();
    keep_mulligans(&mut engine);
    reach_main_phase(&mut engine, p0);

    let mtns = all_on_battlefield(&engine, p0, mountain());
    tap_mana_where(&mut engine, p0, |id| mtns[..4].contains(&id));
    cast_with_floating(&mut engine, p0, inner_fire());
    pass_until(&mut engine, stack_is_empty);

    // 4 cards remain in hand (2nd Inner Fire + 3 lands) -> adds 4 {R}.
    assert_eq!(
        engine.state().players[0]
            .mana_pool
            .available(ManaColor::Red),
        4,
        "added 4 red mana for 4 remaining cards in hand"
    );

    // Clear remaining cards except the second Inner Fire; casting with 0 other
    // cards adds 0 {R} (consuming the 4 floating red mana to cast it).
    hand_to_graveyard(&mut engine, p0, plains());
    hand_to_graveyard(&mut engine, p0, island());
    hand_to_graveyard(&mut engine, p0, swamp());
    cast_with_floating(&mut engine, p0, inner_fire());
    pass_until(&mut engine, stack_is_empty);

    assert_eq!(
        engine.state().players[0]
            .mana_pool
            .available(ManaColor::Red),
        0,
        "casting Inner Fire with empty remaining hand adds 0 red mana"
    );
}
