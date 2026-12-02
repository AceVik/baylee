#[allow(clippy::wildcard_imports)]
use super::*;

fn scrabbling_claws() -> CardIndex {
    card_index("4538ec2c-867e-412b-b6e3-a57f8e29ba84")
}

#[test]
fn scrabbling_claws_opponent_chooses_exile_then_sacrifices_to_exile_and_draw() {
    let p0 = PlayerId::new(0);
    let p1 = PlayerId::new(1);
    let mut engine = Duel::new(SEED, forest())
        .battlefield(0, &[scrabbling_claws(), forest()])
        .hand(1, &[plains(), mountain()])
        .start();
    keep_mulligans(&mut engine);
    reach_main_phase(&mut engine, p0);

    let p1_plains = hand_to_graveyard(&mut engine, p1, plains());
    let p1_mountain = hand_to_graveyard(&mut engine, p1, mountain());

    // Ability 0: {T}: Target player exiles a card from their graveyard (target player chooses).
    activate(&mut engine, p0, scrabbling_claws(), 0);
    engine
        .apply(
            p0,
            PlayerAction::ChooseTargets {
                objects: vec![],
                players: vec![p1],
            },
        )
        .unwrap();
    let choice = pass_to_card_choice(&mut engine);
    let Pending::ChooseCards {
        player,
        min,
        max,
        options,
        ..
    } = choice
    else {
        unreachable!();
    };
    assert_eq!(player, p1, "targeted player chooses which card to exile");
    assert_eq!((min, max), (1, 1));
    assert_eq!(options.len(), 2);

    engine
        .apply(
            p1,
            PlayerAction::ChooseObjects {
                objects: vec![p1_plains],
            },
        )
        .unwrap();
    pass_until(&mut engine, stack_is_empty);

    assert!(
        engine
            .state()
            .zones
            .list(ZoneLocation::Exile(p1))
            .contains(&p1_plains)
    );
    assert!(in_graveyard(&engine, p1, mountain()).is_some());

    // Ability 1: {1}, Sacrifice: Exile target card from a graveyard and draw a card.
    assert!(walk_to_own_main(&mut engine, p0));
    let hand_before = engine.state().zones.list(ZoneLocation::Hand(p0)).len();
    tap_all_mana(&mut engine, p0);
    activate(&mut engine, p0, scrabbling_claws(), 1);
    let _ = aim_at(&mut engine, p0, p1_mountain);
    assert!(in_graveyard(&engine, p0, scrabbling_claws()).is_some());
    pass_until(&mut engine, stack_is_empty);

    assert!(
        engine
            .state()
            .zones
            .list(ZoneLocation::Exile(p1))
            .contains(&p1_mountain)
    );
    assert_eq!(
        engine.state().zones.list(ZoneLocation::Hand(p0)).len(),
        hand_before + 1
    );
}
