use super::*;
use baylee_card_testkit::card_tests::{legends_kit as lk, partials_w1b_kit as kit};
use baylee_core::generated::index;

#[test]
fn pit_spawn_exiles_a_creature_it_deals_noncombat_damage_to() {
    let spawn_card = card_index("f536acf3-ff8e-48da-8509-00e7ce4a1678");
    let (controller, opponent) = (lk::P0, lk::P1);
    let mut engine = Duel::new(SEED, swamp())
        .battlefield(
            0,
            &[
                spawn_card,
                swamp(),
                swamp(),
                forest(),
                forest(),
                grizzly_bears(),
            ],
        )
        .battlefield(1, &[index::WALL_OF_STONE, wild_elephant()])
        .hand(0, &[index::PREY_UPON; 2])
        .start();
    keep_mulligans(&mut engine);

    pass_until(&mut engine, |e| !stack_is_empty(e));
    tap_all_mana_but(&mut engine, controller, Some(forest()));
    pass_until(&mut engine, |e| {
        matches!(e.pending(), Pending::YesNo { .. })
    });
    lk::yes_no(&mut engine, true);
    reach_main_phase(&mut engine, controller);

    let spawn = lk::obj(&engine, controller, spawn_card);
    let wall = lk::obj(&engine, opponent, index::WALL_OF_STONE);
    let bears = lk::obj(&engine, controller, grizzly_bears());
    let elephant = lk::obj(&engine, opponent, wild_elephant());
    tap_all_mana(&mut engine, controller);

    cast_from_hand(&mut engine, controller, index::PREY_UPON);
    aim_at(&mut engine, controller, bears);
    aim_at(&mut engine, controller, elephant);
    kit::resolve_the_stack(&mut engine, |_, _| None);
    assert_eq!(lk::damage_on(&engine, elephant), 2);

    cast_from_hand(&mut engine, controller, index::PREY_UPON);
    aim_at(&mut engine, controller, spawn);
    aim_at(&mut engine, controller, wall);
    kit::resolve_the_stack(&mut engine, |_, _| None);

    assert_eq!(engine.state().object(wall).unwrap().zone, Zone::Exile);
    assert_eq!(
        on_battlefield(&engine, opponent, wild_elephant()),
        Some(elephant)
    );
    assert_eq!(on_battlefield(&engine, controller, spawn_card), Some(spawn));
}
