//! `cards/instants/mv_4/slingbow_trap.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;
use baylee_card_testkit::card_tests::legends_kit as lk;
use baylee_core::generated::index;

const P0: PlayerId = PlayerId::new(0);
const P1: PlayerId = PlayerId::new(1);

// oracle_id = "66ce0ae5-7000-4e4a-891f-f571f0e58cd7"
fn slingbow_trap() -> CardIndex {
    card_index("66ce0ae5-7000-4e4a-891f-f571f0e58cd7")
}

/// Slingbow Trap (`{3}{G}`, Trap `{G}`): white flying attackers do not unlock
/// `{G}`; when a black creature with flying attacks, it casts for `{G}` and
/// destroys target attacking creature with flying.
#[test]
fn slingbow_trap_unlocks_on_black_flyer_and_destroys_attacking_flyer() {
    let mut engine = lk::game(
        SEED,
        &[],
        &[index::SERRA_ANGEL, index::SENGIR_VAMPIRE, index::HILL_GIANT],
        &[slingbow_trap()],
        &[],
    );
    let angel = lk::obj(&engine, P1, index::SERRA_ANGEL);
    let vampire = lk::obj(&engine, P1, index::SENGIR_VAMPIRE);
    let giant = lk::obj(&engine, P1, index::HILL_GIANT);

    // Turn 2: P1 attacks only with white Serra Angel -> {G} is NOT enough.
    reach_their_main_phase(&mut engine, P1);
    let _ = lk::attack(&mut engine, &[angel]);
    lk::block(&mut engine, &[]);
    lk::to_step(&mut engine, P0, Step::DeclareBlockers);
    lk::float(&mut engine, P0, &[(ManaColor::Green, 1)]);
    assert!(
        !lk::castable(&engine, P0, slingbow_trap()),
        "white flying attacker does not unlock black-flyer trap cost"
    );
    lk::through_combat(&mut engine);

    // Turn 4: P1 attacks with black flying Sengir Vampire and non-flying Hill Giant.
    reach_their_main_phase(&mut engine, P0);
    reach_their_main_phase(&mut engine, P1);
    let _ = lk::attack(&mut engine, &[vampire, giant]);
    lk::block(&mut engine, &[]);
    lk::to_step(&mut engine, P0, Step::DeclareBlockers);

    lk::float(&mut engine, P0, &[(ManaColor::Green, 1)]);
    assert!(lk::castable(&engine, P0, slingbow_trap()));
    cast_with_floating(&mut engine, P0, slingbow_trap());
    if let Pending::ChooseCastMode { options, .. } = engine.pending().clone() {
        let trap = options
            .iter()
            .find(|o| matches!(o.kind, CastModeKind::Alternative(_)))
            .expect("Trap alternative cost offered");
        engine
            .apply(
                P0,
                PlayerAction::ChooseMode(usize::try_from(trap.index).unwrap()),
            )
            .unwrap();
    }
    let Pending::ChooseTargets { options, .. } = engine.pending().clone() else {
        panic!("expected target choice, got {:?}", engine.pending());
    };
    assert_eq!(
        options,
        vec![vampire],
        "only attacking creatures with flying are legal (excludes {giant:?})"
    );
    lk::aim(&mut engine, &[vampire], &[]);
    lk::settle(&mut engine);

    assert_eq!(lk::zone_of(&engine, vampire), Zone::Graveyard);
    assert_eq!(lk::zone_of(&engine, giant), Zone::Battlefield);
}
