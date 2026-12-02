//! `crates/cards/sets/2008/src/mor/fencer_clique.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;

fn fencer_clique() -> CardIndex {
    card_index("58374ee4-0497-4d12-847c-0f67555f8399")
}

#[test]
fn fencer_clique_flies_and_tucks_on_top_of_library() {
    let (mut e, p0, _p1) = cr_start(Duel::new(SEED, island()).battlefield(0, &[fencer_clique()]));
    let clique = on_battlefield(&e, p0, fencer_clique()).expect("Clique");
    assert!(keywords(&e, clique).contains(KeywordSet::FLYING));

    float_all_mana(&mut e, p0, 1);
    activate(&mut e, p0, fencer_clique(), 0);
    pass_until(&mut e, stack_is_empty);

    assert_eq!(
        e.state().object(clique).expect("tucked").zone,
        Zone::Library
    );
    assert_eq!(
        e.state()
            .zones
            .list(ZoneLocation::Library(p0))
            .last()
            .copied(),
        Some(clique)
    );
}
