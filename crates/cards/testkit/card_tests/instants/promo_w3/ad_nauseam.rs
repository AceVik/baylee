//! `cards/instants/mv_5/ad_nauseam.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;
use baylee_card_testkit::card_tests::legends_kit as lk;
use baylee_core::generated::index;

const P0: PlayerId = PlayerId::new(0);

// oracle_id = "981b0e21-e5e6-4a1e-bfde-679d56623f7f"
fn ad_nauseam() -> CardIndex {
    card_index("981b0e21-e5e6-4a1e-bfde-679d56623f7f")
}

/// Ad Nauseam (`{3}{B}{B}`): reveals top card into hand and loses life equal to
/// its mana value, then lets the caster repeat any number of times or stop.
#[test]
fn ad_nauseam_reveals_into_hand_loses_mv_life_and_repeats_until_declined() {
    let mut engine = lk::game(
        SEED,
        &[],
        &[],
        &[
            ad_nauseam(),
            index::CRAW_WURM,
            index::SERRA_ANGEL,
            index::GRIZZLY_BEARS,
        ],
        &[],
    );
    // Stack library top-down: Grizzly Bears (MV 2), Serra Angel (MV 5),
    // Craw Wurm (MV 6).
    hand_to_library_top(&mut engine, P0, index::CRAW_WURM);
    hand_to_library_top(&mut engine, P0, index::SERRA_ANGEL);
    hand_to_library_top(&mut engine, P0, index::GRIZZLY_BEARS);
    let lib_before = library_size(&engine, P0);

    lk::float(&mut engine, P0, &[(ManaColor::Black, 5)]);
    cast_with_floating(&mut engine, P0, ad_nauseam());

    // First iteration happens automatically (Grizzly Bears, MV 2), then prompts.
    pass_until(&mut engine, |e| {
        matches!(e.pending(), Pending::YesNo { .. })
    });
    assert!(
        in_hand(&engine, P0, index::GRIZZLY_BEARS).is_some(),
        "first revealed card moved to hand"
    );
    assert_eq!(lk::life(&engine, P0), 18, "lost 2 life for Grizzly Bears");

    // Repeat once -> Serra Angel (MV 5).
    lk::yes_no(&mut engine, true);
    pass_until(&mut engine, |e| {
        matches!(e.pending(), Pending::YesNo { .. })
    });
    assert!(
        in_hand(&engine, P0, index::SERRA_ANGEL).is_some(),
        "second revealed card moved to hand"
    );
    assert_eq!(
        lk::life(&engine, P0),
        13,
        "lost 5 more life for Serra Angel"
    );

    // Stop repeating -> Craw Wurm stays on top of library.
    lk::yes_no(&mut engine, false);
    lk::settle(&mut engine);

    assert!(
        in_hand(&engine, P0, index::CRAW_WURM).is_none(),
        "stopped before revealing Craw Wurm"
    );
    assert_eq!(lk::life(&engine, P0), 13);
    assert_eq!(library_size(&engine, P0), lib_before - 2);
}
