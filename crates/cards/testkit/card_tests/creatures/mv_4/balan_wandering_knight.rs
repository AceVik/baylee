//! Balan, Wandering Knight: all of your Equipment at once, and double strike
//! for two of them.

use super::*;
use baylee_card_testkit::card_tests::legends_kit as kit;
use baylee_core::generated::index;
use kit::{P0, P1};

fn card() -> CardIndex {
    card_index("d12cfd46-73c2-4206-9a10-0d2e7d6ac87e")
}
use baylee_card_testkit::card_tests::aura_kit as ak;

#[test]
fn all_your_equipment_moves_to_balan_and_two_give_double_strike() {
    let (sword, axe, bears) = (
        index::SHORT_SWORD,
        index::BONESPLITTER,
        index::GRIZZLY_BEARS,
    );
    let mut e = kit::game_now(SEED, &[card(), bears, sword, axe], &[sword], &[], &[]);
    let (balan, bears) = (kit::obj(&e, P0, card()), kit::obj(&e, P0, bears));
    let mine = [sword, axe].map(|c| kit::obj(&e, P0, c));
    let theirs = kit::obj(&e, P1, sword);
    let twice = |e: &Engine<RegistryLookup>| keywords(e, balan).contains(KeywordSet::DOUBLE_STRIKE);
    kit::float(&mut e, P0, &[(ManaColor::White, 1)]);
    kit::use_ability(&mut e, P0, sword, 0, &[bears], &[]);
    assert_eq!(ak::attached_to(&e, mine[0]), Some(bears));
    assert!(!twice(&e));

    kit::float(&mut e, P0, &[(ManaColor::White, 2)]);
    kit::use_ability(&mut e, P0, card(), 1, &[], &[]);
    for id in mine {
        assert_eq!(ak::attached_to(&e, id), Some(balan));
    }
    assert_eq!(ak::attached_to(&e, theirs), None, "Equipment you control");
    assert_eq!(pt(&e, balan), (6, 4));
    assert!(twice(&e));

    kill(&mut e, mine[1]);
    assert_eq!(pt(&e, balan), (4, 4));
    assert!(!twice(&e), "one is not two or more");
}
