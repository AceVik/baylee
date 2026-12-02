//! `cards/instants/mv_4/ricochet_trap.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;
use baylee_card_testkit::card_tests::legends_kit as lk;
use baylee_core::generated::index;

const P0: PlayerId = PlayerId::new(0);
const P1: PlayerId = PlayerId::new(1);

// oracle_id = "15df3467-c67e-4ae2-9e6f-ffb6ad288a5a"
fn ricochet_trap() -> CardIndex {
    card_index("15df3467-c67e-4ae2-9e6f-ffb6ad288a5a")
}

/// Ricochet Trap (`{3}{R}`, Trap `{R}`): uncastable for `{R}` before an
/// opponent casts a blue spell this turn; once they cast one, casts for `{R}`
/// and redirects a single-target spell.
#[test]
fn ricochet_trap_unlocks_red_trap_cost_after_opponents_blue_spell() {
    let mut engine = lk::game(
        SEED,
        &[],
        &[],
        &[ricochet_trap()],
        &[index::SHOCK, index::ZEPHYR_SPRITE, index::LIGHTNING_BOLT],
    );
    reach_their_main_phase(&mut engine, P1);

    // Before P1 casts any blue spell, {R} alone cannot cast Ricochet Trap.
    lk::float(&mut engine, P1, &[(ManaColor::Red, 1)]);
    cast_with_floating(&mut engine, P1, index::SHOCK);
    lk::aim(&mut engine, &[], &[P0]);
    lk::pass_once(&mut engine);

    lk::float(&mut engine, P0, &[(ManaColor::Red, 1)]);
    assert!(
        !lk::castable(&engine, P0, ricochet_trap()),
        "trap cost requires an opponent to have cast a blue spell this turn"
    );
    lk::settle(&mut engine);
    assert_eq!(lk::life(&engine, P0), 18);

    // P1 casts blue Zephyr Sprite, unlocking Ricochet Trap's {R} cost.
    lk::float(&mut engine, P1, &[(ManaColor::Blue, 1)]);
    cast_with_floating(&mut engine, P1, index::ZEPHYR_SPRITE);
    lk::settle(&mut engine);

    // P1 casts Lightning Bolt at P0; P0 pays {R} to redirect it onto P1.
    lk::float(&mut engine, P1, &[(ManaColor::Red, 1)]);
    cast_with_floating(&mut engine, P1, index::LIGHTNING_BOLT);
    lk::aim(&mut engine, &[], &[P0]);
    let bolt = on_stack(&engine, index::LIGHTNING_BOLT).expect("Bolt on stack");
    lk::pass_once(&mut engine);

    assert!(lk::castable(&engine, P0, ricochet_trap()));
    cast_with_floating(&mut engine, P0, ricochet_trap());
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
    lk::aim(&mut engine, &[bolt], &[]);
    pass_until(&mut engine, |e| {
        matches!(e.pending(), Pending::ChooseTargets { .. })
    });
    lk::aim(&mut engine, &[], &[P1]);
    lk::settle(&mut engine);

    assert_eq!(lk::life(&engine, P0), 18);
    assert_eq!(lk::life(&engine, P1), 17, "redirected Bolt hit P1");
}
