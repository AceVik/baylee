//! `crates/cards/sets/2008/src/mor/kithkin_zephyrnaut.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;

fn kithkin_zephyrnaut() -> CardIndex {
    card_index("f69e9629-a7f7-4241-bf0c-c8def7d19d66")
}

fn mosquito_guard() -> CardIndex {
    card_index("6beaeec2-b4e9-4904-b817-c0118549d4a9")
}

#[test]
fn kithkin_zephyrnaut_kinship_grants_stats_flying_and_vigilance() {
    let (mut e, p0, p1) = cr_start(
        Duel::new(SEED, plains())
            .battlefield(0, &[kithkin_zephyrnaut()])
            .hand(0, &[mosquito_guard()]),
    );
    let nautilus = on_battlefield(&e, p0, kithkin_zephyrnaut()).expect("Zephyrnaut");
    let top = hand_to_library_top(&mut e, p0, mosquito_guard());

    kinship_upkeep(&mut e, p0, p1, top);
    assert_eq!(pt(&e, nautilus), (4, 4));
    assert!(keywords(&e, nautilus).contains(KeywordSet::FLYING));
    assert!(keywords(&e, nautilus).contains(KeywordSet::VIGILANCE));

    cross_turn(&mut e, p0, p1);
    assert_eq!(pt(&e, nautilus), (2, 2));
    assert!(!keywords(&e, nautilus).contains(KeywordSet::FLYING));
}
