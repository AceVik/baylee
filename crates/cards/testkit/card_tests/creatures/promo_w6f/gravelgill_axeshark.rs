//! `cards/creatures/promo_w6f/gravelgill_axeshark.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;
use baylee_card_testkit::card_tests::legends_kit as lk;

fn gravelgill_axeshark() -> CardIndex {
    card_index("2141b48d-5a04-40dd-a76b-457ac06b56c2")
}

/// Gravelgill Axeshark ({4}{U/B} 3/3 Merfolk Soldier):
/// "Persist"
#[test]
fn gravelgill_axeshark_casts_with_hybrid_and_persists_once_with_minus_one_counter() {
    let mut e = lk::game(SEED, &[], &[], &[gravelgill_axeshark()], &[]);
    lk::float(
        &mut e,
        lk::P0,
        &[(ManaColor::Colorless, 4), (ManaColor::Blue, 1)],
    );
    assert!(lk::castable(&e, lk::P0, gravelgill_axeshark()));
    cast_with_floating(&mut e, lk::P0, gravelgill_axeshark());
    lk::settle(&mut e);

    let shark = lk::obj(&e, lk::P0, gravelgill_axeshark());
    assert_eq!(pt(&e, shark), (3, 3));
    assert!(keywords(&e, shark).contains(KeywordSet::PERSIST));

    // First death: returns with a -1/-1 counter as a 2/2.
    kill(&mut e, shark);
    let back = lk::obj(&e, lk::P0, gravelgill_axeshark());
    assert_eq!(counters_on(&e, back, CounterKind::M1M1), 1);
    assert_eq!(pt(&e, back), (2, 2));

    // Second death (with a -1/-1 counter): stays in graveyard.
    kill(&mut e, back);
    assert!(on_battlefield(&e, lk::P0, gravelgill_axeshark()).is_none());
    assert!(in_graveyard(&e, lk::P0, gravelgill_axeshark()).is_some());
}
