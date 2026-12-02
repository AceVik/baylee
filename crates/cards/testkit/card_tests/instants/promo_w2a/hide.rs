//! `cards/2006/src/dis/hide.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;
use baylee_card_testkit::card_tests::legends_kit as lk;
use baylee_core::generated::index;

// oracle_id = "60e59923-ecd9-457e-b772-693138e05ab2"
fn hide() -> CardIndex {
    card_index("60e59923-ecd9-457e-b772-693138e05ab2")
}

/// Hide ({R}{W}): puts target artifact or enchantment on the bottom of its
/// owner's library, rejecting plain creatures.
#[test]
fn hide_tucks_target_artifact_or_enchantment_to_bottom() {
    let mut engine = lk::game(
        SEED,
        &[],
        &[index::GLORIOUS_ANTHEM, index::GRIZZLY_BEARS],
        &[hide()],
        &[],
    );
    let anthem = lk::obj(&engine, P1, index::GLORIOUS_ANTHEM);
    let bears = lk::obj(&engine, P1, index::GRIZZLY_BEARS);

    lk::float(
        &mut engine,
        P0,
        &[(ManaColor::Red, 1), (ManaColor::White, 1)],
    );
    cast_split_face(&mut engine, P0, hide(), 0);
    let Pending::ChooseTargets { options, .. } = engine.pending().clone() else {
        panic!(
            "expected artifact/enchantment targets, got {:?}",
            engine.pending()
        );
    };
    assert!(options.contains(&anthem));
    assert!(!options.contains(&bears), "creature is not a legal target");
    lk::aim(&mut engine, &[anthem], &[]);
    lk::settle(&mut engine);

    assert_eq!(lk::zone_of(&engine, anthem), Zone::Library);
    let lib = engine.state().zones.list(ZoneLocation::Library(P1));
    assert_eq!(
        lib.first().copied(),
        Some(anthem),
        "tucked card sits on the bottom of its owner's library"
    );
}

/// Seek ({W}{B}): searches target opponent's library for a card, exiles it,
/// and gains life equal to its mana value.
#[test]
fn seek_exiles_card_from_opponent_library_and_gains_its_mv() {
    let mut engine = lk::game(SEED, &[], &[], &[hide()], &[index::SERRA_ANGEL]);
    let angel = hand_to_library_top(&mut engine, P1, index::SERRA_ANGEL);

    lk::float(
        &mut engine,
        P0,
        &[(ManaColor::White, 1), (ManaColor::Black, 1)],
    );
    cast_split_face(&mut engine, P0, hide(), 1);
    choose_player_or_target(&mut engine, P1);
    pass_until(&mut engine, |e| {
        matches!(e.pending(), Pending::ChooseCards { .. })
    });

    let Pending::ChooseCards {
        player,
        options,
        min,
        max,
        ..
    } = engine.pending().clone()
    else {
        unreachable!();
    };
    assert_eq!(player, P0, "caster searches opponent's library");
    assert_eq!(
        (min, max),
        (1, 1),
        "unfiltered non-optional search finds 1 card"
    );
    assert!(options.contains(&angel));
    choose_objects(&mut engine, &[angel]);
    lk::settle(&mut engine);

    assert!(is_exiled(&engine, angel), "chosen card is exiled");
    assert_eq!(
        lk::life(&engine, P0),
        25,
        "gained life equal to Serra Angel's mana value (5)"
    );
}
