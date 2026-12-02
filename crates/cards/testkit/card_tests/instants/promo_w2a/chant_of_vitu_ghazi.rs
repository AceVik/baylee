//! `cards/2005/src/rav/chant_of_vitu_ghazi.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;
use baylee_card_testkit::card_tests::legends_kit as lk;
use baylee_core::generated::index;
use baylee_engine::turn::Step;

// oracle_id = "e245a736-5f65-4159-8e39-e279e1f8794f"
fn chant_of_vitu_ghazi() -> CardIndex {
    card_index("e245a736-5f65-4159-8e39-e279e1f8794f")
}

/// Chant of Vitu-Ghazi ({6}{W}{W}, Convoke): convokes colored and generic mana,
/// prevents both combat and noncombat creature damage this turn while gaining
/// that much life, and does not prevent noncreature spell damage.
#[test]
fn chant_of_vitu_ghazi_convokes_prevents_creature_damage_and_gains_life() {
    let mut engine = lk::game(
        SEED,
        &[
            index::SAVANNAH_LIONS,
            index::PEARLED_UNICORN,
            index::GRIZZLY_BEARS,
        ],
        &[index::HILL_GIANT, index::PRODIGAL_SORCERER],
        &[chant_of_vitu_ghazi()],
        &[index::SHOCK],
    );
    let lions = lk::obj(&engine, P0, index::SAVANNAH_LIONS);
    let unicorn = lk::obj(&engine, P0, index::PEARLED_UNICORN);
    let bears = lk::obj(&engine, P0, index::GRIZZLY_BEARS);
    let giant = lk::obj(&engine, P1, index::HILL_GIANT);

    // Advance to P1's first main phase so P1's Hill Giant can attack.
    reach_their_main_phase(&mut engine, P1);
    engine.apply(P1, PlayerAction::PassPriority).unwrap();

    // P0 floats {5} and convokes {W}{W}{1} using Lions, Unicorn, and Bears.
    lk::float(&mut engine, P0, &[(ManaColor::Colorless, 5)]);
    cast_with_floating(&mut engine, P0, chant_of_vitu_ghazi());
    lk::aim(&mut engine, &[lions, unicorn, bears], &[]);
    lk::settle(&mut engine);

    assert_eq!(lk::pool_total(&engine, P0), 0);
    assert!(is_tapped(&engine, lions) && is_tapped(&engine, unicorn) && is_tapped(&engine, bears));

    // P1 attacks with Hill Giant (3/3) unblocked: 3 damage prevented -> P0 gains 3 life.
    let _ = lk::attack(&mut engine, &[giant]);
    lk::block(&mut engine, &[]);
    lk::through_combat(&mut engine);
    assert_eq!(
        lk::life(&engine, P0),
        23,
        "prevented 3 combat damage and gained 3 life"
    );

    // P1 pings P0 with Prodigal Sorcerer: noncombat creature damage also prevented (+1 life).
    lk::to_step(&mut engine, P1, Step::Main);
    lk::use_ability(&mut engine, P1, index::PRODIGAL_SORCERER, 0, &[], &[P0]);
    assert_eq!(
        lk::life(&engine, P0),
        24,
        "prevented 1 noncombat creature damage and gained 1 life"
    );

    // Negative control: Shock (instant, not a creature) is NOT prevented.
    lk::float(&mut engine, P1, &[(ManaColor::Red, 1)]);
    lk::cast_at(&mut engine, P1, index::SHOCK, &[], &[P0]);
    assert_eq!(
        lk::life(&engine, P0),
        22,
        "noncreature spell damage is not prevented"
    );
}
