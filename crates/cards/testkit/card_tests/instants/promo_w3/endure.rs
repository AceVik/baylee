//! `cards/instants/mv_5/endure.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;
use baylee_card_testkit::card_tests::legends_kit as lk;
use baylee_core::generated::index;

const P0: PlayerId = PlayerId::new(0);
const P1: PlayerId = PlayerId::new(1);

// oracle_id = "f4cd32f0-d6aa-4497-b8db-a0bf4c3c31de"
fn endure() -> CardIndex {
    card_index("f4cd32f0-d6aa-4497-b8db-a0bf4c3c31de")
}

/// Endure (`{3}{W}{W}`): prevents all damage that would be dealt to you and
/// permanents you control this turn (including creatures entering later that
/// turn), without preventing damage to opponent's permanents.
#[test]
fn endure_prevents_damage_to_you_and_your_permanents_including_new_ones() {
    let mut engine = lk::game(
        SEED,
        &[index::GRIZZLY_BEARS],
        &[index::GRIZZLY_BEARS],
        &[
            endure(),
            index::SAVANNAH_LIONS,
            index::SHOCK,
            index::SHOCK,
            index::SHOCK,
            index::SHOCK,
        ],
        &[],
    );
    let my_bears = lk::obj(&engine, P0, index::GRIZZLY_BEARS);
    let opp_bears = lk::obj(&engine, P1, index::GRIZZLY_BEARS);

    lk::float(&mut engine, P0, &[(ManaColor::White, 5)]);
    cast_with_floating(&mut engine, P0, endure());
    lk::settle(&mut engine);

    // Damage to P0 is prevented.
    lk::float(&mut engine, P0, &[(ManaColor::Red, 1)]);
    lk::cast_at(&mut engine, P0, index::SHOCK, &[], &[P0]);
    assert_eq!(lk::life(&engine, P0), 20);

    // Damage to P0's existing Grizzly Bears is prevented.
    lk::float(&mut engine, P0, &[(ManaColor::Red, 1)]);
    lk::cast_at(&mut engine, P0, index::SHOCK, &[my_bears], &[]);
    assert_eq!(lk::zone_of(&engine, my_bears), Zone::Battlefield);
    assert_eq!(lk::damage_on(&engine, my_bears), 0);

    // A creature entering AFTER Endure resolved is also protected (CR 615.1).
    lk::float(&mut engine, P0, &[(ManaColor::White, 1)]);
    cast_with_floating(&mut engine, P0, index::SAVANNAH_LIONS);
    lk::settle(&mut engine);
    let lions = lk::obj(&engine, P0, index::SAVANNAH_LIONS);
    lk::float(&mut engine, P0, &[(ManaColor::Red, 1)]);
    lk::cast_at(&mut engine, P0, index::SHOCK, &[lions], &[]);
    assert_eq!(lk::zone_of(&engine, lions), Zone::Battlefield);
    assert_eq!(lk::damage_on(&engine, lions), 0);

    // Damage to opponent's permanent is NOT prevented.
    lk::float(&mut engine, P0, &[(ManaColor::Red, 1)]);
    lk::cast_at(&mut engine, P0, index::SHOCK, &[opp_bears], &[]);
    assert_eq!(lk::zone_of(&engine, opp_bears), Zone::Graveyard);
}
