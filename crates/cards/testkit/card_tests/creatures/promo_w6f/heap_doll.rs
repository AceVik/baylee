//! `cards/creatures/promo_w6f/heap_doll.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;
use baylee_card_testkit::card_tests::legends_kit as lk;

fn heap_doll() -> CardIndex {
    card_index("aa7f0f15-bcbb-4af5-ad31-ff215dd81e71")
}

/// Heap Doll ({1} 1/1 Artifact Creature — Scarecrow):
/// "Sacrifice this creature: Exile target card from a graveyard."
#[test]
fn heap_doll_sacrifices_itself_to_exile_a_graveyard_card() {
    let mut e = lk::game(SEED, &[heap_doll()], &[], &[], &[grizzly_bears()]);
    let doll = lk::obj(&e, lk::P0, heap_doll());
    assert_eq!(pt(&e, doll), (1, 1));
    assert!(types(&e, doll).contains(TypeSet::ARTIFACT));

    // With no cards in any graveyard, the targeted ability is not offered.
    assert!(!lk::offered(&e, heap_doll(), lk::P0, 0));

    let opp_gy = hand_to_graveyard(&mut e, lk::P1, grizzly_bears());
    assert!(lk::offered(&e, heap_doll(), lk::P0, 0));

    lk::use_ability(&mut e, lk::P0, heap_doll(), 0, &[opp_gy], &[]);
    assert_eq!(lk::zone_of(&e, doll), Zone::Graveyard);
    assert_eq!(lk::zone_of(&e, opp_gy), Zone::Exile);
}
