//! `cards/instants/mv_3/luminescent_rain.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;
use baylee_card_testkit::card_tests::legends_kit as lk;
use baylee_core::generated::{index, subtypes};

const P0: PlayerId = PlayerId::new(0);

// oracle_id = "7e23a2e7-b8b3-424f-8922-a1adb1db3f4d"
fn luminescent_rain() -> CardIndex {
    card_index("7e23a2e7-b8b3-424f-8922-a1adb1db3f4d")
}

/// Luminescent Rain (`{2}{G}`): chooses a creature type and gains 2 life for
/// each permanent you control of that type (excluding other types and
/// opponent's permanents).
#[test]
fn luminescent_rain_gains_two_life_per_controlled_permanent_of_chosen_type() {
    let mut engine = lk::game(
        SEED,
        &[
            index::LLANOWAR_ELVES,
            index::LLANOWAR_ELVES,
            index::LLANOWAR_ELVES,
            index::GRIZZLY_BEARS,
        ],
        &[index::LLANOWAR_ELVES, index::LLANOWAR_ELVES],
        &[luminescent_rain()],
        &[],
    );

    lk::float(&mut engine, P0, &[(ManaColor::Green, 3)]);
    cast_with_floating(&mut engine, P0, luminescent_rain());
    pass_until(&mut engine, |e| {
        matches!(e.pending(), Pending::ChooseSubtype { .. })
    });
    engine
        .apply(P0, PlayerAction::ChooseSubtype(subtypes::creature::ELF))
        .expect("choose Elf");
    lk::settle(&mut engine);

    assert_eq!(
        lk::life(&engine, P0),
        26,
        "gained 2 life for each of P0's 3 Elves (excludes Bear and P1's Elves)"
    );
}
