//! `crates/cards/sets/2008/src/mor/waterspout_weavers.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;

fn waterspout_weavers() -> CardIndex {
    card_index("7ab01e23-cbf5-458c-880c-50e061ece688")
}

fn stonybrook_banneret() -> CardIndex {
    card_index("0d6202c7-b19c-429a-85c4-332024381dd7")
}

#[test]
fn waterspout_weavers_kinship_grants_team_flying_until_end_of_turn() {
    let (mut e, p0, p1) = cr_start(
        Duel::new(SEED, island())
            .battlefield(0, &[waterspout_weavers(), gray_ogre()])
            .hand(0, &[stonybrook_banneret()]),
    );
    let weavers = on_battlefield(&e, p0, waterspout_weavers()).expect("Weavers");
    let ogre = on_battlefield(&e, p0, gray_ogre()).expect("Ogre");
    let top = hand_to_library_top(&mut e, p0, stonybrook_banneret());

    kinship_upkeep(&mut e, p0, p1, top);
    assert!(keywords(&e, weavers).contains(KeywordSet::FLYING));
    assert!(keywords(&e, ogre).contains(KeywordSet::FLYING));

    cross_turn(&mut e, p0, p1);
    assert!(!keywords(&e, weavers).contains(KeywordSet::FLYING));
    assert!(!keywords(&e, ogre).contains(KeywordSet::FLYING));
}
