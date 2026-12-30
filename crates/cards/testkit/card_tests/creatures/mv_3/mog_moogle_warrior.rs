#[allow(clippy::wildcard_imports)]
use super::*;
use baylee_core::{generated::index, preset::RULES_REVISION};
use legends_kit::{self as lk, P0, P1};

#[test]
fn dance_discard_choices_come_before_either_draw() {
    let mut e = lk::game_at(
        RULES_REVISION,
        SEED,
        &[index::MOG_MOOGLE_WARRIOR],
        &[],
        &[index::GRIZZLY_BEARS],
        &[swamp()],
    );
    let card = in_hand(&e, P0, index::GRIZZLY_BEARS).unwrap();
    let other = in_hand(&e, P1, swamp()).unwrap();
    assert_eq!(lk::card_choice(&mut e).0, P0);
    lk::choose(&mut e, &[card]);
    assert_eq!(lk::card_choice(&mut e).0, P1);
    assert_eq!(lk::zone_of(&e, card), Zone::Hand);
    lk::choose(&mut e, &[other]);
    lk::settle(&mut e);
    assert_eq!(lk::zone_of(&e, card), Zone::Graveyard);
    assert_eq!(
        (lk::cards_in_hand(&e, P0), lk::cards_in_hand(&e, P1)),
        (1, 1)
    );
    assert_eq!(
        counters_on(
            &e,
            lk::obj(&e, P0, index::MOG_MOOGLE_WARRIOR),
            CounterKind::P1P1
        ),
        1
    );
}
