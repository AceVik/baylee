//! Pompous Gadabout: nobody without a name stands in the way.

use super::*;
use baylee_card_testkit::card_tests::legends_kit as kit;
use baylee_core::generated::index;
use kit::{P0, P1};

fn card() -> CardIndex {
    card_index("0361b9b7-9097-4aae-aa06-c63a5fb47a76")
}

/// The face-down creature may not block it, the Bears may, and the hexproof
/// is for your own turn.
#[test]
fn a_creature_without_a_name_cannot_block_it() {
    let nobody = index::VOIDMAGE_PRODIGY;
    let mut e = kit::game_now(SEED, &[card()], &[index::GRIZZLY_BEARS], &[], &[nobody]);
    let own = kit::obj(&e, P0, card());
    let hexproof = |e: &Engine<RegistryLookup>| keywords(e, own).contains(KeywordSet::HEXPROOF);
    assert!(hexproof(&e));
    let hidden = in_hand(&e, P1, nobody).expect("in hand");
    kit::next_main(&mut e, P1);
    assert!(!hexproof(&e), "their turn");
    cast_with_floating(&mut e, P1, nobody);
    let slot = choose_cast_kind(&e, CastModeKind::Disguise);
    e.apply(P1, PlayerAction::ChooseMode(slot)).unwrap();
    kit::settle(&mut e);
    assert_eq!(pt(&e, hidden), (2, 2));
    kit::next_main(&mut e, P0);
    let offer = kit::attack(&mut e, &[own]);
    assert!(!kit::may_block(&offer, hidden, own));
    let bears = kit::obj(&e, P1, index::GRIZZLY_BEARS);
    assert!(kit::may_block(&offer, bears, own));
}
