//! `cards/creatures/promo_w6f/cultbrand_cinder.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;
use baylee_card_testkit::card_tests::legends_kit as lk;

fn cultbrand_cinder() -> CardIndex {
    card_index("cbb030aa-ba4f-4d9e-920d-001a40982f5e")
}

/// Cultbrand Cinder ({4}{B/R} 3/3 Elemental Shaman):
/// "When this creature enters, put a -1/-1 counter on target creature."
#[test]
fn cultbrand_cinder_enters_with_hybrid_mana_and_puts_minus_one_counter_on_target() {
    let mut e = lk::game(SEED, &[], &[grizzly_bears()], &[cultbrand_cinder()], &[]);
    let opp_bear = lk::obj(&e, lk::P1, grizzly_bears());

    // Hybrid {4}{B/R} paid with {4}{B}.
    lk::float(
        &mut e,
        lk::P0,
        &[(ManaColor::Colorless, 4), (ManaColor::Black, 1)],
    );
    cast_with_floating(&mut e, lk::P0, cultbrand_cinder());
    pass_until(&mut e, |e| {
        matches!(e.pending(), Pending::ChooseTargets { .. })
    });
    lk::aim(&mut e, &[opp_bear], &[]);
    lk::settle(&mut e);

    let cinder = lk::obj(&e, lk::P0, cultbrand_cinder());
    assert_eq!(pt(&e, cinder), (3, 3));
    assert_eq!(counters_on(&e, opp_bear, CounterKind::M1M1), 1);
    assert_eq!(pt(&e, opp_bear), (1, 1));
}
