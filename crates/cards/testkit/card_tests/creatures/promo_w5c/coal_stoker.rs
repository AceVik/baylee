//! `cards/sets/2006/src/tsp/coal_stoker.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;
use baylee_card_testkit::card_tests::legends_kit as lk;

fn coal_stoker() -> CardIndex {
    card_index("7f3f7fb0-da18-467b-bf57-2ded458fda4d")
}

#[test]
fn coal_stoker_adds_three_red_only_when_cast_from_hand() {
    let mut e = lk::game(SEED, &[], &[], &[coal_stoker(), ephemerate()], &[]);
    lk::float(&mut e, lk::P0, &[(ManaColor::Red, 4)]);
    cast_with_floating(&mut e, lk::P0, coal_stoker());
    lk::settle(&mut e);

    let stoker = lk::obj(&e, lk::P0, coal_stoker());
    assert_eq!(lk::pool_of(&e, lk::P0, ManaColor::Red), 3);

    // Blinking Coal Stoker via Ephemerate enters from exile (not cast from hand).
    lk::float(&mut e, lk::P0, &[(ManaColor::White, 1)]);
    lk::cast_at(&mut e, lk::P0, ephemerate(), &[stoker], &[]);
    assert_eq!(
        lk::pool_of(&e, lk::P0, ManaColor::Red),
        3,
        "blinked Coal Stoker does not add mana"
    );
}
