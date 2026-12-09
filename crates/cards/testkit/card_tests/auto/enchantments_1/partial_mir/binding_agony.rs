use super::*;
use baylee_card_testkit::card_tests::legends_kit as lk;
use baylee_core::generated::index::{BASALT_GOLEM, RAY_OF_COMMAND};

#[test]
fn binding_agony_uses_the_enchanted_creatures_controller_when_the_trigger_resolves() {
    let agony = card_index("dcd41ed1-4a12-416b-8ba0-51a9c0927ddb");
    let mut engine = lk::game_now(
        SEED,
        &[
            swamp(),
            swamp(),
            mountain(),
            island(),
            island(),
            island(),
            island(),
        ],
        &[BASALT_GOLEM],
        &[agony, lightning_bolt(), RAY_OF_COMMAND],
        &[],
    );
    let golem = lk::obj(&engine, lk::P1, BASALT_GOLEM);
    tap_all_mana(&mut engine, lk::P0);
    lk::cast_at(&mut engine, lk::P0, agony, &[golem], &[]);
    cast_with_floating(&mut engine, lk::P0, lightning_bolt());
    aim_at(&mut engine, lk::P0, golem);
    pass_until(&mut engine, |e| {
        lk::damage_on(e, golem) == 3
            && matches!(e.pending(), Pending::Priority { player, .. } if *player == lk::P0)
    });
    assert!(!stack_is_empty(&engine));
    lk::cast_at(&mut engine, lk::P0, RAY_OF_COMMAND, &[golem], &[]);
    assert_eq!(engine.state().object(golem).unwrap().controller, lk::P0);
    assert_eq!(lk::life(&engine, lk::P0), 17);
    assert_eq!(lk::life(&engine, lk::P1), 20);
}
