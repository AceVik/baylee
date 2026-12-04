use super::*;
use baylee_card_testkit::card_tests::{legends_kit as lk, partials_w1b_kit as kit};

#[test]
fn spike_rogue_pays_with_a_plus_one_counter_from_another_creature_you_control() {
    let rogue_card = card_index("90ec956f-b6de-4214-9b5a-895280e542c1");
    let (controller, opponent) = (lk::P0, lk::P1);
    let mut engine = Duel::new(SEED, forest())
        .battlefield(
            0,
            &[
                forest(),
                forest(),
                forest(),
                forest(),
                forest(),
                grizzly_bears(),
                llanowar_elves(),
            ],
        )
        .battlefield(1, &[grizzly_bears()])
        .hand(0, &[rogue_card])
        .start();
    keep_mulligans(&mut engine);
    reach_main_phase(&mut engine, controller);

    let donor = lk::obj(&engine, controller, grizzly_bears());
    let opponent_creature = lk::obj(&engine, opponent, grizzly_bears());
    let land = lk::obj(&engine, controller, forest());
    let wrong_counter = lk::obj(&engine, controller, llanowar_elves());
    let state = engine.dev_state_mut(controller).unwrap();
    for object in [donor, opponent_creature, land] {
        baylee_engine::replacement::put_counters(state, object, CounterKind::P1P1, 1);
    }
    baylee_engine::replacement::put_counters(state, wrong_counter, CounterKind::Charge, 1);
    engine.refresh_offer();

    tap_all_mana(&mut engine, controller);
    cast_from_hand(&mut engine, controller, rogue_card);
    kit::resolve_the_stack(&mut engine, |_, _| None);
    let rogue = lk::obj(&engine, controller, rogue_card);
    let mana_before = lk::pool_total(&engine, controller);
    kit::activate_object(&mut engine, controller, rogue, 1);
    let Pending::ChooseCards {
        player,
        options,
        min: 1,
        max: 1,
        prompt: ChoicePrompt::CostRemoveCounter,
        ..
    } = engine.pending()
    else {
        panic!("expected a choice of one creature for the counter cost");
    };
    assert_eq!(*player, controller);
    assert_eq!(options.len(), 2);
    assert!(options.contains(&rogue) && options.contains(&donor));
    engine
        .apply(
            controller,
            PlayerAction::ChooseObjects {
                objects: vec![donor],
            },
        )
        .unwrap();

    let counter = |e: &Engine<RegistryLookup>, object| {
        e.state()
            .object(object)
            .unwrap()
            .counters
            .get(CounterKind::P1P1)
    };
    assert!(!stack_is_empty(&engine));
    assert_eq!(lk::pool_total(&engine, controller) + 2, mana_before);
    assert_eq!(counter(&engine, donor), 0);
    assert_eq!(counter(&engine, rogue), 2);
    kit::resolve_the_stack(&mut engine, |_, _| None);

    assert_eq!(counter(&engine, rogue), 3);
    assert_eq!(counter(&engine, opponent_creature), 1);
    assert_eq!(counter(&engine, land), 1);
}
