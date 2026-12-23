//! Cemetery Protector: a land in exile makes a Human of every land drop.

use super::*;
use baylee_card_testkit::card_tests::legends_kit as kit;
use baylee_core::generated::index;
use kit::{P0, P1};

fn card() -> CardIndex {
    card_index("34c8fffd-1b23-4f40-ad29-1f0acb519e7e")
}

/// "Whenever you play a land or cast a spell, if it shares a card type with
/// the exiled card, create a 1/1 white Human creature token."
#[test]
fn a_land_in_exile_makes_a_human_of_a_land_drop() {
    let hand = [card(), index::GRIZZLY_BEARS, index::FOREST];
    let mut e = kit::game_now(SEED, &[], &[], &hand, &[]);
    let buried = kit::into_graveyard(&mut e, P1, index::ISLAND);
    cast_with_floating(&mut e, P0, card());
    kit::resolve_with(&mut e, &[buried]);
    kit::cast_at(&mut e, P0, index::GRIZZLY_BEARS, &[], &[]);
    assert_eq!(tokens_of(&e, P0).len(), 0, "a creature is no land");
    play_land(&mut e, P0, index::FOREST);
    kit::settle(&mut e);
    let humans = tokens_of(&e, P0);
    assert_eq!(humans.len(), 1);
    assert_eq!(pt(&e, humans[0]), (1, 1));
}
