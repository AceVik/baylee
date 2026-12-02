//! `cards/instants/mv_2/imp_s_mischief.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;
use baylee_card_testkit::card_tests::legends_kit as lk;
use baylee_core::generated::index;

const P0: PlayerId = PlayerId::new(0);
const P1: PlayerId = PlayerId::new(1);

// oracle_id = "30ec73ad-c7a1-4527-8dc6-44bdd65b9ba6"
fn imp_s_mischief() -> CardIndex {
    card_index("30ec73ad-c7a1-4527-8dc6-44bdd65b9ba6")
}

/// Imp's Mischief (`{1}{B}`): cannot target a spell with zero targets; changes
/// the target of a single-target spell and causes the caster to lose life equal
/// to that spell's mana value.
#[test]
fn imp_s_mischief_retargets_single_target_spell_and_loses_mv_life() {
    let mut engine = lk::game(
        SEED,
        &[],
        &[],
        &[imp_s_mischief()],
        &[index::GLORIOUS_ANTHEM, index::LIGHTNING_BOLT],
    );
    reach_their_main_phase(&mut engine, P1);

    // A zero-target spell (Glorious Anthem) is not a legal target.
    lk::float(&mut engine, P1, &[(ManaColor::White, 3)]);
    cast_with_floating(&mut engine, P1, index::GLORIOUS_ANTHEM);
    lk::pass_once(&mut engine);

    lk::float(&mut engine, P0, &[(ManaColor::Black, 2)]);
    assert!(
        !lk::castable(&engine, P0, imp_s_mischief()),
        "zero-target spell is excluded by WithSingleTarget"
    );
    lk::settle(&mut engine);

    // P1 casts Lightning Bolt (MV 1) at P0; P0 redirects it to P1 and loses 1 life.
    lk::float(&mut engine, P1, &[(ManaColor::Red, 1)]);
    cast_with_floating(&mut engine, P1, index::LIGHTNING_BOLT);
    lk::aim(&mut engine, &[], &[P0]);
    let bolt = on_stack(&engine, index::LIGHTNING_BOLT).expect("Bolt on stack");
    lk::pass_once(&mut engine);

    cast_with_floating(&mut engine, P0, imp_s_mischief());
    lk::aim(&mut engine, &[bolt], &[]);
    pass_until(&mut engine, |e| {
        matches!(e.pending(), Pending::ChooseTargets { .. })
    });
    let Pending::ChooseTargets { player_options, .. } = engine.pending().clone() else {
        panic!("expected retarget prompt, got {:?}", engine.pending());
    };
    assert!(
        !player_options.contains(&P0),
        "retarget excludes the current target (CR 115.7a)"
    );
    assert!(player_options.contains(&P1));
    lk::aim(&mut engine, &[], &[P1]);
    lk::settle(&mut engine);

    assert_eq!(lk::life(&engine, P0), 19, "lost 1 life equal to Bolt's MV");
    assert_eq!(lk::life(&engine, P1), 17, "redirected Bolt dealt 3 to P1");
}
