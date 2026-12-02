//! Tests for `Cream of the Crop` (`b61a87e3-dc98-4db9-abed-b47b677d81ab`).
use super::*;

fn cream_of_the_crop() -> CardIndex {
    card_index("b61a87e3-dc98-4db9-abed-b47b677d81ab")
}

#[test]
fn cream_of_the_crop_looks_at_power_cards_and_puts_chosen_on_top() {
    let p0 = PlayerId::new(0);
    let mut engine = Duel::new(514, forest())
        .battlefield(0, &[cream_of_the_crop(), island(), island(), island()])
        .hand(0, &[coral_commando(), shock(), grizzly_bears(), mountain()])
        .start();
    keep_mulligans(&mut engine);
    reach_main_phase(&mut engine, p0);

    let chosen_card = hand_to_library_top(&mut engine, p0, shock());
    let _mid = hand_to_library_top(&mut engine, p0, grizzly_bears());
    let _top = hand_to_library_top(&mut engine, p0, mountain());
    let lib_before = library_size(&engine, p0);

    cast_from_hand(&mut engine, p0, coral_commando());
    w5_answer_may(&mut engine, p0, true);

    let Pending::ChooseCards {
        player,
        options,
        min,
        max,
        prompt,
        ..
    } = engine.pending().clone()
    else {
        let pending = engine.pending().clone();
        panic!("expected PutBackOnTop prompt, got {pending:?}");
    };
    assert_eq!(player, p0);
    assert_eq!(prompt, ChoicePrompt::PutBackOnTop);
    assert_eq!((min, max), (1, 1));
    assert_eq!(options.len(), 3);
    assert!(options.contains(&chosen_card));

    engine
        .apply(
            p0,
            PlayerAction::ChooseObjects {
                objects: vec![chosen_card],
            },
        )
        .unwrap();
    pass_until(&mut engine, stack_is_empty);

    assert_eq!(library_size(&engine, p0), lib_before);
    assert_eq!(
        engine.state().zones.list(ZoneLocation::Library(p0)).last(),
        Some(&chosen_card)
    );
}
