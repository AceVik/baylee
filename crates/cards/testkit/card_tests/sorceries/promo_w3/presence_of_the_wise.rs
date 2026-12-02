//! `cards/sorceries/promo_w3/presence_of_the_wise.rs`, played.

#[allow(clippy::wildcard_imports)] // the parent's vocabulary and helpers
use super::*;

// oracle_id = "6728064e-1d4e-4d4f-a0ab-127c23478f3b"
fn presence_of_the_wise() -> CardIndex {
    card_index("6728064e-1d4e-4d4f-a0ab-127c23478f3b")
}

/// `Presence of the Wise` (`{2}{W}{W}`): gains 2 life for each card in your
/// hand on resolution (excluding itself, and gaining 0 with an empty hand).
#[test]
fn presence_of_the_wise_gains_two_life_per_card_in_hand() {
    let p0 = PlayerId::new(0);
    let mut engine = Duel::new(SEED, plains())
        .battlefield(
            0,
            &[
                plains(),
                plains(),
                plains(),
                plains(),
                plains(),
                plains(),
                plains(),
                plains(),
            ],
        )
        .hand(
            0,
            &[
                presence_of_the_wise(),
                presence_of_the_wise(),
                forest(),
                island(),
                mountain(),
            ],
        )
        .start();
    keep_mulligans(&mut engine);
    reach_main_phase(&mut engine, p0);

    let p0_plains = all_on_battlefield(&engine, p0, plains());
    tap_mana_where(&mut engine, p0, |id| p0_plains[..4].contains(&id));
    cast_with_floating(&mut engine, p0, presence_of_the_wise());
    pass_until(&mut engine, stack_is_empty);

    // 4 remaining cards in hand -> +8 life (20 -> 28).
    assert_eq!(engine.state().players[0].life, 28);

    // Empty the rest of hand except the second copy -> +0 life.
    hand_to_graveyard(&mut engine, p0, forest());
    hand_to_graveyard(&mut engine, p0, island());
    hand_to_graveyard(&mut engine, p0, mountain());
    tap_all_mana(&mut engine, p0);
    cast_with_floating(&mut engine, p0, presence_of_the_wise());
    pass_until(&mut engine, stack_is_empty);

    assert_eq!(engine.state().players[0].life, 28);
}
