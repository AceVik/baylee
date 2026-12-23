//! Slayer's Cleaver: +3/+1, a block an Eldrazi owes, and Equip {4}.

use super::*;
use baylee_card_testkit::card_tests::legends_kit as kit;
use baylee_core::generated::index;
use kit::{P0, P1};

fn card() -> CardIndex {
    card_index("e51cbdce-017e-4b14-b3a7-2db50ddd8037")
}

/// Player 0's Grizzly Bears carry the Cleaver beside a Gray Ogre.
fn equipped(blocker: CardIndex) -> (Engine<RegistryLookup>, ObjectId, ObjectId, ObjectId) {
    let own = [card(), index::GRIZZLY_BEARS, index::GRAY_OGRE];
    let mut e = kit::game_now(SEED, &own, &[blocker], &[], &[]);
    let bears = kit::obj(&e, P0, index::GRIZZLY_BEARS);
    let ogre = kit::obj(&e, P0, index::GRAY_OGRE);
    let blocker = kit::obj(&e, P1, blocker);
    kit::float(&mut e, P0, &[(ManaColor::Colorless, 4)]);
    kit::use_ability(&mut e, P0, card(), 2, &[bears], &[]);
    assert_eq!(kit::pool_total(&e, P0), 0, "Equip {{4}}");
    assert_eq!(pt(&e, bears), (5, 3));
    (e, bears, ogre, blocker)
}

/// "Must be blocked by an Eldrazi if able": it may neither stay out of combat
/// nor take the other attacker.
#[test]
fn an_eldrazi_has_to_block_the_equipped_creature() {
    let (mut e, bears, ogre, eldrazi) = equipped(index::KOZILEK_S_CHANNELER);
    kit::must_be_blocked(&mut e, bears, ogre, eldrazi);
}

/// Nothing asks a creature that is no Eldrazi for a block.
#[test]
fn another_creature_blocks_whom_it_likes() {
    let (mut e, bears, ogre, giant) = equipped(index::HILL_GIANT);
    let offer = kit::attack(&mut e, &[bears, ogre]);
    assert!(kit::may_block(&offer, giant, bears));
    kit::block(&mut e, &[(giant, ogre)]);
}
