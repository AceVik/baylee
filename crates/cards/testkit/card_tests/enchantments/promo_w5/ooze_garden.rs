//! Tests for `Ooze Garden` (`ed1e065d-93b8-4017-9e12-427443548fc5`).
use super::*;
use baylee_core::generated::subtypes;

fn ooze_garden() -> CardIndex {
    card_index("ed1e065d-93b8-4017-9e12-427443548fc5")
}

#[test]
fn ooze_garden_creates_sized_ooze_and_respects_non_ooze_and_sorcery_timing() {
    let p0 = PlayerId::new(0);
    let p1 = PlayerId::new(1);
    let mut engine = Duel::new(537, forest())
        .battlefield(
            0,
            &[
                ooze_garden(),
                forest(),
                forest(),
                forest(),
                forest(),
                coral_commando(),
            ],
        )
        .start();
    keep_mulligans(&mut engine);
    reach_main_phase(&mut engine, p0);

    let garden = on_battlefield(&engine, p0, ooze_garden()).unwrap();
    let commando = on_battlefield(&engine, p0, coral_commando()).unwrap();

    tap_all_mana(&mut engine, p0);
    activate(&mut engine, p0, ooze_garden(), 0);
    engine
        .apply(
            p0,
            PlayerAction::ChooseObjects {
                objects: vec![commando],
            },
        )
        .unwrap();
    pass_until(&mut engine, stack_is_empty);

    assert!(in_graveyard(&engine, p0, coral_commando()).is_some());
    let oozes = w5_tokens(&engine, p0, subtypes::creature::OOZE);
    assert_eq!(oozes.len(), 1);
    assert_eq!(pt(&engine, oozes[0]), (3, 3));

    // Only an Ooze token remains -> Ooze Garden cannot be activated.
    let Pending::Priority { legal, .. } = engine.pending() else {
        panic!("expected priority")
    };
    assert!(!legal.abilities.iter().any(|(id, _)| *id == garden));

    // Also cannot activate on opponent's turn even after passing.
    reach_their_main_phase(&mut engine, p1);
    engine.apply(p1, PlayerAction::PassPriority).unwrap();
    let Pending::Priority { player, legal } = engine.pending() else {
        panic!("expected p0 priority")
    };
    assert_eq!(*player, p0);
    assert!(!legal.abilities.iter().any(|(id, _)| *id == garden));
}
