//! `cards/instants/mv_1/peppersmoke.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;
use baylee_card_testkit::card_tests::legends_kit as lk;
use baylee_core::generated::index;

const P0: PlayerId = PlayerId::new(0);
const P1: PlayerId = PlayerId::new(1);

// oracle_id = "071733a2-6dc6-4b6e-8ed6-a130d14657fd"
fn peppersmoke() -> CardIndex {
    card_index("071733a2-6dc6-4b6e-8ed6-a130d14657fd")
}

/// Peppersmoke (`{B}`): gives target creature -1/-1 until end of turn, drawing
/// a card if and only if you control a Faerie.
#[test]
fn peppersmoke_shrinks_creature_and_draws_only_with_faerie() {
    let mut engine = lk::game(
        SEED,
        &[],
        &[index::GRIZZLY_BEARS],
        &[peppersmoke(), peppersmoke(), index::ZEPHYR_SPRITE],
        &[],
    );
    let bears = lk::obj(&engine, P1, index::GRIZZLY_BEARS);
    let lib_before = library_size(&engine, P0);

    // Without a Faerie: -1/-1 only, no card drawn.
    lk::float(&mut engine, P0, &[(ManaColor::Black, 1)]);
    lk::cast_at(&mut engine, P0, peppersmoke(), &[bears], &[]);
    assert_eq!(pt(&engine, bears), (1, 1));
    assert_eq!(
        library_size(&engine, P0),
        lib_before,
        "no draw without a Faerie"
    );

    // Deploy Zephyr Sprite (Faerie), then cast second Peppersmoke -> kills
    // Bears (0/0) AND draws a card.
    lk::float(&mut engine, P0, &[(ManaColor::Blue, 1)]);
    cast_with_floating(&mut engine, P0, index::ZEPHYR_SPRITE);
    lk::settle(&mut engine);

    lk::float(&mut engine, P0, &[(ManaColor::Black, 1)]);
    lk::cast_at(&mut engine, P0, peppersmoke(), &[bears], &[]);
    assert_eq!(lk::zone_of(&engine, bears), Zone::Graveyard);
    assert_eq!(
        library_size(&engine, P0),
        lib_before - 1,
        "drew 1 card because P0 controls a Faerie"
    );
}
