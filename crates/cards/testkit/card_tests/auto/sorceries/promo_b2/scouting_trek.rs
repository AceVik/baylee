//! Scouting Trek (INV #210), played.

use super::*;
use baylee_card_testkit::card_tests::legends_kit as lk;
use baylee_core::generated::index;

/// "Search your library for any number of basic land cards, reveal those
/// cards, then shuffle and put them on top."
#[test]
fn scouting_trek_puts_the_found_lands_on_top() {
    let mut e = lk::game_now(
        SEED,
        &[],
        &[],
        &[
            index::SCOUTING_TREK,
            index::GRIZZLY_BEARS,
            island(),
            swamp(),
        ],
        &[],
    );
    let [bears, island, swamp] =
        [index::GRIZZLY_BEARS, island(), swamp()].map(|card| lk::put_on_top(&mut e, lk::P0, card));
    let size = library_size(&e, lk::P0);
    lk::float(&mut e, lk::P0, &[(ManaColor::Green, 2)]);
    cast_with_floating(&mut e, lk::P0, index::SCOUTING_TREK);
    let (player, options) = lk::card_choice(&mut e);
    assert_eq!(player, lk::P0);
    assert!(options.contains(&island) && options.contains(&swamp));
    assert!(!options.contains(&bears));
    lk::choose(&mut e, &[island, swamp]);
    pass_until(&mut e, |e| {
        matches!(e.pending(), Pending::Arrange { .. }) || stack_is_empty(e)
    });
    if matches!(e.pending(), Pending::Arrange { .. }) {
        lk::arrange(&mut e, &[swamp, island]);
        lk::settle(&mut e);
        assert_eq!(lk::top_of(&e, lk::P0, 2), [swamp, island]);
    }
    let mut top = lk::top_of(&e, lk::P0, 2);
    top.sort_unstable();
    let mut found = vec![island, swamp];
    found.sort_unstable();
    assert_eq!(top, found);
    assert_eq!(library_size(&e, lk::P0), size);
}
