//! `cards/creatures/promo_w2a/spurred_wolverine.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;
use baylee_card_testkit::card_tests::legends_kit as lk;
use baylee_core::generated::index;

fn spurred_wolverine() -> CardIndex {
    card_index("245b62a8-b606-4106-87c3-a60ce3e16906")
}

/// Spurred Wolverine ({4}{R} 3/2 Wolverine Beast):
/// "Tap two untapped Beasts you control: Target creature gains first strike
/// until end of turn."
#[test]
fn spurred_wolverine_taps_two_beasts_to_grant_first_strike_for_combat() {
    let mut e = lk::game(
        SEED,
        &[spurred_wolverine(), index::KALONIAN_TUSKER, grizzly_bears()],
        &[grizzly_bears()],
        &[],
        &[],
    );
    let wolverine = lk::obj(&e, lk::P0, spurred_wolverine());
    let tusker = lk::obj(&e, lk::P0, index::KALONIAN_TUSKER);
    let my_bear = lk::obj(&e, lk::P0, grizzly_bears());
    let opp_bear = lk::obj(&e, lk::P1, grizzly_bears());

    activate(&mut e, lk::P0, spurred_wolverine(), 0);
    lk::aim(&mut e, &[my_bear], &[]);
    pass_until(&mut e, |e| {
        matches!(e.pending(), Pending::ChooseCards { .. })
    });
    e.apply(
        lk::P0,
        PlayerAction::ChooseObjects {
            objects: vec![wolverine, tusker],
        },
    )
    .unwrap();
    lk::settle(&mut e);

    assert!(lk::tapped(&e, wolverine) && lk::tapped(&e, tusker));
    assert!(keywords(&e, my_bear).contains(KeywordSet::FIRST_STRIKE));
    assert!(
        !lk::offered(&e, spurred_wolverine(), lk::P0, 0),
        "no two untapped Beasts remain"
    );

    // First strike lets 2/2 Bear kill opposing 2/2 Bear without taking damage.
    let _ = lk::attack(&mut e, &[my_bear]);
    lk::block(&mut e, &[(opp_bear, my_bear)]);
    lk::through_combat(&mut e);

    assert_eq!(lk::zone_of(&e, opp_bear), Zone::Graveyard);
    assert_eq!(lk::zone_of(&e, my_bear), Zone::Battlefield);
    assert_eq!(lk::damage_on(&e, my_bear), 0);
}
