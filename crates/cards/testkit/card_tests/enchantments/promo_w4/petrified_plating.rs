//! Behavioral test for `cards/enchantments/auras/mv_3/petrified_plating.rs`.

#[allow(clippy::wildcard_imports)]
use super::*;

fn petrified_plating() -> CardIndex {
    card_index("8ace3c6b-b2b3-4cd1-9828-dcb9ba5b71ae")
}

#[test]
fn petrified_plating_suspends_for_two_turns_then_casts_free_to_enchant_creature() {
    let p0 = PlayerId::new(0);
    let mut engine = Duel::new(SEED, forest())
        .at_revision(baylee_core::preset::RULES_REVISION)
        .battlefield(0, &[forest(), grizzly_bears()])
        .hand(0, &[petrified_plating()])
        .start();
    keep_mulligans(&mut engine);
    reach_main_phase(&mut engine, p0);

    let bears = on_battlefield(&engine, p0, grizzly_bears()).unwrap();
    let hand_card = in_hand(&engine, p0, petrified_plating()).unwrap();
    tap_all_mana(&mut engine, p0);
    assert!(priority_offer(&engine).suspendable.contains(&hand_card));
    engine
        .apply(p0, PlayerAction::Suspend { card: hand_card })
        .unwrap();

    let exiled_id = in_exile(&engine, p0, petrified_plating()).expect("suspended in exile");
    assert_eq!(counters_on(&engine, exiled_id, CounterKind::Time), 2);
    assert_eq!(pt(&engine, bears), (2, 2));

    // Turn 3 upkeep removes 1 time counter (1 left); Turn 5 upkeep removes the last & casts free.
    pass_until(&mut engine, |e| {
        e.state().turn.number >= 3 && e.state().turn.phase == Phase::FirstMain
    });
    assert_eq!(counters_on(&engine, exiled_id, CounterKind::Time), 1);

    accept_free_cast(&mut engine, p0);
    pass_until(&mut engine, |e| {
        e.state().turn.number >= 5 && matches!(e.pending(), Pending::ChooseTargets { .. })
    });
    engine
        .apply(
            p0,
            PlayerAction::ChooseTargets {
                objects: vec![bears],
                players: vec![],
            },
        )
        .unwrap();
    pass_until(&mut engine, stack_is_empty);

    assert!(on_battlefield(&engine, p0, petrified_plating()).is_some());
    assert_eq!(pt(&engine, bears), (4, 4), "enchanted creature gets +2/+2");
}
