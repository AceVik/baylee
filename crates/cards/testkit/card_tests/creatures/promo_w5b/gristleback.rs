//! `crates/cards/sets/2006/src/gpt/gristleback.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;
use baylee_card_testkit::card_tests::legends_kit as lk;
use baylee_core::generated::index;

fn gristleback() -> CardIndex {
    card_index("36f4d359-f46c-4da4-a8c2-1fe1799ac3f7")
}

/// Gristleback ({2}{G} 2/2 Boar Beast):
/// "Bloodthirst 1."
/// "Sacrifice this creature: You gain life equal to this creature's power."
#[test]
fn gristleback_bloodthirst_1_boosts_life_gained_on_sacrifice() {
    let mut e = lk::game(SEED, &[], &[], &[index::LIGHTNING_BOLT, gristleback()], &[]);

    // Damage P1 first -> Bloodthirst 1 enters Gristleback as a 3/3.
    lk::float(
        &mut e,
        lk::P0,
        &[
            (ManaColor::Red, 1),
            (ManaColor::Green, 1),
            (ManaColor::Colorless, 2),
        ],
    );
    lk::cast_at(&mut e, lk::P0, index::LIGHTNING_BOLT, &[], &[lk::P1]);
    lk::cast_at(&mut e, lk::P0, gristleback(), &[], &[]);

    let boar = lk::obj(&e, lk::P0, gristleback());
    assert_eq!(pt(&e, boar), (3, 3));

    // Sacrifice 3/3 Gristleback -> gains 3 life using last-known power.
    lk::use_ability(&mut e, lk::P0, gristleback(), 0, &[], &[]);
    assert_eq!(lk::zone_of(&e, boar), Zone::Graveyard);
    assert_eq!(lk::life(&e, lk::P0), 23);
}
