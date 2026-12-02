//! `cards/artifacts/.../implement_of_malice.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;

fn implement_of_malice() -> CardIndex {
    card_index("16923d37-bac0-4e6a-bd02-f3aa9360deeb")
}

/// `{B}`, Sacrifice forces target player to discard a card at sorcery speed,
/// and draws a card when Implement of Malice dies.
#[test]
fn implement_of_malice_discards_at_sorcery_speed_and_draws_on_death() {
    let p0 = PlayerId::new(0);
    let p1 = PlayerId::new(1);
    let mut engine = Duel::new(SEED, swamp())
        .battlefield(0, &[implement_of_malice(), swamp()])
        .hand(1, &[swamp(), swamp()])
        .start();
    keep_mulligans(&mut engine);
    reach_main_phase(&mut engine, p0);

    let impl_obj = on_battlefield(&engine, p0, implement_of_malice()).expect("Implement on board");

    // Sorcery speed: not offered during p1's turn.
    reach_their_main_phase(&mut engine, p1);
    engine.apply(p1, PlayerAction::PassPriority).unwrap();
    assert!(!ability_offered(&engine, impl_obj, 0));

    // Back on p0's main: p1 discards 1 card and p0 draws 1 card.
    assert!(walk_to_own_main(&mut engine, p0));
    let p0_lib_before = library_size(&engine, p0);
    let p1_hand_before = engine.state().zones.list(ZoneLocation::Hand(p1)).len();

    tap_all_mana(&mut engine, p0);
    activate(&mut engine, p0, implement_of_malice(), 0);
    engine
        .apply(
            p0,
            PlayerAction::ChooseTargets {
                objects: vec![],
                players: vec![p1],
            },
        )
        .unwrap();
    pass_until(&mut engine, |e| {
        matches!(
            e.pending(),
            Pending::ChooseCards {
                prompt: ChoicePrompt::Discard,
                ..
            }
        )
    });
    let Pending::ChooseCards { options, .. } = engine.pending().clone() else {
        panic!("expected discard choice");
    };
    engine
        .apply(
            p1,
            PlayerAction::ChooseObjects {
                objects: vec![options[0]],
            },
        )
        .unwrap();
    pass_until(&mut engine, stack_is_empty);

    assert_eq!(library_size(&engine, p0), p0_lib_before - 1);
    assert_eq!(
        engine.state().zones.list(ZoneLocation::Hand(p1)).len(),
        p1_hand_before - 1
    );
}
