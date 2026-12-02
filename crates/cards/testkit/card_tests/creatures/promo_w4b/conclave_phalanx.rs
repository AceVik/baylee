//! `crates/cards/sets/2005/src/rav/conclave_phalanx.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;
use baylee_card_testkit::card_tests::legends_kit as lk;
use baylee_core::generated::index;

fn conclave_phalanx() -> CardIndex {
    card_index("5a1bebe9-c940-4fac-8572-0833808eaa55")
}

/// Conclave Phalanx ({4}{W} 2/4 Human Soldier):
/// "Convoke."
/// "When this creature enters, you gain 1 life for each creature you control."
#[test]
fn conclave_phalanx_convokes_and_gains_life_for_each_creature_you_control() {
    let mut e = lk::game(
        SEED,
        &[index::SAVANNAH_LIONS, index::GRIZZLY_BEARS],
        &[index::HILL_GIANT],
        &[conclave_phalanx()],
        &[],
    );
    let lions = lk::obj(&e, lk::P0, index::SAVANNAH_LIONS);
    let bears = lk::obj(&e, lk::P0, index::GRIZZLY_BEARS);

    // Float {3} — convoke Lions ({W}) and Bears ({1}) to pay {4}{W}.
    lk::float(&mut e, lk::P0, &[(ManaColor::Colorless, 3)]);
    cast_with_floating(&mut e, lk::P0, conclave_phalanx());
    lk::aim(&mut e, &[lions, bears], &[]);
    lk::settle(&mut e);

    assert!(lk::tapped(&e, lions) && lk::tapped(&e, bears));
    // P0 controls 3 creatures (Lions, Bears, Phalanx); opponent's Hill Giant does not count.
    assert_eq!(lk::life(&e, lk::P0), 23);
}
