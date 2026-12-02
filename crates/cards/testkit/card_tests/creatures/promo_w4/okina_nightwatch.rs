//! `cards/creatures/promo_w4/okina_nightwatch.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;
use baylee_card_testkit::card_tests::legends_kit as lk;

fn okina_nightwatch() -> CardIndex {
    card_index("d1c222fe-0ca7-415b-a28a-3b704df53d66")
}

/// Okina Nightwatch ({4}{G} 4/3 Human Monk):
/// "As long as you have more cards in hand than each opponent, this creature
/// gets +3/+3."
#[test]
fn okina_nightwatch_gets_plus_3_plus_3_only_with_strictly_larger_hand() {
    let mut e = lk::game(
        SEED,
        &[okina_nightwatch()],
        &[],
        &[ornithopter(), forest()],
        &[forest()],
    );
    let watch = lk::obj(&e, lk::P0, okina_nightwatch());

    // 2 cards in hand vs opponent's 1 -> gets +3/+3 (7/6).
    assert_eq!(pt(&e, watch), (7, 6));

    // Cast Ornithopter -> tied 1 vs 1 -> loses bonus, drops to 4/3.
    cast_with_floating(&mut e, lk::P0, ornithopter());
    lk::settle(&mut e);
    assert_eq!(pt(&e, watch), (4, 3));
}
