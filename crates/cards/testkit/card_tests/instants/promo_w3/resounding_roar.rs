//! `cards/instants/mv_2/resounding_roar.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;
use baylee_card_testkit::card_tests::legends_kit as lk;
use baylee_core::generated::index;

const P0: PlayerId = PlayerId::new(0);
const P1: PlayerId = PlayerId::new(1);

// oracle_id = "40ad5a52-37ad-4524-be06-9e263a907d31"
fn resounding_roar() -> CardIndex {
    card_index("40ad5a52-37ad-4524-be06-9e263a907d31")
}

/// Resounding Roar (`{1}{G}`): casting gives target creature +3/+3 until end
/// of turn; cycling (`{5}{R}{G}{W}`) draws a card and triggers +6/+6 until end
/// of turn.
#[test]
fn resounding_roar_pumps_three_on_cast_and_six_plus_draw_on_cycle() {
    let mut engine = lk::game(
        SEED,
        &[index::GRIZZLY_BEARS, index::SAVANNAH_LIONS],
        &[],
        &[resounding_roar(), resounding_roar()],
        &[],
    );
    let bears = lk::obj(&engine, P0, index::GRIZZLY_BEARS);
    let lions = lk::obj(&engine, P0, index::SAVANNAH_LIONS);
    let lib_before = library_size(&engine, P0);

    // Direct cast: +3/+3 until end of turn.
    lk::float(&mut engine, P0, &[(ManaColor::Green, 2)]);
    lk::cast_at(&mut engine, P0, resounding_roar(), &[bears], &[]);
    assert_eq!(pt(&engine, bears), (5, 5));

    // Cycling ({5}{R}{G}{W}): triggers +6/+6 on Savannah Lions and draws 1.
    lk::float(
        &mut engine,
        P0,
        &[
            (ManaColor::Red, 6),
            (ManaColor::Green, 1),
            (ManaColor::White, 1),
        ],
    );
    activate(&mut engine, P0, resounding_roar(), 0);
    pass_until(&mut engine, |e| {
        matches!(e.pending(), Pending::ChooseTargets { .. })
    });
    lk::aim(&mut engine, &[lions], &[]);
    lk::settle(&mut engine);

    assert_eq!(pt(&engine, lions), (8, 7));
    assert_eq!(
        library_size(&engine, P0),
        lib_before - 1,
        "cycling drew 1 card"
    );

    // Both pumps wear off next turn.
    reach_their_main_phase(&mut engine, P1);
    reach_their_main_phase(&mut engine, P0);
    assert_eq!(pt(&engine, bears), (2, 2));
    assert_eq!(pt(&engine, lions), (2, 1));
}
