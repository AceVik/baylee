//! `cards/sets/2001/src/ody/spiritualize.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;
use baylee_card_testkit::card_tests::legends_kit as lk;
use baylee_core::generated::index;

const P0: PlayerId = PlayerId::new(0);
const P1: PlayerId = PlayerId::new(1);

// oracle_id = "15c4a13e-33ae-4d08-bb1a-535d8b82ca07"
fn spiritualize() -> CardIndex {
    card_index("15c4a13e-33ae-4d08-bb1a-535d8b82ca07")
}

/// `Spiritualize` ({2}{W}): draws a card and, until end of turn, whenever
/// target creature deals damage (including noncombat damage), you gain that much life.
#[test]
fn spiritualize_draws_a_card_and_gains_life_on_noncombat_damage() {
    let mut engine = lk::game(
        SEED,
        &[index::PRODIGAL_SORCERER],
        &[],
        &[spiritualize()],
        &[],
    );
    let sorcerer = lk::obj(&engine, P0, index::PRODIGAL_SORCERER);

    lk::float(&mut engine, P0, &[(ManaColor::White, 3)]);
    lk::cast_at(&mut engine, P0, spiritualize(), &[sorcerer], &[]);
    assert_eq!(
        engine.state().zones.list(ZoneLocation::Hand(P0)).len(),
        1,
        "caster drew a card"
    );

    lk::use_ability(&mut engine, P0, index::PRODIGAL_SORCERER, 0, &[], &[P1]);
    assert_eq!(lk::life(&engine, P1), 19, "Sorcerer dealt 1 damage");
    assert_eq!(
        lk::life(&engine, P0),
        21,
        "caster gained 1 life when the targeted creature dealt 1 damage"
    );
}

/// Targeting an opponent's creature still gains life for `Spiritualize`'s
/// controller on combat damage this turn, and expires at end of turn.
#[test]
fn spiritualize_on_opponents_creature_gains_caster_life_and_expires_eot() {
    let mut engine = lk::game(SEED, &[], &[index::HILL_GIANT], &[spiritualize()], &[]);
    let giant = lk::obj(&engine, P1, index::HILL_GIANT);

    reach_their_main_phase(&mut engine, P1);
    lk::attack(&mut engine, &[giant]);
    lk::block(&mut engine, &[]);

    lk::to_step(&mut engine, P0, Step::DeclareBlockers);
    lk::float(&mut engine, P0, &[(ManaColor::White, 3)]);
    lk::cast_at(&mut engine, P0, spiritualize(), &[giant], &[]);

    lk::through_combat(&mut engine);
    assert_eq!(
        lk::life(&engine, P0),
        20,
        "P0 took 3 combat damage and gained 3 life from Spiritualize"
    );
    assert_eq!(lk::life(&engine, P1), 20, "opponent does not gain the life");

    // Next turn, the delayed trigger has expired.
    reach_their_main_phase(&mut engine, P0);
    reach_their_main_phase(&mut engine, P1);
    lk::attack(&mut engine, &[giant]);
    lk::block(&mut engine, &[]);
    lk::through_combat(&mut engine);
    assert_eq!(
        lk::life(&engine, P0),
        17,
        "no life is gained on a later turn after Spiritualize expires"
    );
}
