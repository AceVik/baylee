#[allow(clippy::wildcard_imports)]
use super::*;

fn phyrexian_grimoire() -> CardIndex {
    card_index("090052a8-9e5b-4024-881f-5f8b65db7aa7")
}

#[test]
fn phyrexian_grimoire_offers_top_two_graveyard_cards_to_opponent() {
    let p0 = PlayerId::new(0);
    let p1 = PlayerId::new(1);
    let mut engine = Duel::new(SEED, forest())
        .battlefield(
            0,
            &[phyrexian_grimoire(), forest(), forest(), forest(), forest()],
        )
        .hand(0, &[plains(), mountain(), lightning_bolt()])
        .start();
    keep_mulligans(&mut engine);
    reach_main_phase(&mut engine, p0);

    // Put Plains first (bottom), then Mountain, then Lightning Bolt (top of graveyard).
    let bottom = hand_to_graveyard(&mut engine, p0, plains());
    let second = hand_to_graveyard(&mut engine, p0, mountain());
    let top = hand_to_graveyard(&mut engine, p0, lightning_bolt());

    tap_all_mana(&mut engine, p0);
    activate(&mut engine, p0, phyrexian_grimoire(), 0);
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
    assert_eq!(player, p1, "target opponent chooses which card to exile");
    assert_eq!((min, max), (1, 1));
    assert_eq!(options.len(), 2);
    assert!(options.contains(&top));
    assert!(options.contains(&second));
    assert!(!options.contains(&bottom));

    engine
        .apply(p1, PlayerAction::ChooseObjects { objects: vec![top] })
        .unwrap();
    pass_until(&mut engine, stack_is_empty);

    assert!(
        engine
            .state()
            .zones
            .list(ZoneLocation::Exile(p0))
            .contains(&top)
    );
    assert!(in_hand(&engine, p0, mountain()).is_some());
    assert!(in_graveyard(&engine, p0, plains()).is_some());
}

#[test]
fn phyrexian_grimoire_with_one_card_in_graveyard_exiles_it() {
    let p0 = PlayerId::new(0);
    let p1 = PlayerId::new(1);
    let mut engine = Duel::new(SEED, forest())
        .battlefield(
            0,
            &[phyrexian_grimoire(), forest(), forest(), forest(), forest()],
        )
        .hand(0, &[plains()])
        .start();
    keep_mulligans(&mut engine);
    reach_main_phase(&mut engine, p0);

    let only = hand_to_graveyard(&mut engine, p0, plains());
    tap_all_mana(&mut engine, p0);
    activate(&mut engine, p0, phyrexian_grimoire(), 0);
    engine
        .apply(
            p0,
            PlayerAction::ChooseTargets {
                objects: vec![],
                players: vec![p1],
            },
        )
        .unwrap();
    pass_until(&mut engine, stack_is_empty);

    assert!(
        engine
            .state()
            .zones
            .list(ZoneLocation::Exile(p0))
            .contains(&only)
    );
    assert!(engine.state().zones.list(ZoneLocation::Hand(p0)).is_empty());
}
