//! `cards/instants/mv_4/ensnare.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;
use baylee_card_testkit::card_tests::island_cost_kit::{cast_returning_islands, may_cast};
use baylee_card_testkit::card_tests::legends_kit as lk;
use baylee_core::generated::index;

fn ensnare() -> CardIndex {
    card_index("df197279-ddb2-4237-8bb1-8df41d3bed9e")
}

/// "You may return two Islands you control to their owner's hand rather than
/// pay this spell's mana cost. Tap all creatures." Two Islands and no mana tap
/// both players' creatures and nothing else; one Island of yours beside the
/// opponent's two does not pay.
#[test]
fn ensnare_taps_every_creature_for_two_islands() {
    let mut e = lk::game_now(
        SEED,
        &[island(), island(), forest(), gray_ogre()],
        &[index::HILL_GIANT, forest()],
        &[ensnare()],
        &[],
    );
    cast_returning_islands(&mut e, lk::P0, ensnare(), 2, None);
    lk::settle(&mut e);
    assert!(lk::tapped(&e, lk::obj(&e, lk::P0, gray_ogre())));
    assert!(lk::tapped(&e, lk::obj(&e, lk::P1, index::HILL_GIANT)));
    assert!(!lk::tapped(&e, lk::obj(&e, lk::P0, forest())));
    assert!(!lk::tapped(&e, lk::obj(&e, lk::P1, forest())));

    let one = lk::game_now(
        SEED,
        &[island(), forest(), forest()],
        &[island(), island()],
        &[ensnare()],
        &[],
    );
    assert!(!may_cast(&one, lk::P0, ensnare()));
}

/// The printed {3}{U} still pays for it and keeps the Islands. Below revision
/// 6 it was the only way.
#[test]
fn ensnare_can_be_cast_for_its_mana_cost() {
    let mut e = lk::game_now(SEED, &[gray_ogre()], &[], &[ensnare()], &[]);
    lk::float(&mut e, lk::P0, &[(ManaColor::Blue, 4)]);
    lk::cast_at(&mut e, lk::P0, ensnare(), &[], &[]);
    assert!(lk::tapped(&e, lk::obj(&e, lk::P0, gray_ogre())));
    assert_eq!(lk::pool_total(&e, lk::P0), 0);

    let old = lk::game_at(5, SEED, &[island(), island()], &[], &[ensnare()], &[]);
    assert!(!may_cast(&old, lk::P0, ensnare()));
}
