//! `loxodon_lifechanter.rs`, played.

#[allow(clippy::wildcard_imports)] // the parent's vocabulary and helpers
use super::*;
use baylee_card_testkit::card_tests::legends_kit::{self as lk, P0};
use baylee_core::generated::index;

/// "You may have your life total become the total toughness of creatures you
/// control", itself among them; then X is that life total.
#[test]
fn life_becomes_toughness() {
    let chanter = card_index("24adb147-95b2-4854-86a5-17d43f904601");
    let mine = [index::CRAW_WURM, index::GRIZZLY_BEARS];
    let mut e = lk::game_now(SEED, &mine, &[index::CRAW_WURM], &[chanter], &[]);
    lk::float(&mut e, P0, &[(ManaColor::White, 12)]);
    cast_with_floating(&mut e, P0, chanter);
    lk::go_on(&mut e);
    lk::may(&mut e, P0, true);
    lk::settle(&mut e);
    assert_eq!(lk::life(&e, P0), 4 + 2 + 6);
    activate(&mut e, P0, chanter, 1);
    lk::settle(&mut e);
    assert_eq!(pt(&e, lk::obj(&e, P0, chanter)), (16, 18));
}
