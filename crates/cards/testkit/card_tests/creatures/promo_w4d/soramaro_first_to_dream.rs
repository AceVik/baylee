#[allow(clippy::wildcard_imports)]
use super::*;

fn soramaro_first_to_dream() -> CardIndex {
    card_index("b11f96a0-5f70-45d6-90cc-2edbead3672e")
}

#[test]
fn soramaro_pt_tracks_hand_and_bouncing_a_land_draws_a_card() {
    let p0 = PlayerId::new(0);
    let mut engine = Duel::new(SEED, island())
        .battlefield(
            0,
            &[
                soramaro_first_to_dream(),
                island(),
                island(),
                island(),
                island(),
            ],
        )
        .hand(0, &[plains(), plains()])
        .start();
    keep_mulligans(&mut engine);
    reach_main_phase(&mut engine, p0);

    let sora = on_battlefield(&engine, p0, soramaro_first_to_dream()).expect("Soramaro out");
    let land = on_battlefield(&engine, p0, island()).expect("Island out");
    assert!(keywords(&engine, sora).contains(KeywordSet::FLYING));
    assert_eq!(hand_size(&engine, p0), 2);
    assert_eq!(pt(&engine, sora), (2, 2));

    tap_all_mana(&mut engine, p0);
    activate(&mut engine, p0, soramaro_first_to_dream(), 1);
    let Pending::ChooseCards {
        player, options, ..
    } = engine.pending().clone()
    else {
        panic!("expected ChooseCards for ReturnToHand cost");
    };
    assert_eq!(player, p0);
    assert!(options.contains(&land));
    engine
        .apply(
            p0,
            PlayerAction::ChooseObjects {
                objects: vec![land],
            },
        )
        .unwrap();
    pass_until(&mut engine, stack_is_empty);

    assert_eq!(hand_size(&engine, p0), 4);
    assert_eq!(pt(&engine, sora), (4, 4));
    assert!(in_hand(&engine, p0, island()).is_some());
}
