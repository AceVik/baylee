//! `dis/flaring_flame_kin.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;
use baylee_card_testkit::card_tests::legends_kit as lk;
use baylee_core::generated::index;

fn flaring_flame_kin() -> CardIndex {
    card_index("40832734-fa83-4c02-9fbf-4614ce2919b7")
}

/// Unenchanted it is a 2/2 with no firebreathing; once enchanted it gets +2/+2,
/// trample, and `{R}: +1/+0 until end of turn`.
#[test]
fn flaring_flame_kin_gains_stats_trample_and_firebreathing_when_enchanted() {
    let mut e = lk::game(
        SEED,
        &[flaring_flame_kin()],
        &[],
        &[index::HOLY_STRENGTH],
        &[],
    );
    let kin = lk::obj(&e, lk::P0, flaring_flame_kin());
    lk::float(
        &mut e,
        lk::P0,
        &[(ManaColor::White, 1), (ManaColor::Red, 1)],
    );

    assert_eq!(pt(&e, kin), (2, 2));
    assert!(!keywords(&e, kin).contains(KeywordSet::TRAMPLE));
    let Pending::Priority { legal, .. } = e.pending().clone() else {
        panic!("expected priority");
    };
    assert!(
        legal.abilities.iter().all(|&(id, _)| id != kin),
        "no firebreathing while unenchanted"
    );

    // Holy Strength gives +1/+2 on top of Flame-Kin's +2/+2 -> 5/6 with trample.
    lk::cast_at(&mut e, lk::P0, index::HOLY_STRENGTH, &[kin], &[]);
    assert_eq!(pt(&e, kin), (5, 6));
    assert!(keywords(&e, kin).contains(KeywordSet::TRAMPLE));

    let Pending::Priority { legal, .. } = e.pending().clone() else {
        panic!("expected priority");
    };
    let firebreath = legal
        .abilities
        .iter()
        .find(|&&(id, _)| id == kin)
        .map(|&(_, ai)| ai)
        .expect("firebreathing granted while enchanted");
    lk::use_ability(&mut e, lk::P0, flaring_flame_kin(), firebreath, &[], &[]);
    assert_eq!(pt(&e, kin), (6, 6));
}
