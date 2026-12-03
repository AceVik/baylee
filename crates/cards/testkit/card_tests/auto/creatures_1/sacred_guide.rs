use super::*;
use baylee_card_testkit::card_tests::legends_kit as lk;
use baylee_core::generated::index::{GRIZZLY_BEARS, PLAINS, SERRA_ANGEL, WRATH_OF_GOD};

#[test]
fn sacred_guide_exiles_cards_before_the_first_white_card_and_leaves_later_cards() {
    let guide = card_index("de9e8b71-897d-4a9d-942b-af10f31e0425");
    let p0 = lk::P0;
    let mut engine = lk::game(
        SEED,
        &[guide],
        &[],
        &[WRATH_OF_GOD, SERRA_ANGEL, GRIZZLY_BEARS, PLAINS],
        &[],
    );
    let source = lk::obj(&engine, p0, guide);
    let later_white = hand_to_library_top(&mut engine, p0, WRATH_OF_GOD);
    let first_white = hand_to_library_top(&mut engine, p0, SERRA_ANGEL);
    let bear = hand_to_library_top(&mut engine, p0, GRIZZLY_BEARS);
    let land = hand_to_library_top(&mut engine, p0, PLAINS);
    lk::float(
        &mut engine,
        p0,
        &[(ManaColor::White, 1), (ManaColor::Colorless, 1)],
    );

    activate(&mut engine, p0, guide, 0);
    assert_eq!(in_graveyard(&engine, p0, guide), Some(source));
    assert_eq!(in_hand(&engine, p0, SERRA_ANGEL), None);
    lk::settle(&mut engine);

    assert_eq!(in_hand(&engine, p0, SERRA_ANGEL), Some(first_white));
    assert_eq!(
        engine.state().zones.list(ZoneLocation::Library(p0)).last(),
        Some(&later_white)
    );
    assert_eq!(
        engine.state().zones.list(ZoneLocation::Exile(p0)),
        &[land, bear]
    );
}

#[test]
fn sacred_guide_exiles_the_entire_library_if_it_contains_no_white_card() {
    let guide = card_index("de9e8b71-897d-4a9d-942b-af10f31e0425");
    let p0 = lk::P0;
    let mut engine = lk::game(SEED, &[guide], &[], &[], &[]);
    let cards = library_size(&engine, p0);
    assert!(cards > 0);
    let hand = engine.state().zones.list(ZoneLocation::Hand(p0)).len();
    lk::float(
        &mut engine,
        p0,
        &[(ManaColor::White, 1), (ManaColor::Colorless, 1)],
    );

    lk::use_ability(&mut engine, p0, guide, 0, &[], &[]);

    assert_eq!(library_size(&engine, p0), 0);
    assert_eq!(
        engine.state().zones.list(ZoneLocation::Exile(p0)).len(),
        cards
    );
    assert_eq!(
        engine.state().zones.list(ZoneLocation::Hand(p0)).len(),
        hand
    );
}
