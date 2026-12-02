//! Emissary of Despair — {1}{B}{B} — Creature — Spirit (2/1)
//! "Flying; Whenever this creature deals combat damage to a player, that player loses
//! 1 life for each artifact they control."

#[allow(clippy::wildcard_imports)]
use super::*;
use baylee_card_testkit::card_tests::legends_kit as lk;

fn emissary_of_despair() -> CardIndex {
    card_index("4efa1654-c822-4477-ad24-f379ed7ecb11")
}

fn iron_myr() -> CardIndex {
    card_index("6c5cbab6-ee27-46f5-97a7-df85698d1e9f")
}

fn welding_jar() -> CardIndex {
    card_index("e4a6c421-bef1-4360-a2dc-ae9c61d86b2f")
}

#[test]
fn emissary_of_despair_has_flying_and_makes_damaged_player_lose_life_per_their_artifact() {
    let mut e = lk::game(
        8,
        &[emissary_of_despair(), sol_ring(), welding_jar(), iron_myr()],
        &[grizzly_bears(), iron_myr(), welding_jar()],
        &[],
        &[],
    );
    let emissary = lk::obj(&e, lk::P0, emissary_of_despair());
    let bears = lk::obj(&e, lk::P1, grizzly_bears());
    assert!(keywords(&e, emissary).contains(KeywordSet::FLYING));

    let blocks = lk::attack(&mut e, &[emissary]);
    assert!(!lk::may_block(&blocks, bears, emissary));
    lk::block(&mut e, &[]);
    lk::through_combat(&mut e);

    assert_eq!(lk::life(&e, lk::P1), 16);
    assert_eq!(lk::life(&e, lk::P0), 20);
}
