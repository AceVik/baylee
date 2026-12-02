//! `cards/instants/mv_4/momentous_fall.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;
use baylee_card_testkit::card_tests::legends_kit as lk;
use baylee_core::generated::index;

const P0: PlayerId = PlayerId::new(0);

// oracle_id = "6a5ce1b0-ac78-4a74-9eb7-4064e1687bf1"
fn momentous_fall() -> CardIndex {
    card_index("6a5ce1b0-ac78-4a74-9eb7-4064e1687bf1")
}

/// Momentous Fall (`{2}{G}{G}`): uncastable without a creature to sacrifice;
/// sacrificing a 6/4 Craw Wurm draws 6 cards (power) and gains 4 life
/// (toughness).
#[test]
fn momentous_fall_draws_equal_to_power_and_gains_life_equal_to_toughness() {
    let mut engine = lk::game(
        SEED,
        &[index::CRAW_WURM, index::SAVANNAH_LIONS],
        &[],
        &[momentous_fall()],
        &[],
    );
    let wurm = lk::obj(&engine, P0, index::CRAW_WURM);
    let lions = lk::obj(&engine, P0, index::SAVANNAH_LIONS);
    let lib_before = library_size(&engine, P0);

    lk::float(&mut engine, P0, &[(ManaColor::Green, 4)]);
    cast_with_floating(&mut engine, P0, momentous_fall());
    let Pending::ChooseCards { options, .. } = engine.pending().clone() else {
        panic!("expected sacrifice prompt, got {:?}", engine.pending());
    };
    assert!(options.contains(&wurm));
    assert!(options.contains(&lions));
    engine
        .apply(
            P0,
            PlayerAction::ChooseObjects {
                objects: vec![wurm],
            },
        )
        .unwrap();
    lk::settle(&mut engine);

    assert_eq!(lk::zone_of(&engine, wurm), Zone::Graveyard);
    assert_eq!(lk::zone_of(&engine, lions), Zone::Battlefield);
    assert_eq!(
        library_size(&engine, P0),
        lib_before - 6,
        "drew 6 cards equal to Craw Wurm's power"
    );
    assert_eq!(
        lk::life(&engine, P0),
        24,
        "gained 4 life equal to Craw Wurm's toughness"
    );
}

/// Momentous Fall (`{2}{G}{G}`): cannot be cast while controlling no creatures.
#[test]
fn momentous_fall_requires_a_creature_to_sacrifice() {
    let mut engine = lk::game(SEED, &[], &[index::CRAW_WURM], &[momentous_fall()], &[]);
    lk::float(&mut engine, P0, &[(ManaColor::Green, 4)]);
    assert!(!lk::castable(&engine, P0, momentous_fall()));
}
