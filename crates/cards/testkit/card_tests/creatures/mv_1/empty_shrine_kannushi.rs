//! Empty-Shrine Kannushi: it has protection from the colors of your own
//! permanents.

use super::*;
use baylee_card_testkit::card_tests::legends_kit as kit;
use baylee_core::generated::index;
use kit::{P0, P1};

fn card() -> CardIndex {
    card_index("39a32629-8b05-4539-9ce7-1a6e467d0064")
}

/// "This creature has protection from each color among permanents you
/// control."
#[test]
fn each_color_of_your_permanents_protects_it() {
    let (giant, bolt) = (index::HILL_GIANT, index::LIGHTNING_BOLT);
    for (mine, theirs, safe) in [
        (giant, index::GRIZZLY_BEARS, true),
        (index::GRIZZLY_BEARS, giant, false),
    ] {
        let mut e = kit::game_now(SEED, &[card(), mine], &[theirs], &[bolt], &[]);
        let kannushi = kit::obj(&e, P0, card());
        kit::float(&mut e, P0, &[(ManaColor::Red, 1)]);
        cast_with_floating(&mut e, P0, bolt);
        let Pending::ChooseTargets { options, .. } = e.pending() else {
            panic!("Lightning Bolt wants a target: {:?}", e.pending());
        };
        assert_eq!(
            !options.contains(&kannushi),
            safe,
            "{mine:?}: only your permanents count"
        );
    }
}

/// It is white itself, and a white creature cannot block it.
#[test]
fn its_own_color_counts_too() {
    let (angel, giant) = (index::SERRA_ANGEL, index::HILL_GIANT);
    let mut e = kit::game_now(SEED, &[card()], &[angel, giant], &[], &[]);
    let kannushi = kit::obj(&e, P0, card());
    let (white, red) = (kit::obj(&e, P1, angel), kit::obj(&e, P1, giant));
    let offers = kit::attack(&mut e, &[kannushi]);
    assert!(kit::may_block(&offers, red, kannushi));
    assert!(!kit::may_block(&offers, white, kannushi));
}
