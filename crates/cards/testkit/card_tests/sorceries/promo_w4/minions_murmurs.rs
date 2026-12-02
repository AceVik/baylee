//! `cards/sorceries/promo_w4/minions_murmurs.rs`, played.

#[allow(clippy::wildcard_imports)] // the parent's vocabulary and helpers
use super::*;
use baylee_core::generated::index;

// oracle_id = "fd755ec1-6727-4165-a7fd-5d9b59754ada"
fn minions_murmurs() -> CardIndex {
    card_index("fd755ec1-6727-4165-a7fd-5d9b59754ada")
}

/// `Minions' Murmurs` (`{2}{B}{B}`): draws X cards and loses X life, where X is
/// the number of creatures you control (ignoring opponent's creatures).
#[test]
fn minions_murmurs_draws_and_loses_life_equal_to_creatures_you_control() {
    let p0 = PlayerId::new(0);
    let mut engine = Duel::new(SEED, swamp())
        .battlefield(
            0,
            &[
                swamp(),
                swamp(),
                swamp(),
                swamp(),
                index::GRIZZLY_BEARS,
                index::SAVANNAH_LIONS,
                index::HILL_GIANT,
            ],
        )
        .battlefield(1, &[index::GRIZZLY_BEARS, index::HILL_GIANT])
        .hand(0, &[minions_murmurs()])
        .start();
    keep_mulligans(&mut engine);
    reach_main_phase(&mut engine, p0);

    let lib_before = library_size(&engine, p0);
    cast_from_hand(&mut engine, p0, minions_murmurs());
    pass_until(&mut engine, stack_is_empty);

    assert_eq!(
        engine.state().zones.list(ZoneLocation::Hand(p0)).len(),
        3,
        "drew 3 cards for 3 controlled creatures"
    );
    assert_eq!(library_size(&engine, p0), lib_before - 3);
    assert_eq!(
        engine.state().players[0].life,
        17,
        "lost 3 life for 3 controlled creatures"
    );
    assert_eq!(engine.state().players[1].life, 20);
}
