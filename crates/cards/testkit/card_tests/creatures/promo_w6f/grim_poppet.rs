//! `cards/creatures/promo_w6f/grim_poppet.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;
use baylee_card_testkit::card_tests::legends_kit as lk;

fn grim_poppet() -> CardIndex {
    card_index("43e0dbaf-3c81-47e2-b0c2-364f7ac7295f")
}

/// Grim Poppet ({7} 4/4 Artifact Creature — Scarecrow):
/// "This creature enters with three -1/-1 counters on it."
/// "Remove a -1/-1 counter from this creature: Put a -1/-1 counter on another
/// target creature."
#[test]
fn grim_poppet_enters_with_three_counters_and_transfers_them_to_another_creature() {
    let mut e = lk::game(SEED, &[], &[giant_spider()], &[grim_poppet()], &[]);
    let spider = lk::obj(&e, lk::P1, giant_spider());

    lk::float(&mut e, lk::P0, &[(ManaColor::Colorless, 7)]);
    cast_with_floating(&mut e, lk::P0, grim_poppet());
    lk::settle(&mut e);

    let poppet = lk::obj(&e, lk::P0, grim_poppet());
    assert_eq!(counters_on(&e, poppet, CounterKind::M1M1), 3);
    assert_eq!(pt(&e, poppet), (1, 1));

    // First activation: cannot target itself, moves one -1/-1 counter onto Giant Spider.
    activate(&mut e, lk::P0, grim_poppet(), 0);
    let Pending::ChooseTargets { options, .. } = e.pending().clone() else {
        panic!("expected target choice, got {:?}", e.pending());
    };
    assert!(!options.contains(&poppet), "must target ANOTHER creature");
    assert!(options.contains(&spider));
    lk::aim(&mut e, &[spider], &[]);
    lk::settle(&mut e);

    assert_eq!(counters_on(&e, poppet, CounterKind::M1M1), 2);
    assert_eq!(pt(&e, poppet), (2, 2));
    assert_eq!(counters_on(&e, spider, CounterKind::M1M1), 1);
    assert_eq!(pt(&e, spider), (1, 3));

    // Remove the remaining two counters; once empty, the ability is no longer offered.
    lk::use_ability(&mut e, lk::P0, grim_poppet(), 0, &[spider], &[]);
    lk::use_ability(&mut e, lk::P0, grim_poppet(), 0, &[spider], &[]);

    assert_eq!(counters_on(&e, poppet, CounterKind::M1M1), 0);
    assert_eq!(pt(&e, poppet), (4, 4));
    assert_eq!(counters_on(&e, spider, CounterKind::M1M1), 3);
    assert_eq!(pt(&e, spider), (-1, 1));
    assert!(!lk::offered(&e, grim_poppet(), lk::P0, 0));
}
