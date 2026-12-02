//! `csp/rimescale_dragon.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;
use baylee_card_testkit::card_tests::legends_kit as lk;
use baylee_cards_dsl::counters;
use baylee_core::generated::index;

fn rimescale_dragon() -> CardIndex {
    card_index("3f8182e5-4df5-4beb-a3b7-387ed1e86c99")
}

/// `{2}{S}` taps target creature and puts an ice counter on it; creatures with
/// ice counters don't untap during their controllers' untap steps.
#[test]
fn rimescale_dragon_taps_adds_ice_counter_and_freezes_untap() {
    let mut e = lk::game(
        SEED,
        &[rimescale_dragon(), index::SNOW_COVERED_MOUNTAIN],
        &[grizzly_bears(), scathe_zombies()],
        &[],
        &[],
    );
    let dragon = lk::obj(&e, lk::P0, rimescale_dragon());
    let snow_mtn = lk::obj(&e, lk::P0, index::SNOW_COVERED_MOUNTAIN);
    let bear = lk::obj(&e, lk::P1, grizzly_bears());
    let zombies = lk::obj(&e, lk::P1, scathe_zombies());
    assert!(keywords(&e, dragon).contains(KeywordSet::FLYING));
    assert_eq!(pt(&e, dragon), (5, 5));

    // Tap zombies without an ice counter as a control permanent.
    e.dev_state_mut(lk::P0)
        .unwrap()
        .object_mut(zombies)
        .unwrap()
        .status
        .insert(Status::TAPPED);

    lk::float(&mut e, lk::P0, &[(ManaColor::Colorless, 2)]);
    e.apply(
        lk::P0,
        PlayerAction::ActivateManaAbility { source: snow_mtn },
    )
    .unwrap();
    lk::use_ability(&mut e, lk::P0, rimescale_dragon(), 1, &[bear], &[]);
    assert!(lk::tapped(&e, bear));
    assert_eq!(counters_on(&e, bear, counters::ICE), 1);

    // Advance to P1's main phase: Zombies untaps, Bear stays tapped.
    reach_their_main_phase(&mut e, lk::P1);
    assert!(lk::tapped(&e, bear), "iced creature did not untap");
    assert!(!lk::tapped(&e, zombies), "un-iced creature untapped");
}
