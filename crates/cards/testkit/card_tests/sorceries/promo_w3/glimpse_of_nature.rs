//! `cards/sorceries/promo_w3/glimpse_of_nature.rs`, played.

#[allow(clippy::wildcard_imports)] // the parent's vocabulary and helpers
use super::*;
use baylee_core::generated::index;

// oracle_id = "5fae52ed-1b84-406e-951d-b0d329dc48a7"
fn glimpse_of_nature() -> CardIndex {
    card_index("5fae52ed-1b84-406e-951d-b0d329dc48a7")
}

/// `Glimpse of Nature` (`{G}`): draws a card whenever you cast a creature spell
/// this turn, does not trigger for noncreature spells or opponent's creature
/// spells, and expires at end of turn.
#[test]
fn glimpse_of_nature_draws_on_your_creature_casts_this_turn_only() {
    let p0 = PlayerId::new(0);
    let p1 = PlayerId::new(1);
    let mut engine = Duel::new(SEED, forest())
        .battlefield(0, &[forest(), forest(), forest()])
        .hand(
            0,
            &[
                glimpse_of_nature(),
                sol_ring(),
                index::ORNITHOPTER,
                index::LLANOWAR_ELVES,
                index::ORNITHOPTER,
            ],
        )
        .hand(1, &[index::ORNITHOPTER])
        .start();
    keep_mulligans(&mut engine);
    reach_main_phase(&mut engine, p0);

    let lands = all_on_battlefield(&engine, p0, forest());
    let lib_start = library_size(&engine, p0);

    // Cast Glimpse of Nature ({G}).
    tap_mana_where(&mut engine, p0, |id| id == lands[0]);
    cast_with_floating(&mut engine, p0, glimpse_of_nature());
    pass_until(&mut engine, stack_is_empty);
    assert_eq!(library_size(&engine, p0), lib_start);

    // Noncreature spell (Sol Ring): does NOT trigger a draw.
    tap_mana_where(&mut engine, p0, |id| id == lands[1]);
    cast_with_floating(&mut engine, p0, sol_ring());
    pass_until(&mut engine, stack_is_empty);
    assert_eq!(
        library_size(&engine, p0),
        lib_start,
        "noncreature spell does not trigger Glimpse of Nature"
    );

    // First creature spell this turn (Ornithopter): triggers 1 draw.
    cast_with_floating(&mut engine, p0, index::ORNITHOPTER);
    pass_until(&mut engine, stack_is_empty);
    assert_eq!(
        library_size(&engine, p0),
        lib_start - 1,
        "first creature spell drew a card"
    );

    // Second creature spell this turn (Llanowar Elves): triggers another draw.
    tap_mana_where(&mut engine, p0, |id| id == lands[2]);
    cast_with_floating(&mut engine, p0, index::LLANOWAR_ELVES);
    pass_until(&mut engine, stack_is_empty);
    assert_eq!(
        library_size(&engine, p0),
        lib_start - 2,
        "second creature spell drew a second card"
    );

    // Opponent's creature spell on their turn does NOT draw for P0.
    reach_their_main_phase(&mut engine, p1);
    cast_with_floating(&mut engine, p1, index::ORNITHOPTER);
    pass_until(&mut engine, stack_is_empty);
    assert_eq!(library_size(&engine, p0), lib_start - 2);

    // On P0's next turn, Glimpse of Nature has expired (only normal draw step ran).
    reach_their_main_phase(&mut engine, p0);
    let lib_turn3 = library_size(&engine, p0);
    cast_with_floating(&mut engine, p0, index::ORNITHOPTER);
    pass_until(&mut engine, stack_is_empty);
    assert_eq!(
        library_size(&engine, p0),
        lib_turn3,
        "Glimpse of Nature expired at end of turn 1"
    );
}
