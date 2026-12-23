//! Twinning Glass: the second Bears are free once the first were cast.

use super::*;
use baylee_card_testkit::card_tests::legends_kit as kit;
use baylee_core::generated::index;
use kit::{P0, P1};

fn card() -> CardIndex {
    card_index("907baed5-499b-4f20-bbb9-8f5bead37c30")
}

/// "If it has the same name as a spell that was cast this turn": the second
/// Bears, and not the Giant.
#[test]
fn a_second_copy_is_free() {
    let (bears, giant) = (index::GRIZZLY_BEARS, index::HILL_GIANT);
    let mut e = kit::game_now(SEED, &[card()], &[], &[bears, bears, giant], &[]);
    kit::cast_at(&mut e, P0, bears, &[], &[]);
    let second = in_hand(&e, P0, bears).expect("the other one");
    let held = in_hand(&e, P0, giant).expect("in hand");
    kit::float(&mut e, P0, &[(ManaColor::Colorless, 1)]);
    activate(&mut e, P0, card(), 0);
    kit::resolve_with(&mut e, &[held, second]);
    assert_eq!(kit::zone_of(&e, second), Zone::Battlefield);
    assert_eq!(kit::zone_of(&e, held), Zone::Hand);
}
