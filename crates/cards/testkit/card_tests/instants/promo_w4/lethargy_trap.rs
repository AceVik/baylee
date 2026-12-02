//! `cards/instants/mv_4/lethargy_trap.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;
use baylee_card_testkit::card_tests::legends_kit as lk;
use baylee_core::generated::index;

const P0: PlayerId = PlayerId::new(0);
const P1: PlayerId = PlayerId::new(1);

// oracle_id = "7356319d-1485-426b-80a7-9700d6684ac9"
fn lethargy_trap() -> CardIndex {
    card_index("7356319d-1485-426b-80a7-9700d6684ac9")
}

/// Lethargy Trap (`{3}{U}`, Trap `{U}`): uncastable for `{U}` with fewer than
/// three attackers; with three attackers it casts for `{U}` and gives only
/// attacking creatures -3/-0 until end of turn.
#[test]
fn lethargy_trap_pays_trap_cost_with_three_attackers_and_shrinks_attackers() {
    let mut engine = lk::game(
        SEED,
        &[],
        &[
            index::CRAW_WURM,
            index::SERRA_ANGEL,
            index::HILL_GIANT,
            index::OBSIANUS_GOLEM,
        ],
        &[lethargy_trap()],
        &[],
    );
    let wurm = lk::obj(&engine, P1, index::CRAW_WURM);
    let angel = lk::obj(&engine, P1, index::SERRA_ANGEL);
    let giant = lk::obj(&engine, P1, index::HILL_GIANT);
    let golem = lk::obj(&engine, P1, index::OBSIANUS_GOLEM);

    // Outside combat (0 attackers), {U} alone cannot cast Lethargy Trap.
    lk::float(&mut engine, P0, &[(ManaColor::Blue, 1)]);
    assert!(
        !lk::castable(&engine, P0, lethargy_trap()),
        "trap cost requires at least 3 attacking creatures"
    );

    // P1 attacks with 3 creatures (leaving Obsianus Golem back).
    reach_their_main_phase(&mut engine, P1);
    let _ = lk::attack(&mut engine, &[wurm, angel, giant]);
    lk::block(&mut engine, &[]);
    lk::to_step(&mut engine, P0, Step::DeclareBlockers);

    // Now {U} alone casts Lethargy Trap via its alternative Trap cost!
    lk::float(&mut engine, P0, &[(ManaColor::Blue, 1)]);
    assert!(lk::castable(&engine, P0, lethargy_trap()));
    cast_with_floating(&mut engine, P0, lethargy_trap());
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
    lk::settle(&mut engine);

    assert_eq!(pt(&engine, wurm), (3, 4));
    assert_eq!(pt(&engine, angel), (1, 4));
    assert_eq!(pt(&engine, giant), (0, 3));
    assert_eq!(pt(&engine, golem), (4, 6), "non-attacking Golem unaffected");

    // Combat damage dealt to P0 is reduced from 13 to 3 + 1 + 0 = 4 (20 -> 16).
    lk::through_combat(&mut engine);
    assert_eq!(lk::life(&engine, P0), 16);
}
