//! `cards/instants/mv_2/swerve.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;
use baylee_card_testkit::card_tests::legends_kit as lk;
use baylee_core::generated::index;

const P0: PlayerId = PlayerId::new(0);
const P1: PlayerId = PlayerId::new(1);

// oracle_id = "c68627b1-025c-48c9-9646-98eb2d268e71"
fn swerve() -> CardIndex {
    card_index("c68627b1-025c-48c9-9646-98eb2d268e71")
}

/// Swerve (`{U}{R}`): cannot target a spell without a single target; changes
/// the target of target single-target spell without costing life.
#[test]
fn swerve_redirects_single_target_spell_without_life_loss() {
    let mut engine = lk::game(
        SEED,
        &[],
        &[],
        &[swerve()],
        &[index::GLORIOUS_ANTHEM, index::LIGHTNING_BOLT],
    );
    reach_their_main_phase(&mut engine, P1);

    // Zero-target Glorious Anthem is not a legal target.
    lk::float(&mut engine, P1, &[(ManaColor::White, 3)]);
    cast_with_floating(&mut engine, P1, index::GLORIOUS_ANTHEM);
    lk::pass_once(&mut engine);

    lk::float(
        &mut engine,
        P0,
        &[(ManaColor::Blue, 1), (ManaColor::Red, 1)],
    );
    assert!(
        !lk::castable(&engine, P0, swerve()),
        "zero-target spell excluded by WithSingleTarget"
    );
    lk::settle(&mut engine);

    // P1 casts Lightning Bolt at P0; P0 swerves it onto P1.
    lk::float(&mut engine, P1, &[(ManaColor::Red, 1)]);
    cast_with_floating(&mut engine, P1, index::LIGHTNING_BOLT);
    lk::aim(&mut engine, &[], &[P0]);
    let bolt = on_stack(&engine, index::LIGHTNING_BOLT).expect("Bolt on stack");
    lk::pass_once(&mut engine);

    cast_with_floating(&mut engine, P0, swerve());
    lk::aim(&mut engine, &[bolt], &[]);
    pass_until(&mut engine, |e| {
        matches!(e.pending(), Pending::ChooseTargets { .. })
    });
    let Pending::ChooseTargets { player_options, .. } = engine.pending().clone() else {
        panic!("expected retarget prompt, got {:?}", engine.pending());
    };
    assert!(
        !player_options.contains(&P0),
        "retarget must choose a new target (CR 115.7a)"
    );
    assert!(player_options.contains(&P1));
    lk::aim(&mut engine, &[], &[P1]);
    lk::settle(&mut engine);

    assert_eq!(lk::life(&engine, P0), 20, "Swerve costs no life");
    assert_eq!(lk::life(&engine, P1), 17, "redirected Bolt dealt 3 to P1");
}
