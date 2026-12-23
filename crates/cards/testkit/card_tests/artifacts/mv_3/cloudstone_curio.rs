//! Cloudstone Curio: a permanent that enters may send one of its type home.

use super::*;
use baylee_card_testkit::card_tests::legends_kit as kit;
use baylee_core::generated::index;
use kit::{P0, P1};

fn card() -> CardIndex {
    card_index("5cd2fd32-4da2-40eb-b003-c0b9a9ec91c1")
}

/// "You may return another permanent you control that shares a permanent type
/// with it": a creature for a creature, never the land, never the newcomer.
#[test]
fn a_creature_returns_another_creature() {
    let (bears, giant) = (index::GRIZZLY_BEARS, index::HILL_GIANT);
    let mut e = kit::game_now(SEED, &[card(), giant, index::FOREST], &[], &[bears], &[]);
    let home = kit::obj(&e, P0, giant);
    cast_with_floating(&mut e, P0, bears);
    assert_eq!(kit::until_asked(&mut e), P0);
    kit::yes_no(&mut e, true);
    let (chooser, offered) = kit::card_choice(&mut e);
    assert_eq!((chooser, offered), (P0, vec![home]));
    kit::choose(&mut e, &[home]);
    kit::settle(&mut e);
    assert_eq!(kit::zone_of(&e, home), Zone::Hand);
}

/// "A nonartifact permanent": an artifact asks nothing.
#[test]
fn an_artifact_is_not_asked_about() {
    let mut e = kit::game_now(SEED, &[card()], &[], &[index::SOL_RING], &[]);
    kit::cast_at(&mut e, P0, index::SOL_RING, &[], &[]);
    assert!(on_battlefield(&e, P0, index::SOL_RING).is_some());
    assert!(stack_is_empty(&e), "{:?}", e.pending());
}
