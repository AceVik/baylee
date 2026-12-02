//! `crates/cards/sets/2006/src/gpt/bloodscale_prowler.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;
use baylee_card_testkit::card_tests::legends_kit as lk;
use baylee_core::generated::index;

fn bloodscale_prowler() -> CardIndex {
    card_index("655a584c-5280-4317-b707-101b7e31dcb1")
}

/// Bloodscale Prowler ({2}{R} 3/1 Lizard Warrior):
/// "Bloodthirst 1 (If an opponent was dealt damage this turn, this creature
/// enters with a +1/+1 counter on it.)"
#[test]
fn bloodscale_prowler_bloodthirst_1_adds_counter_only_after_opponent_damage() {
    // Without opponent damage -> enters as 3/1.
    let mut e_base = lk::game(SEED, &[], &[], &[bloodscale_prowler()], &[]);
    lk::float(
        &mut e_base,
        lk::P0,
        &[(ManaColor::Red, 1), (ManaColor::Colorless, 2)],
    );
    lk::cast_at(&mut e_base, lk::P0, bloodscale_prowler(), &[], &[]);
    let base = lk::obj(&e_base, lk::P0, bloodscale_prowler());
    assert_eq!(counters_on(&e_base, base, CounterKind::P1P1), 0);
    assert_eq!(pt(&e_base, base), (3, 1));

    // After dealing damage to P1 -> enters as 4/2 with one +1/+1 counter.
    let mut e = lk::game(
        SEED + 1,
        &[],
        &[],
        &[index::LIGHTNING_BOLT, bloodscale_prowler()],
        &[],
    );
    lk::float(
        &mut e,
        lk::P0,
        &[(ManaColor::Red, 2), (ManaColor::Colorless, 2)],
    );
    lk::cast_at(&mut e, lk::P0, index::LIGHTNING_BOLT, &[], &[lk::P1]);
    lk::cast_at(&mut e, lk::P0, bloodscale_prowler(), &[], &[]);
    let boosted = lk::obj(&e, lk::P0, bloodscale_prowler());
    assert_eq!(counters_on(&e, boosted, CounterKind::P1P1), 1);
    assert_eq!(pt(&e, boosted), (4, 2));
}
