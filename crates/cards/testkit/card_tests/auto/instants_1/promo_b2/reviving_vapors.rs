//! Reviving Vapors (UMA #205), played.

use super::*;
use baylee_card_testkit::card_tests::legends_kit as lk;
use baylee_core::generated::index;

/// "Reveal the top three cards of your library and put one of them into your
/// hand. You gain life equal to that card's mana value. Put all other cards
/// revealed this way into your graveyard."
#[test]
fn reviving_vapors_keeps_one_card_and_gains_its_mana_value() {
    let mut e = lk::game_now(
        SEED,
        &[],
        &[],
        &[
            index::REVIVING_VAPORS,
            index::GRIZZLY_BEARS,
            index::HILL_GIANT,
            sol_ring(),
        ],
        &[],
    );
    let [bears, giant, ring] = [index::GRIZZLY_BEARS, index::HILL_GIANT, sol_ring()]
        .map(|card| lk::put_on_top(&mut e, lk::P0, card));
    lk::float(
        &mut e,
        lk::P0,
        &[(ManaColor::White, 2), (ManaColor::Blue, 2)],
    );
    cast_with_floating(&mut e, lk::P0, index::REVIVING_VAPORS);
    let (player, options) = lk::card_choice(&mut e);
    assert_eq!((player, options.len()), (lk::P0, 3));
    lk::choose(&mut e, &[giant]);
    lk::settle(&mut e);
    assert_eq!(lk::zone_of(&e, giant), Zone::Hand);
    assert_eq!(lk::life(&e, lk::P0), 24, "a Hill Giant costs four");
    for card in [bears, ring] {
        assert_eq!(lk::zone_of(&e, card), Zone::Graveyard);
    }
}
