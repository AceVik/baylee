//! `cards/2004/src/chk/yamabushi_s_flame.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;
use baylee_card_testkit::card_tests::legends_kit as lk;
use baylee_core::generated::index;

// oracle_id = "0462e985-c99e-4404-b212-e9d8baecce72"
fn yamabushi_s_flame() -> CardIndex {
    card_index("0462e985-c99e-4404-b212-e9d8baecce72")
}

/// Yamabushi's Flame ({2}{R}): deals 3 damage to any target, exiling a
/// creature if that lethal damage causes it to die, and also exiling a larger
/// creature that dies later the same turn.
#[test]
fn yamabushi_s_flame_exiles_creature_killed_now_or_later_this_turn() {
    let mut engine = lk::game(
        SEED,
        &[],
        &[index::HILL_GIANT, index::SERRA_ANGEL],
        &[yamabushi_s_flame(), yamabushi_s_flame(), index::SHOCK],
        &[],
    );
    let giant = lk::obj(&engine, P1, index::HILL_GIANT);
    let angel = lk::obj(&engine, P1, index::SERRA_ANGEL);

    // Lethal 3 damage on 3/3 Hill Giant -> exiled instead of dying.
    lk::float(
        &mut engine,
        P0,
        &[(ManaColor::Red, 1), (ManaColor::Colorless, 2)],
    );
    lk::cast_at(&mut engine, P0, yamabushi_s_flame(), &[giant], &[]);
    assert!(
        is_exiled(&engine, giant),
        "creature killed by Yamabushi's Flame is exiled"
    );

    // Nonlethal 3 damage on 4/4 Serra Angel -> survives, then dies to Shock this turn -> exiled.
    lk::float(
        &mut engine,
        P0,
        &[(ManaColor::Red, 1), (ManaColor::Colorless, 2)],
    );
    lk::cast_at(&mut engine, P0, yamabushi_s_flame(), &[angel], &[]);
    assert_eq!(lk::zone_of(&engine, angel), Zone::Battlefield);
    assert_eq!(lk::damage_on(&engine, angel), 3);

    lk::float(&mut engine, P0, &[(ManaColor::Red, 1)]);
    lk::cast_at(&mut engine, P0, index::SHOCK, &[angel], &[]);
    assert!(
        is_exiled(&engine, angel),
        "creature dealt damage by Yamabushi's Flame is exiled when it dies later this turn"
    );
}

/// Yamabushi's Flame can also deal 3 damage directly to a player.
#[test]
fn yamabushi_s_flame_can_target_player() {
    let mut engine = lk::game(SEED, &[], &[], &[yamabushi_s_flame()], &[]);

    lk::float(
        &mut engine,
        P0,
        &[(ManaColor::Red, 1), (ManaColor::Colorless, 2)],
    );
    lk::cast_at(&mut engine, P0, yamabushi_s_flame(), &[], &[P1]);

    assert_eq!(lk::life(&engine, P1), 17);
}
