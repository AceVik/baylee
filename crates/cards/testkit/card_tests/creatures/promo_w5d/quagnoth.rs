#[allow(clippy::wildcard_imports)]
use super::*;

fn quagnoth() -> CardIndex {
    card_index("9250eb9e-690f-4563-8132-d737f6d22883")
}

fn augur_of_skulls() -> CardIndex {
    card_index("723398f2-eaf2-4615-9078-418b9f540a33")
}

#[test]
fn quagnoth_has_split_second_on_stack_and_shroud_on_battlefield() {
    let (p0, p1) = (PlayerId::new(0), PlayerId::new(1));
    let mut engine = Duel::new(SEED, forest())
        .battlefield(
            0,
            &[
                forest(),
                forest(),
                forest(),
                forest(),
                forest(),
                forest(),
                grizzly_bears(),
            ],
        )
        .battlefield(1, &[prodigal_sorcerer(), mountain()])
        .hand(0, &[quagnoth()])
        .hand(1, &[lightning_bolt()])
        .start();
    keep_mulligans(&mut engine);
    reach_main_phase(&mut engine, p0);

    let bear = on_battlefield(&engine, p0, grizzly_bears()).expect("Bear out");
    let prodigal = on_battlefield(&engine, p1, prodigal_sorcerer()).expect("Prodigal out");

    cast_from_hand(&mut engine, p0, quagnoth());
    engine.apply(p0, PlayerAction::PassPriority).unwrap();

    tap_all_mana(&mut engine, p1);
    let offer = priority_offer(&engine);
    assert!(offer.castable.is_empty());
    assert!(!offer.abilities.iter().any(|(id, _)| *id == prodigal));

    pass_until(&mut engine, stack_is_empty);
    let quag = on_battlefield(&engine, p0, quagnoth()).expect("Quagnoth resolved");
    assert!(keywords(&engine, quag).contains(KeywordSet::SHROUD));

    engine.apply(p0, PlayerAction::PassPriority).unwrap();
    cast_with_floating(&mut engine, p1, lightning_bolt());
    let Pending::ChooseTargets { options, .. } = engine.pending().clone() else {
        panic!("expected Bolt ChooseTargets");
    };
    assert!(!options.contains(&quag) && options.contains(&bear));
}

#[test]
fn quagnoth_returns_to_hand_when_discarded_by_opponent_ability() {
    let (p0, p1) = (PlayerId::new(0), PlayerId::new(1));
    let mut engine = Duel::new(SEED, forest())
        .battlefield(1, &[augur_of_skulls()])
        .hand(0, &[quagnoth(), plains(), forest()])
        .start();
    keep_mulligans(&mut engine);
    reach_main_phase(&mut engine, p0);

    pass_until(&mut engine, |e| {
        e.state().turn.active == p1
            && e.state().turn.phase == Phase::Beginning
            && e.state().turn.step == baylee_engine::turn::Step::Upkeep
            && matches!(e.pending(), Pending::Priority { .. })
    });

    activate(&mut engine, p1, augur_of_skulls(), 1);
    engine
        .apply(
            p1,
            PlayerAction::ChooseTargets {
                objects: vec![],
                players: vec![p0],
            },
        )
        .unwrap();
    pass_until(&mut engine, |e| {
        matches!(e.pending(), Pending::DiscardChoice { .. })
    });
    let card = in_hand(&engine, p0, quagnoth()).expect("Quagnoth in hand");
    let extra = in_hand(&engine, p0, plains()).expect("Plains in hand");
    engine
        .apply(
            p0,
            PlayerAction::ChooseObjects {
                objects: vec![card, extra],
            },
        )
        .unwrap();
    pass_until(&mut engine, stack_is_empty);

    assert!(in_hand(&engine, p0, quagnoth()).is_some());
    assert!(in_graveyard(&engine, p0, quagnoth()).is_none());
    assert!(in_graveyard(&engine, p0, plains()).is_some());
}
