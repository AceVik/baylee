//! `crates/cards/sets/2008/src/shm/blazethorn_scarecrow.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;

fn blazethorn_scarecrow() -> CardIndex {
    card_index("5f7a4ffb-83f7-46e5-b0a7-c8b068af6969")
}

#[test]
fn blazethorn_scarecrow_gains_haste_and_wither_from_red_and_green() {
    let (mut e, p0, _p1) = cr_start(
        Duel::new(SEED, forest())
            .battlefield(0, &[blazethorn_scarecrow()])
            .hand(0, &[gray_ogre(), llanowar_elves()]),
    );
    let crow = on_battlefield(&e, p0, blazethorn_scarecrow()).expect("Scarecrow");
    assert!(!keywords(&e, crow).contains(KeywordSet::HASTE));
    assert!(!keywords(&e, crow).contains(KeywordSet::WITHER));

    float_all_mana(&mut e, p0, 4);
    cast_with_floating(&mut e, p0, gray_ogre());
    pass_until(&mut e, stack_is_empty);
    assert!(keywords(&e, crow).contains(KeywordSet::HASTE));
    assert!(!keywords(&e, crow).contains(KeywordSet::WITHER));

    cast_with_floating(&mut e, p0, llanowar_elves());
    pass_until(&mut e, stack_is_empty);
    assert!(keywords(&e, crow).contains(KeywordSet::WITHER));
}
