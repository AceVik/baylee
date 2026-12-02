//! `cards/instants/mv_5/reach_of_branches.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;
use baylee_card_testkit::card_tests::legends_kit as lk;
use baylee_core::generated::{index, subtypes};

const P0: PlayerId = PlayerId::new(0);
const P1: PlayerId = PlayerId::new(1);

// oracle_id = "951b59c5-6d5a-4fca-b3ae-e783814e7e7a"
fn reach_of_branches() -> CardIndex {
    card_index("951b59c5-6d5a-4fca-b3ae-e783814e7e7a")
}

/// Reach of Branches (`{4}{G}`): creates a 2/5 green Treefolk Shaman token;
/// while in the graveyard, playing a non-Forest does not trigger it, while a
/// Forest entering under your control lets you return it to your hand.
#[test]
fn reach_of_branches_creates_treefolk_shaman_and_returns_on_forest_etb() {
    let mut engine = lk::game(
        SEED,
        &[],
        &[],
        &[reach_of_branches(), index::MOUNTAIN, index::FOREST],
        &[],
    );

    // Cast Reach of Branches -> 2/5 green Treefolk Shaman token; spell goes to GY.
    lk::float(&mut engine, P0, &[(ManaColor::Green, 5)]);
    cast_with_floating(&mut engine, P0, reach_of_branches());
    lk::settle(&mut engine);

    let tokens = tokens_of(&engine, P0);
    assert_eq!(tokens.len(), 1);
    let treefolk = tokens[0];
    assert_eq!(pt(&engine, treefolk), (2, 5));
    let ch = engine
        .state()
        .object(treefolk)
        .expect("token")
        .characteristics();
    assert_eq!(ch.colors, ColorSet::from_slice(&[Color::Green]));
    assert!(ch.subtypes.contains(subtypes::creature::TREEFOLK));
    assert!(ch.subtypes.contains(subtypes::creature::SHAMAN));
    assert!(in_graveyard(&engine, P0, reach_of_branches()).is_some());

    // Playing a Mountain does NOT trigger Reach of Branches in the graveyard.
    play_land(&mut engine, P0, index::MOUNTAIN);
    lk::settle(&mut engine);
    assert!(
        in_graveyard(&engine, P0, reach_of_branches()).is_some(),
        "non-Forest land must not trigger Reach of Branches"
    );

    // Next turn: playing a Forest triggers the optional graveyard return.
    reach_their_main_phase(&mut engine, P1);
    reach_their_main_phase(&mut engine, P0);
    play_land(&mut engine, P0, index::FOREST);
    pass_until(&mut engine, |e| {
        matches!(e.pending(), Pending::YesNo { .. })
    });
    lk::yes_no(&mut engine, true);
    lk::settle(&mut engine);

    assert!(
        in_hand(&engine, P0, reach_of_branches()).is_some(),
        "Reach of Branches returned from graveyard to hand"
    );
}
