//! Ironclaw Curse: -0/-1, and no block against power that reaches the
//! enchanted creature's toughness.

use super::*;
use baylee_card_testkit::card_tests::legends_kit as kit;
use baylee_core::generated::index;
use kit::{P0, P1};

fn card() -> CardIndex {
    card_index("51708bd1-23db-4597-84a7-f36abd93c537")
}

/// Hill Giant is a 3/2 under the Curse: power 1 it may block, power 2 it may
/// not. The Curse's own -0/-1 counts.
#[test]
fn it_blocks_only_what_is_weaker_than_its_toughness() {
    let own = [index::GRIZZLY_BEARS, index::MONS_S_GOBLIN_RAIDERS];
    let mut e = kit::game_now(SEED, &own, &[index::HILL_GIANT], &[card()], &[]);
    let bears = kit::obj(&e, P0, index::GRIZZLY_BEARS);
    let raiders = kit::obj(&e, P0, index::MONS_S_GOBLIN_RAIDERS);
    let giant = kit::obj(&e, P1, index::HILL_GIANT);
    kit::float(&mut e, P0, &[(ManaColor::Red, 1)]);
    kit::cast_at(&mut e, P0, card(), &[giant], &[]);
    assert_eq!(pt(&e, giant), (3, 2));
    let offer = kit::attack(&mut e, &[bears, raiders]);
    assert!(kit::may_block(&offer, giant, raiders));
    assert!(!kit::may_block(&offer, giant, bears));
}
