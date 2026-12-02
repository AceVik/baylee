//! `cards/creatures/promo_w1a/dream_thrush.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;
use baylee_card_testkit::card_tests::legends_kit as lk;
use baylee_core::generated::subtypes::land;

fn dream_thrush() -> CardIndex {
    card_index("111f3f1c-4387-4e61-8bff-6ebe3b7b9d9f")
}

/// Dream Thrush ({1}{U} 1/1 Bird, Flying):
/// "{T}: Target land becomes the basic land type of your choice until end of
/// turn."
#[test]
fn dream_thrush_turns_target_land_into_chosen_basic_land_type_until_end_of_turn() {
    let mut e = lk::game(SEED, &[dream_thrush()], &[swamp()], &[], &[]);
    let thrush = lk::obj(&e, lk::P0, dream_thrush());
    let their_swamp = lk::obj(&e, lk::P1, swamp());
    assert!(keywords(&e, thrush).contains(KeywordSet::FLYING));

    activate(&mut e, lk::P0, dream_thrush(), 0);
    let options = aim_at(&mut e, lk::P0, their_swamp);
    assert_eq!(options, vec![their_swamp]);
    assert!(lk::tapped(&e, thrush));

    pass_until(&mut e, |e| {
        matches!(e.pending(), Pending::ChooseSubtype { .. })
    });
    let Pending::ChooseSubtype { player, options } = e.pending().clone() else {
        unreachable!()
    };
    assert_eq!(player, lk::P0);
    assert_eq!(options.len(), 5, "all five basic land types are offered");
    assert!(options.contains(&land::ISLAND));
    e.apply(lk::P0, PlayerAction::ChooseSubtype(land::ISLAND))
        .unwrap();
    lk::settle(&mut e);

    let subs_now = e
        .state()
        .object(their_swamp)
        .unwrap()
        .characteristics()
        .subtypes;
    assert!(subs_now.contains(land::ISLAND));
    assert!(!subs_now.contains(land::SWAMP));

    // Until end of turn: on P1's turn, it is a Swamp again.
    reach_their_main_phase(&mut e, lk::P1);
    let subs_next = e
        .state()
        .object(their_swamp)
        .unwrap()
        .characteristics()
        .subtypes;
    assert!(subs_next.contains(land::SWAMP));
    assert!(!subs_next.contains(land::ISLAND));
}
