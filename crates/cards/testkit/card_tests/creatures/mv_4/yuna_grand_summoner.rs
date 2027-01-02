//! `yuna_grand_summoner.rs`, played.

#[allow(clippy::wildcard_imports)] // the parent's vocabulary and helpers
use super::*;
use baylee_card_testkit::card_tests::legends_kit::{self as lk, P0};
use baylee_core::generated::index;

/// "If it had one or more counters on it, you may put that number of +1/+1
/// counters on target creature": whatever the kind and the permanent.
#[test]
fn counters_outlive_an_artifact() {
    let yuna = card_index("ba72d4a9-6f36-4796-bd71-2342fa9b4a30");
    let (stone, bears) = (index::MIND_STONE, index::GRIZZLY_BEARS);
    let mut e = lk::game_now(SEED, &[yuna, stone, bears], &[], &[index::DISENCHANT], &[]);
    let (artifact, target) = (lk::obj(&e, P0, stone), lk::obj(&e, P0, bears));
    lk::set_counters(&mut e, artifact, CounterKind::Charge, 2);
    lk::float(&mut e, P0, &[(ManaColor::White, 2)]);
    cast_with_floating(&mut e, P0, index::DISENCHANT);
    lk::aim(&mut e, &[artifact], &[]);
    lk::go_on(&mut e);
    lk::aim(&mut e, &[target], &[]);
    lk::go_on(&mut e);
    lk::may(&mut e, P0, true);
    lk::settle(&mut e);
    assert_eq!(pt(&e, target), (4, 4));
}

/// "When you next cast a creature spell this turn, that creature enters with
/// two additional +1/+1 counters on it": the next one and no other.
#[test]
fn the_next_creature_is_larger() {
    let yuna = card_index("ba72d4a9-6f36-4796-bd71-2342fa9b4a30");
    let (lions, bears) = (index::SAVANNAH_LIONS, index::GRIZZLY_BEARS);
    let mut e = lk::game_now(SEED, &[yuna], &[], &[lions, bears], &[]);
    activate(&mut e, P0, yuna, 0);
    lk::resolve_with(&mut e, &[]);
    lk::float(&mut e, P0, &[(ManaColor::White, 1), (ManaColor::Green, 2)]);
    cast_with_floating(&mut e, P0, lions);
    lk::settle(&mut e);
    cast_with_floating(&mut e, P0, bears);
    lk::settle(&mut e);
    assert_eq!(
        counters_on(&e, lk::obj(&e, P0, lions), CounterKind::P1P1),
        2
    );
    assert_eq!(
        counters_on(&e, lk::obj(&e, P0, bears), CounterKind::P1P1),
        0
    );
}
