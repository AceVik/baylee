//! `crates/cards/sets/2000/src/inv/pouncing_kavu.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;
use baylee_card_testkit::card_tests::legends_kit as lk;
use baylee_core::generated::index;

fn pouncing_kavu() -> CardIndex {
    card_index("5f9a968d-cc23-46d3-b28f-3779dd89c531")
}

/// Pouncing Kavu ({1}{R} 1/1 Kavu, Kicker {2}{R}, First strike):
/// unkicked enters 1/1 with first strike and summoning sickness; kicked enters
/// 3/3 with two +1/+1 counters and haste so it can attack immediately and win
/// combat against a 3/3 via first strike.
#[test]
fn pouncing_kavu_unkicked_vs_kicked_counters_haste_and_first_strike() {
    // Unkicked: 1/1 with first strike, no counters, no haste (cannot attack on turn 1).
    let mut e_base = lk::game(SEED, &[], &[], &[pouncing_kavu()], &[]);
    lk::float(
        &mut e_base,
        lk::P0,
        &[(ManaColor::Red, 2), (ManaColor::Colorless, 3)],
    );
    cast_with_floating(&mut e_base, lk::P0, pouncing_kavu());
    lk::yes_no(&mut e_base, false);
    lk::settle(&mut e_base);

    let base_id = lk::obj(&e_base, lk::P0, pouncing_kavu());
    assert_eq!(counters_on(&e_base, base_id, CounterKind::P1P1), 0);
    assert_eq!(pt(&e_base, base_id), (1, 1));
    assert!(keywords(&e_base, base_id).contains(KeywordSet::FIRST_STRIKE));
    assert!(!keywords(&e_base, base_id).contains(KeywordSet::HASTE));
    assert!(
        !lk::attackers_offered(&mut e_base).contains(&base_id),
        "unkicked Pouncing Kavu has summoning sickness on the turn it enters"
    );

    // Kicked ({1}{R} + {2}{R}): 3/3 with haste and first strike; attacks immediately
    // and kills a blocking 3/3 Hill Giant without taking damage.
    let mut e = lk::game(SEED, &[], &[index::HILL_GIANT], &[pouncing_kavu()], &[]);
    let giant = lk::obj(&e, lk::P1, index::HILL_GIANT);
    lk::float(
        &mut e,
        lk::P0,
        &[(ManaColor::Red, 2), (ManaColor::Colorless, 3)],
    );
    cast_with_floating(&mut e, lk::P0, pouncing_kavu());
    lk::yes_no(&mut e, true);
    lk::settle(&mut e);

    let kavu = lk::obj(&e, lk::P0, pouncing_kavu());
    assert_eq!(counters_on(&e, kavu, CounterKind::P1P1), 2);
    assert_eq!(pt(&e, kavu), (3, 3));
    assert!(keywords(&e, kavu).contains(KeywordSet::FIRST_STRIKE));
    assert!(keywords(&e, kavu).contains(KeywordSet::HASTE));

    let _ = lk::attack(&mut e, &[kavu]);
    lk::block(&mut e, &[(giant, kavu)]);
    lk::through_combat(&mut e);

    assert!(in_graveyard(&e, lk::P1, index::HILL_GIANT).is_some());
    assert_eq!(lk::damage_on(&e, kavu), 0);
}
