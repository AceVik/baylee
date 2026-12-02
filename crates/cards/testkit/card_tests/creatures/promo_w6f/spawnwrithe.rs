//! `cards/creatures/promo_w6f/spawnwrithe.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;
use baylee_card_testkit::card_tests::legends_kit as lk;

fn spawnwrithe() -> CardIndex {
    card_index("afc59d95-d85c-4ab8-b6c5-c78b608b53b7")
}

/// Spawnwrithe ({2}{G} 2/2 Elemental):
/// "Trample"
/// "Whenever this creature deals combat damage to a player, create a token
/// that's a copy of this creature."
#[test]
fn spawnwrithe_tramples_and_creates_token_copies_that_also_replicate_on_hit() {
    let mut e = lk::game(SEED, &[spawnwrithe()], &[llanowar_elves()], &[], &[]);
    let writhe = lk::obj(&e, lk::P0, spawnwrithe());
    let opp_elf = lk::obj(&e, lk::P1, llanowar_elves());

    assert_eq!(pt(&e, writhe), (2, 2));
    assert!(keywords(&e, writhe).contains(KeywordSet::TRAMPLE));

    // Blocked by 1/1 Elf: tramples 1 damage to P1, triggering a token copy.
    let offer = lk::attack(&mut e, &[writhe]);
    assert!(lk::may_block(&offer, opp_elf, writhe));
    lk::block(&mut e, &[(opp_elf, writhe)]);
    lk::through_combat(&mut e);

    assert_eq!(lk::life(&e, lk::P1), 19);
    let created = tokens_of(&e, lk::P0);
    assert_eq!(created.len(), 1);
    let copy = created[0];
    assert_eq!(pt(&e, copy), (2, 2));
    assert!(keywords(&e, copy).contains(KeywordSet::TRAMPLE));

    // On P0's next turn, the token copy attacks unblocked and creates another copy.
    reach_their_main_phase(&mut e, lk::P1);
    assert!(walk_to_own_main(&mut e, lk::P0));
    let _ = lk::attack(&mut e, &[copy]);
    lk::block(&mut e, &[]);
    lk::through_combat(&mut e);

    assert_eq!(lk::life(&e, lk::P1), 17);
    assert_eq!(tokens_of(&e, lk::P0).len(), 2);
}
