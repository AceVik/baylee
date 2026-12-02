#[allow(clippy::wildcard_imports)]
use super::*;

fn urborg_syphon_mage() -> CardIndex {
    card_index("d6608efe-b014-4b4d-a995-0be5047567c5")
}

#[test]
fn urborg_syphon_mage_drains_two_from_each_other_player() {
    let (p0, p1) = (PlayerId::new(0), PlayerId::new(1));
    let mut engine = Duel::new(SEED, swamp())
        .battlefield(0, &[urborg_syphon_mage(), swamp(), swamp(), swamp()])
        .hand(0, &[plains()])
        .start();
    keep_mulligans(&mut engine);
    reach_main_phase(&mut engine, p0);

    let mage = on_battlefield(&engine, p0, urborg_syphon_mage()).expect("Syphon-Mage out");
    let discard = in_hand(&engine, p0, plains()).expect("Plains in hand");

    tap_all_mana(&mut engine, p0);
    activate(&mut engine, p0, urborg_syphon_mage(), 0);
    engine
        .apply(
            p0,
            PlayerAction::ChooseObjects {
                objects: vec![discard],
            },
        )
        .unwrap();
    pass_until(&mut engine, stack_is_empty);

    assert!(is_tapped(&engine, mage));
    assert!(in_graveyard(&engine, p0, plains()).is_some());
    assert_eq!(engine.state().players[1].life, 18);
    assert_eq!(engine.state().players[0].life, 22);
    let _ = p1;
}
