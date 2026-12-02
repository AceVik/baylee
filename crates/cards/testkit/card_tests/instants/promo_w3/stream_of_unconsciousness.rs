//! `cards/instants/mv_1/stream_of_unconsciousness.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;
use baylee_card_testkit::card_tests::legends_kit as lk;
use baylee_core::generated::index;

const P0: PlayerId = PlayerId::new(0);
const P1: PlayerId = PlayerId::new(1);

// oracle_id = "7da64f81-64d0-4019-a208-9ee8b6782d85"
fn stream_of_unconsciousness() -> CardIndex {
    card_index("7da64f81-64d0-4019-a208-9ee8b6782d85")
}

/// Stream of Unconsciousness (`{U}`): gives target creature -4/-0 until end of
/// turn, drawing a card if and only if you control a Wizard.
#[test]
fn stream_of_unconsciousness_shrinks_power_and_draws_only_with_wizard() {
    let mut engine = lk::game(
        SEED,
        &[],
        &[index::CRAW_WURM, index::SERRA_ANGEL],
        &[
            stream_of_unconsciousness(),
            stream_of_unconsciousness(),
            index::PRODIGAL_SORCERER,
        ],
        &[],
    );
    let wurm = lk::obj(&engine, P1, index::CRAW_WURM);
    let angel = lk::obj(&engine, P1, index::SERRA_ANGEL);
    let lib_before = library_size(&engine, P0);

    // Without a Wizard: -4/-0 on Craw Wurm (6/4 -> 2/4), no card drawn.
    lk::float(&mut engine, P0, &[(ManaColor::Blue, 1)]);
    lk::cast_at(&mut engine, P0, stream_of_unconsciousness(), &[wurm], &[]);
    assert_eq!(pt(&engine, wurm), (2, 4));
    assert_eq!(
        library_size(&engine, P0),
        lib_before,
        "no draw without Wizard"
    );

    // Deploy Prodigal Sorcerer (Wizard), then cast second Stream on Serra Angel.
    lk::float(&mut engine, P0, &[(ManaColor::Blue, 3)]);
    cast_with_floating(&mut engine, P0, index::PRODIGAL_SORCERER);
    lk::settle(&mut engine);

    lk::float(&mut engine, P0, &[(ManaColor::Blue, 1)]);
    lk::cast_at(&mut engine, P0, stream_of_unconsciousness(), &[angel], &[]);
    assert_eq!(pt(&engine, angel), (0, 4));
    assert_eq!(
        library_size(&engine, P0),
        lib_before - 1,
        "drew 1 card because P0 controls a Wizard"
    );

    // Both debuffs expire next turn.
    reach_their_main_phase(&mut engine, P1);
    reach_their_main_phase(&mut engine, P0);
    assert_eq!(pt(&engine, wurm), (6, 4));
    assert_eq!(pt(&engine, angel), (4, 4));
}
