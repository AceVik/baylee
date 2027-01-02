//! `aligned_hedron_network.rs`, played.

#[allow(clippy::wildcard_imports)] // the parent's vocabulary and helpers
use super::*;
use baylee_card_testkit::card_tests::legends_kit::{self as lk, P0, P1};
use baylee_core::generated::index;

/// "Exile all creatures with power 5 or greater until this artifact leaves the
/// battlefield": both players' large ones go, and come back with its end.
#[test]
fn the_large_ones_are_gone_until_it_is() {
    let network = card_index("5a399467-abb7-4f33-962d-8bef5aa9ebf3");
    let (wurm, bears) = (index::CRAW_WURM, index::GRIZZLY_BEARS);
    let mut e = lk::game_now(
        SEED,
        &[wurm, bears],
        &[wurm],
        &[network],
        &[index::DISENCHANT],
    );
    let (mine, theirs, small) = (
        lk::obj(&e, P0, wurm),
        lk::obj(&e, P1, wurm),
        lk::obj(&e, P0, bears),
    );
    lk::float(&mut e, P0, &[(ManaColor::Colorless, 4)]);
    cast_with_floating(&mut e, P0, network);
    lk::settle(&mut e);
    let zones = |e: &Engine<RegistryLookup>| [mine, theirs, small].map(|id| lk::zone_of(e, id));
    assert_eq!(zones(&e), [Zone::Exile, Zone::Exile, Zone::Battlefield]);
    lk::next_main(&mut e, P1);
    lk::float(&mut e, P1, &[(ManaColor::White, 2)]);
    let id = lk::obj(&e, P0, network);
    lk::cast_at(&mut e, P1, index::DISENCHANT, &[id], &[]);
    assert_eq!(zones(&e), [Zone::Battlefield; 3]);
}
