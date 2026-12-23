//! `cards/instants/mv_2/tidal_bore.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;
use baylee_card_testkit::card_tests::island_cost_kit::{cast_returning_islands, may_cast};
use baylee_card_testkit::card_tests::legends_kit as lk;

fn tidal_bore() -> CardIndex {
    card_index("513ad32a-2887-4825-adad-86a87cf1d2cb")
}

/// "You may return an Island you control to its owner's hand rather than pay
/// this spell's mana cost. You may tap or untap target creature." For an
/// Island each, the first taps the Ogre and the second untaps it, and a
/// declined one leaves it as it was.
#[test]
fn tidal_bore_taps_and_untaps_a_creature_for_an_island_each() {
    let mut e = lk::game_now(
        SEED,
        &[island(), island(), island()],
        &[gray_ogre()],
        &[tidal_bore(), tidal_bore(), tidal_bore()],
        &[],
    );
    let ogre = lk::obj(&e, lk::P1, gray_ogre());
    for (yes, tapped) in [(true, true), (false, true), (true, false)] {
        cast_returning_islands(&mut e, lk::P0, tidal_bore(), 1, Some(ogre));
        assert_eq!(lk::until_asked(&mut e), lk::P0, "you may");
        lk::yes_no(&mut e, yes);
        lk::settle(&mut e);
        assert_eq!(lk::tapped(&e, ogre), tapped);
    }
}

/// The printed {1}{U} still pays for it. Below revision 6 it was the only way.
#[test]
fn tidal_bore_can_be_cast_for_its_mana_cost() {
    let mut e = lk::game_now(SEED, &[], &[gray_ogre()], &[tidal_bore()], &[]);
    let ogre = lk::obj(&e, lk::P1, gray_ogre());
    lk::float(&mut e, lk::P0, &[(ManaColor::Blue, 2)]);
    lk::cast_at(&mut e, lk::P0, tidal_bore(), &[ogre], &[]);
    assert!(lk::tapped(&e, ogre));
    assert_eq!(lk::pool_total(&e, lk::P0), 0);

    let old = lk::game_at(5, SEED, &[island()], &[gray_ogre()], &[tidal_bore()], &[]);
    assert!(!may_cast(&old, lk::P0, tidal_bore()));
}
