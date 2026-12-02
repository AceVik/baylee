//! `cards/instants/mv_2/reverberate.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;
use baylee_card_testkit::card_tests::legends_kit as lk;
use baylee_core::generated::index;

const P0: PlayerId = PlayerId::new(0);
const P1: PlayerId = PlayerId::new(1);

// oracle_id = "a1f55890-31c5-4ed4-a2cd-7a4a9f05f8ca"
fn reverberate() -> CardIndex {
    card_index("a1f55890-31c5-4ed4-a2cd-7a4a9f05f8ca")
}

/// Reverberate (`{R}{R}`): cannot target a creature spell; copies an instant or
/// sorcery spell and lets you choose new targets for the copy.
#[test]
fn reverberate_copies_instant_and_chooses_new_target_for_copy() {
    let mut engine = lk::game(
        SEED,
        &[],
        &[],
        &[reverberate()],
        &[index::GRIZZLY_BEARS, index::LIGHTNING_BOLT],
    );
    reach_their_main_phase(&mut engine, P1);

    // Cannot target a creature spell on the stack.
    lk::float(&mut engine, P1, &[(ManaColor::Green, 2)]);
    cast_with_floating(&mut engine, P1, index::GRIZZLY_BEARS);
    lk::pass_once(&mut engine);

    lk::float(&mut engine, P0, &[(ManaColor::Red, 2)]);
    assert!(
        !lk::castable(&engine, P0, reverberate()),
        "Reverberate targets only instant or sorcery spells"
    );
    lk::settle(&mut engine);

    // P1 casts Lightning Bolt at P0; P0 copies it and aims the copy at P1.
    lk::float(&mut engine, P1, &[(ManaColor::Red, 1)]);
    cast_with_floating(&mut engine, P1, index::LIGHTNING_BOLT);
    lk::aim(&mut engine, &[], &[P0]);
    let bolt = on_stack(&engine, index::LIGHTNING_BOLT).expect("Bolt on stack");
    lk::pass_once(&mut engine);

    cast_with_floating(&mut engine, P0, reverberate());
    lk::aim(&mut engine, &[bolt], &[]);
    pass_until(&mut engine, |e| {
        matches!(e.pending(), Pending::ChooseTargets { .. })
    });
    lk::aim(&mut engine, &[], &[P1]);
    lk::settle(&mut engine);

    assert_eq!(lk::life(&engine, P1), 17, "copy of Bolt dealt 3 to P1");
    assert_eq!(
        lk::life(&engine, P0),
        17,
        "original Bolt still dealt 3 to P0"
    );
    assert!(in_graveyard(&engine, P1, index::LIGHTNING_BOLT).is_some());
    assert!(in_graveyard(&engine, P0, index::LIGHTNING_BOLT).is_none());
}
