//! `cards/instants/mv_2/soul_s_grace.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;
use baylee_card_testkit::card_tests::legends_kit as lk;
use baylee_core::generated::index;

const P0: PlayerId = PlayerId::new(0);
const P1: PlayerId = PlayerId::new(1);

// oracle_id = "42946216-59e2-46dc-b770-5e604512f949"
fn soul_s_grace() -> CardIndex {
    card_index("42946216-59e2-46dc-b770-5e604512f949")
}

/// Soul's Grace (`{1}{W}`): gains life equal to target creature's power (6 for
/// Craw Wurm, 0 for Ornithopter).
#[test]
fn soul_s_grace_gains_life_equal_to_target_creatures_power() {
    let mut engine = lk::game(
        SEED,
        &[index::ORNITHOPTER],
        &[index::CRAW_WURM],
        &[soul_s_grace(), soul_s_grace()],
        &[],
    );
    let wurm = lk::obj(&engine, P1, index::CRAW_WURM);
    let thopter = lk::obj(&engine, P0, index::ORNITHOPTER);

    // Targeting 6/4 Craw Wurm gains 6 life (20 -> 26).
    lk::float(&mut engine, P0, &[(ManaColor::White, 2)]);
    lk::cast_at(&mut engine, P0, soul_s_grace(), &[wurm], &[]);
    assert_eq!(lk::life(&engine, P0), 26);

    // Targeting 0/2 Ornithopter gains 0 life (stays 26).
    lk::float(&mut engine, P0, &[(ManaColor::White, 2)]);
    lk::cast_at(&mut engine, P0, soul_s_grace(), &[thopter], &[]);
    assert_eq!(lk::life(&engine, P0), 26);
}
