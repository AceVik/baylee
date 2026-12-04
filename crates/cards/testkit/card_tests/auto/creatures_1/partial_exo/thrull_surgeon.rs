use super::*;
use baylee_card_testkit::card_tests::{legends_kit as lk, partials_w1b_kit as kit};
use baylee_engine::event::GameEvent;

#[test]
fn thrull_surgeon_sacrifices_for_a_private_discard_at_sorcery_speed() {
    let surgeon_card = card_index("ead5a2bf-f48a-43a2-89bb-df3cc587c843");
    let (controller, opponent) = (lk::P0, lk::P1);
    let mut engine = lk::game(
        SEED,
        &[surgeon_card, swamp(), swamp()],
        &[],
        &[],
        &[grizzly_bears(), lightning_bolt()],
    );
    let surgeon = lk::obj(&engine, controller, surgeon_card);
    let bears = in_hand(&engine, opponent, grizzly_bears()).unwrap();
    let bolt = in_hand(&engine, opponent, lightning_bolt()).unwrap();

    reach_their_main_phase(&mut engine, opponent);
    engine.apply(opponent, PlayerAction::PassPriority).unwrap();
    tap_all_mana(&mut engine, controller);
    assert_eq!(lk::pool_total(&engine, controller), 2);
    assert!(kit::offered(&engine, surgeon).is_empty());

    kit::walk_to_next_own_main(&mut engine, controller);
    tap_all_mana(&mut engine, controller);
    kit::activate_object(&mut engine, controller, surgeon, 0);
    match engine.pending() {
        Pending::ChoosePlayer { options, .. } => {
            assert!(options.contains(&controller) && options.contains(&opponent));
            engine
                .apply(controller, PlayerAction::ChoosePlayer(opponent))
                .unwrap();
        }
        Pending::ChooseTargets { player_options, .. } => {
            assert!(player_options.contains(&controller) && player_options.contains(&opponent));
            lk::aim(&mut engine, &[], &[opponent]);
        }
        other => panic!("expected a target player, got {other:?}"),
    }

    assert!(!stack_is_empty(&engine));
    assert_eq!(lk::pool_total(&engine, controller), 0);
    assert!(in_graveyard(&engine, controller, surgeon_card).is_some());
    assert_eq!(in_hand(&engine, opponent, lightning_bolt()), Some(bolt));
    let journal_before = engine.state().journal.entries().len();

    pass_until(&mut engine, |e| {
        matches!(e.pending(), Pending::ChooseCards { .. })
    });
    let Pending::ChooseCards {
        player,
        options,
        min: 1,
        max: 1,
        prompt: ChoicePrompt::LookAtHand,
        ..
    } = engine.pending()
    else {
        panic!("expected a private choice of one card");
    };
    assert_eq!(*player, controller);
    assert!(options.contains(&bears) && options.contains(&bolt));
    engine
        .apply(
            controller,
            PlayerAction::ChooseObjects {
                objects: vec![bolt],
            },
        )
        .unwrap();
    kit::resolve_the_stack(&mut engine, |_, _| None);

    assert!(in_graveyard(&engine, opponent, lightning_bolt()).is_some());
    assert_eq!(in_hand(&engine, opponent, grizzly_bears()), Some(bears));
    assert!(
        !engine.state().journal.entries()[journal_before..]
            .iter()
            .any(|entry| matches!(entry.event, GameEvent::Revealed { .. }))
    );
}
