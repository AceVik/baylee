//! `cards/2005/src/sok/into_the_fray.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;
use baylee_card_testkit::card_tests::legends_kit as lk;
use baylee_core::generated::index;

// oracle_id = "3d165dec-1821-4d3f-8407-8ce8bb347f8b"
fn into_the_fray() -> CardIndex {
    card_index("3d165dec-1821-4d3f-8407-8ce8bb347f8b")
}

/// Into the Fray ({R}): forces target creature to attack this turn if able,
/// rejecting an empty attack declaration while allowing the forced attack.
#[test]
fn into_the_fray_forces_target_creature_to_attack_if_able() {
    let mut engine = lk::game(SEED, &[], &[index::GRIZZLY_BEARS], &[into_the_fray()], &[]);
    let bears = lk::obj(&engine, P1, index::GRIZZLY_BEARS);

    reach_their_main_phase(&mut engine, P1);
    engine.apply(P1, PlayerAction::PassPriority).unwrap();

    lk::float(&mut engine, P0, &[(ManaColor::Red, 1)]);
    lk::cast_at(&mut engine, P0, into_the_fray(), &[bears], &[]);

    let able = lk::attackers_offered(&mut engine);
    assert!(able.contains(&bears));
    assert!(
        engine
            .apply(P1, PlayerAction::DeclareAttackers { attackers: vec![] })
            .is_err(),
        "creature forced to attack may not sit back"
    );
    engine
        .apply(
            P1,
            PlayerAction::DeclareAttackers {
                attackers: vec![(bears, Defender::Player(P0))],
            },
        )
        .expect("declaring the forced attacker succeeds");
}

/// Splice onto Arcane {R}: splicing onto Unnatural Speed keeps Into the Fray
/// in hand while still forcing the targeted creature to attack.
#[test]
fn into_the_fray_splices_onto_arcane_and_forces_attack() {
    let mut engine = lk::game(
        SEED,
        &[],
        &[index::GRIZZLY_BEARS],
        &[into_the_fray(), index::UNNATURAL_SPEED],
        &[],
    );
    let bears = lk::obj(&engine, P1, index::GRIZZLY_BEARS);
    let fray = in_hand(&engine, P0, into_the_fray()).expect("Into the Fray in hand");

    reach_their_main_phase(&mut engine, P1);
    engine.apply(P1, PlayerAction::PassPriority).unwrap();

    lk::float(&mut engine, P0, &[(ManaColor::Red, 2)]);
    splice_onto_arcane(&mut engine, P0, index::UNNATURAL_SPEED, fray);
    lk::aim(&mut engine, &[bears], &[]);
    lk::aim(&mut engine, &[bears], &[]);
    lk::settle(&mut engine);

    assert_eq!(lk::zone_of(&engine, fray), Zone::Hand);

    let _ = lk::attackers_offered(&mut engine);
    assert!(
        engine
            .apply(P1, PlayerAction::DeclareAttackers { attackers: vec![] })
            .is_err(),
        "spliced Into the Fray forces the creature to attack"
    );
}
