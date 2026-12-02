//! `cards/sets/1996/src/mir/dazzling_beauty.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;
use baylee_card_testkit::card_tests::legends_kit as lk;
use baylee_core::generated::index;

const P0: PlayerId = PlayerId::new(0);
const P1: PlayerId = PlayerId::new(1);

// oracle_id = "de96ef93-a2e0-409d-9d25-fcb2405039b5"
fn dazzling_beauty() -> CardIndex {
    card_index("de96ef93-a2e0-409d-9d25-fcb2405039b5")
}

/// `Dazzling Beauty` ({2}{W}): cast only during declare blockers, targets an
/// unblocked attacking creature (even an unblockable one), makes it blocked,
/// and draws a card at the beginning of the next turn's upkeep.
#[test]
fn dazzling_beauty_blocks_unblocked_attacker_and_draws_next_upkeep() {
    let mut engine = lk::game(
        SEED,
        &[index::PHANTOM_WARRIOR, index::GRIZZLY_BEARS],
        &[index::OBSIANUS_GOLEM],
        &[],
        &[dazzling_beauty()],
    );
    let warrior = lk::obj(&engine, P0, index::PHANTOM_WARRIOR);
    let bears = lk::obj(&engine, P0, index::GRIZZLY_BEARS);
    let golem = lk::obj(&engine, P1, index::OBSIANUS_GOLEM);

    // Cannot be cast during a main phase.
    lk::pass_once(&mut engine);
    lk::float(&mut engine, P1, &[(ManaColor::White, 3)]);
    assert!(
        !lk::castable(&engine, P1, dazzling_beauty()),
        "restricted to the declare blockers step"
    );

    lk::attack(&mut engine, &[warrior, bears]);
    lk::block(&mut engine, &[(golem, bears)]);

    lk::to_step(&mut engine, P1, Step::DeclareBlockers);
    lk::float(&mut engine, P1, &[(ManaColor::White, 3)]);
    assert!(lk::castable(&engine, P1, dazzling_beauty()));
    cast_with_floating(&mut engine, P1, dazzling_beauty());

    let Pending::ChooseTargets { options, .. } = engine.pending().clone() else {
        panic!("expected target prompt, got {:?}", engine.pending());
    };
    assert_eq!(
        options,
        vec![warrior],
        "only the unblocked attacking creature is a legal target"
    );
    lk::aim(&mut engine, &[warrior], &[]);
    lk::settle(&mut engine);

    lk::through_combat(&mut engine);
    assert_eq!(
        lk::life(&engine, P1),
        20,
        "unblockable attacker became blocked and dealt no combat damage"
    );

    let p1_hand_before = engine.state().zones.list(ZoneLocation::Hand(P1)).len();
    reach_their_main_phase(&mut engine, P1);
    assert_eq!(
        engine.state().zones.list(ZoneLocation::Hand(P1)).len(),
        p1_hand_before + 2,
        "delayed upkeep draw plus normal draw step yields two cards"
    );
}
