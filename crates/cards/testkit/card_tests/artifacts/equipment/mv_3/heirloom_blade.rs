//! Heirloom Blade: the next of the dead creature's kind, past everybody else.

use super::*;
use baylee_card_testkit::card_tests::legends_kit as kit;
use baylee_core::generated::index;
use kit::{P0, P1};

fn card() -> CardIndex {
    card_index("7c3a8766-e440-48c5-a561-197490efdba5")
}

/// "Until you reveal a creature card that shares a creature type with it":
/// what the Goblin was when it died, with the Giant passed over.
#[test]
fn a_dead_goblin_is_followed_by_a_goblin() {
    let goblins = index::MONS_S_GOBLIN_RAIDERS;
    let mut e = kit::game_now(SEED, &[card(), goblins], &[], &[], &[]);
    let kin = kit::put_on_top(&mut e, P0, index::GOBLIN_BALLOON_BRIGADE);
    let giant = kit::put_on_top(&mut e, P0, index::HILL_GIANT);
    let wearer = kit::obj(&e, P0, goblins);
    kit::float(&mut e, P0, &[(ManaColor::Colorless, 1)]);
    kit::use_ability(&mut e, P0, card(), 0, &[wearer], &[]);
    assert_eq!(pt(&e, wearer), (4, 2));
    bury(&mut e, &[wearer]);
    assert_eq!(kit::until_asked(&mut e), P0);
    kit::yes_no(&mut e, true);
    kit::settle(&mut e);
    assert_eq!(kit::zone_of(&e, kin), Zone::Hand);
    assert_eq!(kit::zone_of(&e, giant), Zone::Library);
    assert_ne!(
        kit::top_of(&e, P0, 1),
        [giant],
        "the rest went to the bottom"
    );
}
