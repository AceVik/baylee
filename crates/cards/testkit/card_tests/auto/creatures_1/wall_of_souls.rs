use super::*;
use baylee_card_testkit::card_tests::legends_kit as lk;
use baylee_core::generated::index::{
    BRAVE_THE_SANDS, GRIZZLY_BEARS, HILL_GIANT, KIORA_BEHEMOTH_BECKONER, RAKALITE,
};
use baylee_engine::turn::Step;

#[test]
fn wall_of_souls_deals_the_combined_unprevented_damage_to_its_own_planeswalker() {
    let souls = card_index("2c85c9ea-c3fd-4981-a65c-4405bd87764e");
    let (p0, p1) = (lk::P0, lk::P1);
    let mut engine = lk::game(
        SEED,
        &[HILL_GIANT, GRIZZLY_BEARS],
        &[souls, BRAVE_THE_SANDS, RAKALITE, KIORA_BEHEMOTH_BECKONER],
        &[],
        &[],
    );
    let giant = lk::obj(&engine, p0, HILL_GIANT);
    let bear = lk::obj(&engine, p0, GRIZZLY_BEARS);
    let wall = lk::obj(&engine, p1, souls);
    let walker = lk::obj(&engine, p1, KIORA_BEHEMOTH_BECKONER);
    assert_eq!(counters_on(&engine, walker, CounterKind::Loyalty), 7);
    lk::attack(&mut engine, &[giant, bear]);
    lk::block(&mut engine, &[(wall, giant), (wall, bear)]);
    lk::to_step(&mut engine, p1, Step::DeclareBlockers);
    lk::float(&mut engine, p1, &[(ManaColor::Colorless, 2)]);
    lk::use_ability(&mut engine, p1, RAKALITE, 0, &[wall], &[]);

    pass_until(&mut engine, |e| {
        matches!(e.pending(), Pending::AllocatePrevention { .. })
    });
    let Pending::AllocatePrevention {
        player,
        choice,
        damage,
        total: 1,
        ..
    } = engine.pending()
    else {
        panic!("one point may be prevented");
    };
    assert_eq!((*player, damage.len()), (p1, 2));
    let part = damage.iter().find(|part| part.source == giant).unwrap();
    engine
        .apply(
            p1,
            PlayerAction::AllocatePrevention {
                choice: *choice,
                allocation: vec![(part.id, 1)],
            },
        )
        .unwrap();

    pass_until(&mut engine, |e| {
        matches!(e.pending(), Pending::ChooseTargets { .. })
    });
    let Pending::ChooseTargets {
        player,
        options,
        player_options,
        ..
    } = engine.pending()
    else {
        panic!("the wall asks where to deal the damage");
    };
    assert_eq!(*player, p1);
    assert_eq!(options, &[walker]);
    assert_eq!(player_options, &[p0]);
    assert_eq!(in_graveyard(&engine, p1, souls), Some(wall));
    aim_at(&mut engine, p1, walker);
    lk::through_combat(&mut engine);

    assert_eq!(counters_on(&engine, walker, CounterKind::Loyalty), 3);
    assert_eq!(lk::life(&engine, p0), 20);
    assert_eq!(lk::life(&engine, p1), 20);
}
