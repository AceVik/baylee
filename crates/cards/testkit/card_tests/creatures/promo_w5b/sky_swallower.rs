//! `crates/cards/sets/2006/src/gpt/sky_swallower.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;
use baylee_card_testkit::card_tests::legends_kit as lk;
use baylee_core::generated::index;

fn sky_swallower() -> CardIndex {
    card_index("b345c413-df5a-4dae-8b92-5fab54a097fc")
}

/// Sky Swallower ({3}{U}{U} 8/8 Leviathan):
/// "Flying."
/// "When this creature enters, target opponent gains control of all other
/// permanents you control."
#[test]
fn sky_swallower_donates_all_other_your_permanents_to_target_opponent() {
    let mut e = lk::game(
        SEED,
        &[index::GRIZZLY_BEARS, sol_ring(), island()],
        &[],
        &[sky_swallower()],
        &[],
    );
    let bears = lk::obj(&e, lk::P0, index::GRIZZLY_BEARS);
    let ring = lk::obj(&e, lk::P0, sol_ring());
    let land = lk::obj(&e, lk::P0, island());

    lk::float(
        &mut e,
        lk::P0,
        &[(ManaColor::Blue, 2), (ManaColor::Colorless, 3)],
    );
    cast_with_floating(&mut e, lk::P0, sky_swallower());
    pass_until(&mut e, |e| {
        matches!(e.pending(), Pending::ChooseTargets { .. })
    });
    let Pending::ChooseTargets { player_options, .. } = e.pending().clone() else {
        unreachable!()
    };
    assert_eq!(player_options, vec![lk::P1]);
    lk::aim(&mut e, &[], &[lk::P1]);
    lk::settle(&mut e);

    let swallower = lk::obj(&e, lk::P0, sky_swallower());
    assert!(keywords(&e, swallower).contains(KeywordSet::FLYING));
    assert_eq!(e.state().object(swallower).unwrap().controller, lk::P0);
    assert_eq!(e.state().object(bears).unwrap().controller, lk::P1);
    assert_eq!(e.state().object(ring).unwrap().controller, lk::P1);
    assert_eq!(e.state().object(land).unwrap().controller, lk::P1);

    // Control change is permanent across turns.
    reach_their_main_phase(&mut e, lk::P1);
    reach_their_main_phase(&mut e, lk::P0);
    assert_eq!(e.state().object(bears).unwrap().controller, lk::P1);
}
