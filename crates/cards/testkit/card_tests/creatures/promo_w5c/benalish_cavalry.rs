//! `cards/sets/2006/src/tsp/benalish_cavalry.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;
use baylee_card_testkit::card_tests::legends_kit as lk;
use baylee_core::generated::index;

fn benalish_cavalry() -> CardIndex {
    card_index("0bf619f9-4b19-404c-995f-f23a4b859dd4")
}

#[test]
fn benalish_cavalry_flanking_shrinks_non_flanker_and_spares_flanker() {
    // Non-flanking blocker shrinks to 1/1 and dies while Cavalry survives.
    let mut e = lk::game(SEED, &[benalish_cavalry()], &[grizzly_bears()], &[], &[]);
    let cav = lk::obj(&e, lk::P0, benalish_cavalry());
    let bear = lk::obj(&e, lk::P1, grizzly_bears());
    assert!(keywords(&e, cav).contains(KeywordSet::FLANKING));

    let _ = lk::attack(&mut e, &[cav]);
    lk::block(&mut e, &[(bear, cav)]);
    lk::through_combat(&mut e);
    assert!(on_battlefield(&e, lk::P0, benalish_cavalry()).is_some());
    assert!(in_graveyard(&e, lk::P1, grizzly_bears()).is_some());

    // Blocker with flanking does not shrink and trades 2/2 for 2/2.
    let mut e2 = lk::game(
        SEED,
        &[benalish_cavalry()],
        &[index::KNIGHT_OF_VALOR],
        &[],
        &[],
    );
    let cav2 = lk::obj(&e2, lk::P0, benalish_cavalry());
    let knight = lk::obj(&e2, lk::P1, index::KNIGHT_OF_VALOR);
    let _ = lk::attack(&mut e2, &[cav2]);
    lk::block(&mut e2, &[(knight, cav2)]);
    lk::through_combat(&mut e2);
    assert!(in_graveyard(&e2, lk::P0, benalish_cavalry()).is_some());
    assert!(in_graveyard(&e2, lk::P1, index::KNIGHT_OF_VALOR).is_some());
}
