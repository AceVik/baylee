//! `cards/instants/mv_2/deglamer.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;
use baylee_card_testkit::card_tests::legends_kit as lk;
use baylee_core::generated::index;

const P0: PlayerId = PlayerId::new(0);
const P1: PlayerId = PlayerId::new(1);

// oracle_id = "049d2e18-8fa9-44d9-8618-f675592cb624"
fn deglamer() -> CardIndex {
    card_index("049d2e18-8fa9-44d9-8618-f675592cb624")
}

/// Deglamer (`{1}{G}`): targets only an artifact or enchantment and shuffles it
/// into its owner's library.
#[test]
fn deglamer_shuffles_artifact_or_enchantment_into_owners_library() {
    let mut engine = lk::game(
        SEED,
        &[],
        &[
            index::SOL_RING,
            index::GLORIOUS_ANTHEM,
            index::GRIZZLY_BEARS,
        ],
        &[deglamer(), deglamer()],
        &[],
    );
    let ring = lk::obj(&engine, P1, index::SOL_RING);
    let anthem = lk::obj(&engine, P1, index::GLORIOUS_ANTHEM);
    let bears = lk::obj(&engine, P1, index::GRIZZLY_BEARS);
    let p1_lib_before = library_size(&engine, P1);

    // Cast first Deglamer: verify target domain excludes non-artifact creature.
    lk::float(&mut engine, P0, &[(ManaColor::Green, 2)]);
    cast_with_floating(&mut engine, P0, deglamer());
    let Pending::ChooseTargets { options, .. } = engine.pending().clone() else {
        panic!("expected target choice, got {:?}", engine.pending());
    };
    assert!(options.contains(&ring));
    assert!(options.contains(&anthem));
    assert!(
        !options.contains(&bears),
        "creature without artifact/enchantment type is not legal"
    );
    lk::aim(&mut engine, &[ring], &[]);
    lk::settle(&mut engine);

    assert_eq!(lk::zone_of(&engine, ring), Zone::Library);
    assert_eq!(library_size(&engine, P1), p1_lib_before + 1);

    // Cast second Deglamer targeting the enchantment.
    lk::float(&mut engine, P0, &[(ManaColor::Green, 2)]);
    lk::cast_at(&mut engine, P0, deglamer(), &[anthem], &[]);

    assert_eq!(lk::zone_of(&engine, anthem), Zone::Library);
    assert_eq!(library_size(&engine, P1), p1_lib_before + 2);
}
