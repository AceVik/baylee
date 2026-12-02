//! `cards/instants/mv_3/faerie_trickery.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;
use baylee_card_testkit::card_tests::legends_kit as lk;
use baylee_core::generated::index;

const P0: PlayerId = PlayerId::new(0);
const P1: PlayerId = PlayerId::new(1);

// oracle_id = "bbe370ba-412b-4052-89d9-2d0ae4928118"
fn faerie_trickery() -> CardIndex {
    card_index("bbe370ba-412b-4052-89d9-2d0ae4928118")
}

/// Faerie Trickery (`{1}{U}{U}`): cannot target a Faerie spell; counters a
/// non-Faerie spell and exiles it instead of putting it into its owner's
/// graveyard.
#[test]
fn faerie_trickery_ignores_faerie_spells_and_counters_non_faerie_to_exile() {
    let mut engine = lk::game(
        SEED,
        &[],
        &[],
        &[faerie_trickery()],
        &[index::ZEPHYR_SPRITE, index::SHOCK],
    );
    reach_their_main_phase(&mut engine, P1);

    // P1 casts Zephyr Sprite (a Faerie spell) -> Faerie Trickery cannot target it.
    lk::float(&mut engine, P1, &[(ManaColor::Blue, 1)]);
    cast_with_floating(&mut engine, P1, index::ZEPHYR_SPRITE);
    lk::pass_once(&mut engine);

    lk::float(&mut engine, P0, &[(ManaColor::Blue, 3)]);
    assert!(
        !lk::castable(&engine, P0, faerie_trickery()),
        "Faerie spell is not a legal target for Faerie Trickery"
    );
    lk::settle(&mut engine);
    assert!(on_battlefield(&engine, P1, index::ZEPHYR_SPRITE).is_some());

    // P1 casts Shock (non-Faerie) -> Faerie Trickery counters and exiles it.
    lk::float(&mut engine, P1, &[(ManaColor::Red, 1)]);
    cast_with_floating(&mut engine, P1, index::SHOCK);
    lk::aim(&mut engine, &[], &[P0]);
    let shock_id = on_stack(&engine, index::SHOCK).expect("Shock on stack");
    lk::pass_once(&mut engine);

    lk::cast_at(&mut engine, P0, faerie_trickery(), &[shock_id], &[]);
    assert_eq!(lk::zone_of(&engine, shock_id), Zone::Exile);
    assert_eq!(lk::life(&engine, P0), 20);
}
