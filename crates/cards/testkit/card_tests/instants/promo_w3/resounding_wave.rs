//! `cards/instants/mv_3/resounding_wave.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;
use baylee_card_testkit::card_tests::legends_kit as lk;
use baylee_core::generated::index;

const P0: PlayerId = PlayerId::new(0);
const P1: PlayerId = PlayerId::new(1);

// oracle_id = "7e607fc7-ec22-4249-8936-70a026f9996d"
fn resounding_wave() -> CardIndex {
    card_index("7e607fc7-ec22-4249-8936-70a026f9996d")
}

/// Resounding Wave (`{2}{U}`): casting returns target permanent to its owner's
/// hand; cycling (`{5}{W}{U}{B}`) returns two target permanents to their
/// owners' hands and draws a card.
#[test]
fn resounding_wave_bounces_one_on_cast_and_two_plus_draw_on_cycle() {
    let mut engine = lk::game(
        SEED,
        &[],
        &[index::SOL_RING, index::GRIZZLY_BEARS, index::FOREST],
        &[resounding_wave(), resounding_wave()],
        &[],
    );
    let ring = lk::obj(&engine, P1, index::SOL_RING);
    let bears = lk::obj(&engine, P1, index::GRIZZLY_BEARS);
    let p1_forest = lk::obj(&engine, P1, index::FOREST);
    let lib_before = library_size(&engine, P0);

    // Direct cast: bounces Sol Ring.
    lk::float(&mut engine, P0, &[(ManaColor::Blue, 3)]);
    lk::cast_at(&mut engine, P0, resounding_wave(), &[ring], &[]);
    assert_eq!(lk::zone_of(&engine, ring), Zone::Hand);

    // Cycling ({5}{W}{U}{B}): bounces both Grizzly Bears and Forest, draws 1.
    lk::float(
        &mut engine,
        P0,
        &[
            (ManaColor::White, 6),
            (ManaColor::Blue, 1),
            (ManaColor::Black, 1),
        ],
    );
    activate(&mut engine, P0, resounding_wave(), 0);
    pass_until(&mut engine, |e| {
        matches!(e.pending(), Pending::ChooseTargets { .. })
    });
    lk::aim(&mut engine, &[bears, p1_forest], &[]);
    lk::settle(&mut engine);

    assert_eq!(lk::zone_of(&engine, bears), Zone::Hand);
    assert_eq!(lk::zone_of(&engine, p1_forest), Zone::Hand);
    assert_eq!(library_size(&engine, P0), lib_before - 1);
}
