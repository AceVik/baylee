//! `cards/instants/promo_w2b/ghostfire.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;
use baylee_card_testkit::card_tests::legends_kit as lk;
use baylee_core::generated::index;

fn ghostfire() -> CardIndex {
    card_index("3479a4e6-c67d-4958-8a47-43d3a2f69bb1")
}

#[test]
fn ghostfire_is_colorless_and_deals_three_through_protection_from_red() {
    let mut engine = lk::game(
        SEED,
        &[],
        &[index::SILVER_KNIGHT],
        &[ghostfire(), ghostfire()],
        &[],
    );
    let knight = lk::obj(&engine, lk::P1, index::SILVER_KNIGHT);
    let gf_hand = in_hand(&engine, lk::P0, ghostfire()).unwrap();
    assert!(
        engine
            .state()
            .object(gf_hand)
            .unwrap()
            .characteristics()
            .colors
            .is_empty(),
        "Ghostfire is colorless in hand"
    );

    // Silver Knight has Protection from Red, yet colorless Ghostfire targets and kills it.
    lk::float(&mut engine, lk::P0, &[(ManaColor::Red, 3)]);
    cast_with_floating(&mut engine, lk::P0, ghostfire());
    let gf_stack = on_stack(&engine, ghostfire()).unwrap();
    assert!(
        engine
            .state()
            .object(gf_stack)
            .unwrap()
            .characteristics()
            .colors
            .is_empty(),
        "Ghostfire is colorless on the stack"
    );
    lk::aim(&mut engine, &[knight], &[]);
    lk::settle(&mut engine);
    assert!(in_graveyard(&engine, lk::P1, index::SILVER_KNIGHT).is_some());

    // Any target also hits players for 3.
    lk::float(&mut engine, lk::P0, &[(ManaColor::Red, 3)]);
    lk::cast_at(&mut engine, lk::P0, ghostfire(), &[], &[lk::P1]);
    assert_eq!(lk::life(&engine, lk::P1), 17);
}
