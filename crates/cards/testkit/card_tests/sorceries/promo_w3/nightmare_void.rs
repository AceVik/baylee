//! `cards/sorceries/promo_w3/nightmare_void.rs`, played.

#[allow(clippy::wildcard_imports)] // the parent's vocabulary and helpers
use super::*;
use baylee_card_testkit::card_tests::draw_kit as kit;

// oracle_id = "9a53ef0d-8e29-4128-9cc4-fbdd3e4fdb84"
fn nightmare_void() -> CardIndex {
    card_index("9a53ef0d-8e29-4128-9cc4-fbdd3e4fdb84")
}

/// `Nightmare Void` (`{3}{B}`): target player reveals their hand and discards
/// any card you choose from it (including lands).
#[test]
fn nightmare_void_reveals_hand_and_discards_any_chosen_card() {
    let p0 = PlayerId::new(0);
    let p1 = PlayerId::new(1);
    let mut engine = Duel::new(SEED, swamp())
        .battlefield(0, &[swamp(), swamp(), swamp(), swamp()])
        .hand(0, &[nightmare_void()])
        .hand(1, &[plains(), sol_ring()])
        .start();
    keep_mulligans(&mut engine);
    reach_main_phase(&mut engine, p0);

    let p1_plains = in_hand(&engine, p1, plains()).unwrap();
    let p1_ring = in_hand(&engine, p1, sol_ring()).unwrap();

    cast_from_hand(&mut engine, p0, nightmare_void());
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
    let Pending::ChooseCards {
        player,
        options,
        min,
        max,
        ..
    } = engine.pending().clone()
    else {
        panic!(
            "expected discard selection prompt, got {:?}",
            engine.pending()
        );
    };
    assert_eq!((player, min, max), (p0, 1, 1));
    assert!(
        options.contains(&p1_plains) && options.contains(&p1_ring),
        "any card including lands may be chosen"
    );
    assert!(engine.journal().entries().iter().any(|entry| matches!(
        &entry.event,
        GameEvent::Revealed { player, cards } if *player == p1 && cards.contains(&p1_plains)
    )));

    engine
        .apply(
            p0,
            PlayerAction::ChooseObjects {
                objects: vec![p1_plains],
            },
        )
        .unwrap();
    pass_until(&mut engine, stack_is_empty);

    assert!(in_graveyard(&engine, p1, plains()).is_some());
    assert!(in_hand(&engine, p1, sol_ring()).is_some());
}

/// `Nightmare Void` Dredge 2 (CR 702.52a): when drawing with it in your
/// graveyard, you may mill 2 and return it to hand instead, or decline and draw.
#[test]
fn nightmare_void_dredge_2_mills_two_and_returns_or_declines() {
    for dredge in [true, false] {
        let mut engine = kit::duel(4311, &kit::tome_board(), &[nightmare_void()], &[], &[]);
        hand_to_graveyard(&mut engine, kit::P0, nightmare_void());
        let buried = in_graveyard(&engine, kit::P0, nightmare_void()).unwrap();
        let library = kit::top(&engine, kit::P0, 60);
        tap_all_mana(&mut engine, kit::P0);
        kit::tome_draw(&mut engine);

        let asked = kit::question(&engine);
        assert_eq!(
            (
                asked.player,
                asked.options,
                asked.min,
                asked.max,
                asked.prompt
            ),
            (kit::P0, vec![buried], 0, 1, ChoicePrompt::Dredge)
        );
        if dredge {
            kit::reply(&mut engine, &[buried]);
            kit::run_stack(&mut engine);
            assert_eq!(kit::hand(&engine, kit::P0), vec![buried]);
            assert_eq!(
                kit::sorted(&kit::graveyard(&engine, kit::P0)),
                kit::sorted(&library[..2]),
                "milled top 2 cards"
            );
            assert_eq!(kit::drawn_this_turn(&engine, kit::P0), 0);
        } else {
            kit::reply(&mut engine, &[]);
            kit::run_stack(&mut engine);
            assert_eq!(kit::hand(&engine, kit::P0), vec![library[0]]);
            assert_eq!(kit::graveyard(&engine, kit::P0), vec![buried]);
        }
    }
}
