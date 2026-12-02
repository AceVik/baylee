//! `cards/instants/mv_3/resounding_thunder.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;
use baylee_card_testkit::card_tests::legends_kit as lk;

const P0: PlayerId = PlayerId::new(0);
const P1: PlayerId = PlayerId::new(1);

// oracle_id = "b0e1d26e-2fa1-4826-bfe9-01b0bd2c138b"
fn resounding_thunder() -> CardIndex {
    card_index("b0e1d26e-2fa1-4826-bfe9-01b0bd2c138b")
}

/// Resounding Thunder (`{2}{R}`): casting deals 3 damage to any target;
/// cycling (`{5}{B}{R}{G}`) deals 6 damage to any target and draws a card.
#[test]
fn resounding_thunder_deals_three_on_cast_and_six_plus_draw_on_cycle() {
    let mut engine = lk::game(
        SEED,
        &[],
        &[],
        &[resounding_thunder(), resounding_thunder()],
        &[],
    );
    let lib_before = library_size(&engine, P0);

    // Direct cast: 3 damage to P1 (20 -> 17).
    lk::float(&mut engine, P0, &[(ManaColor::Red, 3)]);
    lk::cast_at(&mut engine, P0, resounding_thunder(), &[], &[P1]);
    assert_eq!(lk::life(&engine, P1), 17);

    // Cycling ({5}{B}{R}{G}): 6 damage to P1 (17 -> 11) and draws 1 card.
    lk::float(
        &mut engine,
        P0,
        &[
            (ManaColor::Black, 6),
            (ManaColor::Red, 1),
            (ManaColor::Green, 1),
        ],
    );
    activate(&mut engine, P0, resounding_thunder(), 0);
    pass_until(&mut engine, |e| {
        matches!(e.pending(), Pending::ChooseTargets { .. })
    });
    lk::aim(&mut engine, &[], &[P1]);
    lk::settle(&mut engine);

    assert_eq!(lk::life(&engine, P1), 11);
    assert_eq!(library_size(&engine, P0), lib_before - 1);
}
