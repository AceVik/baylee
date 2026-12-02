//! Behavioral tests for Merrow Bonegnawer.

#[allow(clippy::wildcard_imports)]
use super::*;

fn merrow_bonegnawer() -> CardIndex {
    card_index("dad36dc0-39aa-46f9-819b-cad7a578c037")
}

#[test]
fn merrow_bonegnawer_exiles_graveyard_card_and_untaps_on_black_spell() {
    let p0 = PlayerId::new(0);
    let p1 = PlayerId::new(1);
    let mut engine = Duel::new(SEED, swamp())
        .battlefield(0, &[merrow_bonegnawer(), swamp()])
        .hand(0, &[dark_ritual()])
        .hand(1, &[mountain(), plains()])
        .start();
    keep_mulligans(&mut engine);
    reach_main_phase(&mut engine, p0);

    let mtn_gy = hand_to_graveyard(&mut engine, p1, mountain());
    let pln_gy = hand_to_graveyard(&mut engine, p1, plains());

    let gnawer = on_battlefield(&engine, p0, merrow_bonegnawer()).expect("gnawer on board");
    activate(&mut engine, p0, merrow_bonegnawer(), 0);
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
        matches!(e.pending(), Pending::ChooseCards { .. })
    });
    let Pending::ChooseCards { player, .. } = engine.pending().clone() else {
        panic!("expected exile choice");
    };
    assert_eq!(player, p1);
    engine
        .apply(
            p1,
            PlayerAction::ChooseObjects {
                objects: vec![mtn_gy],
            },
        )
        .unwrap();
    pass_until(&mut engine, stack_is_empty);

    assert!(is_tapped(&engine, gnawer));
    assert!(in_graveyard(&engine, p1, mountain()).is_none());

    // Casting a black spell (Dark Ritual) untaps Merrow Bonegnawer so it can tap again.
    cast_from_hand(&mut engine, p0, dark_ritual());
    pass_until(&mut engine, stack_is_empty);
    assert!(!is_tapped(&engine, gnawer));

    activate(&mut engine, p0, merrow_bonegnawer(), 0);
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
        matches!(e.pending(), Pending::ChooseCards { .. })
    });
    engine
        .apply(
            p1,
            PlayerAction::ChooseObjects {
                objects: vec![pln_gy],
            },
        )
        .unwrap();
    pass_until(&mut engine, stack_is_empty);
    assert!(in_graveyard(&engine, p1, plains()).is_none());
}
