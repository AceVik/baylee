//! Tests for `Quest for the Gemblades` (`c762361a-0b72-4db5-8b6f-715ca42d5067`).
use super::*;

fn quest_for_the_gemblades() -> CardIndex {
    card_index("c762361a-0b72-4db5-8b6f-715ca42d5067")
}

#[test]
fn quest_for_the_gemblades_puts_four_plus_one_counters_after_combat_damage() {
    let p0 = PlayerId::new(0);
    let p1 = PlayerId::new(1);
    let mut engine = Duel::new(639, forest())
        .battlefield(0, &[quest_for_the_gemblades(), moss_kami()])
        .battlefield(1, &[grizzly_bears()])
        .start();
    keep_mulligans(&mut engine);
    reach_main_phase(&mut engine, p0);

    let quest = on_battlefield(&engine, p0, quest_for_the_gemblades()).unwrap();
    let kami = on_battlefield(&engine, p0, moss_kami()).unwrap();
    let opp_bears = on_battlefield(&engine, p1, grizzly_bears()).unwrap();

    attack_with_all(&mut engine, &[kami], p1);
    engine
        .apply(
            p1,
            PlayerAction::DeclareBlockers {
                blockers: vec![(opp_bears, kami)],
            },
        )
        .unwrap();
    w6_answer_may(&mut engine, p0, true);
    pass_until(&mut engine, stack_is_empty);

    assert_eq!(
        counters_on(&engine, quest, baylee_cards_dsl::counters::QUEST),
        1
    );

    activate(&mut engine, p0, quest_for_the_gemblades(), 0);
    aim_at(&mut engine, p0, kami);
    pass_until(&mut engine, stack_is_empty);

    assert!(in_graveyard(&engine, p0, quest_for_the_gemblades()).is_some());
    assert_eq!(counters_on(&engine, kami, CounterKind::P1P1), 4);
    assert_eq!(pt(&engine, kami), (9, 9));
}
