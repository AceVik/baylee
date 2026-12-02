//! Emissary of Hope — {1}{W}{W} — Creature — Spirit (2/1)
//! "Flying; Whenever this creature deals combat damage to a player, you gain 1 life
//! for each artifact that player controls."

#[allow(clippy::wildcard_imports)]
use super::*;
use baylee_card_testkit::card_tests::legends_kit as lk;

fn emissary_of_hope() -> CardIndex {
    card_index("62a6dbdb-70fc-43ab-8e63-367a609ecdeb")
}

fn iron_myr() -> CardIndex {
    card_index("6c5cbab6-ee27-46f5-97a7-df85698d1e9f")
}

fn welding_jar() -> CardIndex {
    card_index("e4a6c421-bef1-4360-a2dc-ae9c61d86b2f")
}

#[test]
fn emissary_of_hope_has_flying_and_gains_life_equal_to_damaged_players_artifacts() {
    let mut e = lk::game(
        9,
        &[
            emissary_of_hope(),
            sol_ring(),
            welding_jar(),
            iron_myr(),
            plains(),
        ],
        &[grizzly_bears(), iron_myr(), welding_jar()],
        &[],
        &[],
    );
    let emissary = lk::obj(&e, lk::P0, emissary_of_hope());
    let bears = lk::obj(&e, lk::P1, grizzly_bears());
    assert!(keywords(&e, emissary).contains(KeywordSet::FLYING));

    let blocks = lk::attack(&mut e, &[emissary]);
    assert!(!lk::may_block(&blocks, bears, emissary));
    lk::block(&mut e, &[]);
    lk::through_combat(&mut e);

    assert_eq!(lk::life(&e, lk::P1), 18);
    assert_eq!(lk::life(&e, lk::P0), 22);
}
