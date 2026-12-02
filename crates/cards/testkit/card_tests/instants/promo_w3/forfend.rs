//! `cards/instants/mv_2/forfend.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;
use baylee_card_testkit::card_tests::legends_kit as lk;
use baylee_core::generated::index;

const P0: PlayerId = PlayerId::new(0);
const P1: PlayerId = PlayerId::new(1);

// oracle_id = "59f8f2c4-d30d-411c-9fac-a5a3219bb124"
fn forfend() -> CardIndex {
    card_index("59f8f2c4-d30d-411c-9fac-a5a3219bb124")
}

/// Forfend (`{1}{W}`): prevents all damage that would be dealt to any creature
/// this turn (including creatures entering after resolution), while still
/// allowing damage to players.
#[test]
fn forfend_prevents_damage_to_all_creatures_but_not_players() {
    let mut engine = lk::game(
        SEED,
        &[index::GRIZZLY_BEARS],
        &[index::GRIZZLY_BEARS],
        &[
            forfend(),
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

    lk::float(&mut engine, P0, &[(ManaColor::White, 2)]);
    cast_with_floating(&mut engine, P0, forfend());
    lk::settle(&mut engine);

    // Both players' existing creatures take 0 damage.
    lk::float(&mut engine, P0, &[(ManaColor::Red, 2)]);
    lk::cast_at(&mut engine, P0, index::SHOCK, &[my_bears], &[]);
    lk::cast_at(&mut engine, P0, index::SHOCK, &[opp_bears], &[]);
    assert_eq!(lk::zone_of(&engine, my_bears), Zone::Battlefield);
    assert_eq!(lk::zone_of(&engine, opp_bears), Zone::Battlefield);
    assert_eq!(lk::damage_on(&engine, my_bears), 0);
    assert_eq!(lk::damage_on(&engine, opp_bears), 0);

    // Creature entering after Forfend resolved is also shielded (CR 615.1).
    lk::float(&mut engine, P0, &[(ManaColor::White, 1)]);
    cast_with_floating(&mut engine, P0, index::SAVANNAH_LIONS);
    lk::settle(&mut engine);
    let lions = lk::obj(&engine, P0, index::SAVANNAH_LIONS);
    lk::float(&mut engine, P0, &[(ManaColor::Red, 1)]);
    lk::cast_at(&mut engine, P0, index::SHOCK, &[lions], &[]);
    assert_eq!(lk::zone_of(&engine, lions), Zone::Battlefield);
    assert_eq!(lk::damage_on(&engine, lions), 0);

    // Damage to a player is NOT prevented.
    lk::float(&mut engine, P0, &[(ManaColor::Red, 1)]);
    lk::cast_at(&mut engine, P0, index::SHOCK, &[], &[P1]);
    assert_eq!(lk::life(&engine, P1), 18);
}
