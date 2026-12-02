//! Tests for `Quest for Pure Flame` (`71220cc2-5f3d-4c97-ae66-05b1b79adef1`).
use super::*;

fn quest_for_pure_flame() -> CardIndex {
    card_index("71220cc2-5f3d-4c97-ae66-05b1b79adef1")
}

#[test]
fn quest_for_pure_flame_doubles_your_damage_after_four_counters() {
    let p0 = PlayerId::new(0);
    let p1 = PlayerId::new(1);
    let mut engine = Duel::new(638, mountain())
        .battlefield(
            0,
            &[
                quest_for_pure_flame(),
                mountain(),
                mountain(),
                prodigal_sorcerer(),
                llanowar_elves(),
                grizzly_bears(),
            ],
        )
        .hand(0, &[shock(), shock()])
        .start();
    keep_mulligans(&mut engine);
    reach_main_phase(&mut engine, p0);

    let quest = on_battlefield(&engine, p0, quest_for_pure_flame()).unwrap();
    let elves = on_battlefield(&engine, p0, llanowar_elves()).unwrap();
    let bears = on_battlefield(&engine, p0, grizzly_bears()).unwrap();

    tap_all_mana(&mut engine, p0);
    cast_with_floating(&mut engine, p0, shock());
    w6_aim_player(&mut engine, p0, p1);
    w6_answer_may(&mut engine, p0, true);
    pass_until(&mut engine, stack_is_empty);

    activate(&mut engine, p0, prodigal_sorcerer(), 0);
    w6_aim_player(&mut engine, p0, p1);
    w6_answer_may(&mut engine, p0, true);
    pass_until(&mut engine, stack_is_empty);

    attack_with_all(&mut engine, &[elves, bears], p1);
    engine
        .apply(p1, PlayerAction::DeclareBlockers { blockers: vec![] })
        .unwrap();
    w6_answer_may(&mut engine, p0, true);
    w6_answer_may(&mut engine, p0, true);
    pass_until(&mut engine, stack_is_empty);
    assert_eq!(counters_on(&engine, quest, CounterKind::Quest), 4);
    assert_eq!(life_of(&engine, p1), 14);

    // Activate Quest during postcombat main -> next Shock deals 4 damage!
    activate(&mut engine, p0, quest_for_pure_flame(), 1);
    pass_until(&mut engine, stack_is_empty);
    cast_with_floating(&mut engine, p0, shock());
    w6_aim_player(&mut engine, p0, p1);
    pass_until(&mut engine, stack_is_empty);

    assert!(in_graveyard(&engine, p0, quest_for_pure_flame()).is_some());
    assert_eq!(life_of(&engine, p1), 10);
}
