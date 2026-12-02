#[allow(clippy::wildcard_imports)]
use super::*;

fn augur_of_skulls() -> CardIndex {
    card_index("723398f2-eaf2-4615-9078-418b9f540a33")
}

#[test]
fn augur_of_skulls_regenerates_from_lethal_damage() {
    let (p0, p1) = (PlayerId::new(0), PlayerId::new(1));
    let mut engine = Duel::new(SEED, swamp())
        .battlefield(0, &[augur_of_skulls(), swamp(), swamp()])
        .battlefield(1, &[mountain()])
        .hand(1, &[lightning_bolt()])
        .start();
    keep_mulligans(&mut engine);
    reach_main_phase(&mut engine, p0);

    let augur = on_battlefield(&engine, p0, augur_of_skulls()).expect("Augur out");
    tap_all_mana(&mut engine, p0);
    raise_a_shield(&mut engine, p0, augur, 0);

    engine.apply(p0, PlayerAction::PassPriority).unwrap();
    cast_from_hand(&mut engine, p1, lightning_bolt());
    engine
        .apply(
            p1,
            PlayerAction::ChooseTargets {
                objects: vec![augur],
                players: vec![],
            },
        )
        .unwrap();
    pass_until(&mut engine, stack_is_empty);

    assert!(on_battlefield(&engine, p0, augur_of_skulls()).is_some());
    assert!(is_tapped(&engine, augur));
}

#[test]
fn augur_of_skulls_sacrifices_during_upkeep_for_two_discards() {
    let (p0, p1) = (PlayerId::new(0), PlayerId::new(1));
    let mut engine = Duel::new(SEED, swamp())
        .battlefield(0, &[augur_of_skulls()])
        .hand(1, &[plains(), forest(), island()])
        .start();
    keep_mulligans(&mut engine);
    reach_main_phase(&mut engine, p0);

    let augur = on_battlefield(&engine, p0, augur_of_skulls()).expect("Augur out");
    assert!(
        !priority_offer(&engine)
            .abilities
            .iter()
            .any(|(id, idx)| *id == augur && *idx == 1),
        "sacrifice discard is upkeep-only"
    );

    reach_their_main_phase(&mut engine, p1);
    pass_until(&mut engine, |e| {
        e.state().turn.active == p0
            && e.state().turn.phase == Phase::Beginning
            && e.state().turn.step == baylee_engine::turn::Step::Upkeep
            && matches!(e.pending(), Pending::Priority { .. })
    });
    let hand_before = hand_size(&engine, p1);

    activate(&mut engine, p0, augur_of_skulls(), 1);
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
        matches!(e.pending(), Pending::DiscardChoice { .. })
    });
    let cards: Vec<ObjectId> = engine
        .state()
        .zones
        .list(ZoneLocation::Hand(p1))
        .iter()
        .copied()
        .take(2)
        .collect();
    engine
        .apply(p1, PlayerAction::ChooseObjects { objects: cards })
        .unwrap();
    pass_until(&mut engine, stack_is_empty);

    assert!(in_graveyard(&engine, p0, augur_of_skulls()).is_some());
    assert_eq!(hand_size(&engine, p1), hand_before - 2);
}
