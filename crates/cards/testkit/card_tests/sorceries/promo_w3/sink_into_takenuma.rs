//! `cards/sorceries/promo_w3/sink_into_takenuma.rs`, played.

#[allow(clippy::wildcard_imports)] // the parent's vocabulary and helpers
use super::*;
use baylee_core::generated::subtypes;

// oracle_id = "b1d43244-38b3-498d-8522-9b4011998a66"
fn sink_into_takenuma() -> CardIndex {
    card_index("b1d43244-38b3-498d-8522-9b4011998a66")
}

/// `Sink into Takenuma` (`{3}{B}`, Sorcery — Arcane): Sweep lets you bounce any
/// number of Swamps you control (ignoring non-Swamps and opponent's Swamps),
/// and target player discards that many cards (or 0 if none are bounced).
#[test]
fn sink_into_takenuma_sweeps_controlled_swamps_and_forces_matching_discard() {
    let p0 = PlayerId::new(0);
    let p1 = PlayerId::new(1);

    // Case 1: bounce 2 of 4 Swamps -> P1 discards 2 of 3 cards.
    let mut engine = Duel::new(SEED, swamp())
        .battlefield(0, &[swamp(), swamp(), swamp(), swamp(), forest()])
        .battlefield(1, &[swamp()])
        .hand(0, &[sink_into_takenuma()])
        .hand(1, &[plains(), island(), mountain()])
        .start();
    keep_mulligans(&mut engine);
    reach_main_phase(&mut engine, p0);

    let spell_id = in_hand(&engine, p0, sink_into_takenuma()).unwrap();
    assert!(
        engine
            .state()
            .object(spell_id)
            .unwrap()
            .characteristics()
            .subtypes
            .contains(subtypes::spell::ARCANE),
        "Sink into Takenuma has the Arcane subtype"
    );

    let p0_swamps = all_on_battlefield(&engine, p0, swamp());
    let p0_forest = on_battlefield(&engine, p0, forest()).unwrap();
    let p1_swamp = on_battlefield(&engine, p1, swamp()).unwrap();
    let p1_plains = in_hand(&engine, p1, plains()).unwrap();

    cast_from_hand(&mut engine, p0, sink_into_takenuma());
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
        prompt,
        ..
    } = engine.pending().clone()
    else {
        panic!("expected Sweep Swamp choice, got {:?}", engine.pending());
    };
    assert_eq!(
        (player, min, max, prompt),
        (p0, 0, 4, ChoicePrompt::PutIntoHand)
    );
    assert!(
        !options.contains(&p0_forest),
        "non-Swamp lands you control cannot be swept"
    );
    assert!(
        !options.contains(&p1_swamp),
        "opponent's Swamps cannot be swept"
    );

    engine
        .apply(
            p0,
            PlayerAction::ChooseObjects {
                objects: vec![p0_swamps[0], p0_swamps[1]],
            },
        )
        .unwrap();

    // P1 had 3 cards, must discard 2 -> chooses 1 card to keep.
    let Pending::ChooseCards {
        player,
        min,
        max,
        prompt,
        ..
    } = engine.pending().clone()
    else {
        panic!(
            "expected P1 discard keep prompt, got {:?}",
            engine.pending()
        );
    };
    assert_eq!((player, min, max, prompt), (p1, 1, 1, ChoicePrompt::Keep));
    engine
        .apply(
            p1,
            PlayerAction::ChooseObjects {
                objects: vec![p1_plains],
            },
        )
        .unwrap();
    pass_until(&mut engine, stack_is_empty);

    assert_eq!(
        engine.state().object(p0_swamps[0]).unwrap().zone,
        Zone::Hand
    );
    assert_eq!(
        engine.state().object(p0_swamps[1]).unwrap().zone,
        Zone::Hand
    );
    assert_eq!(lands_of(&engine, p0).len(), 3, "2 Swamps + 1 Forest stay");
    assert_eq!(
        engine.state().zones.list(ZoneLocation::Hand(p1)),
        &[p1_plains]
    );
    assert_eq!(
        engine.state().zones.list(ZoneLocation::Graveyard(p1)).len(),
        2
    );

    // Case 2: choose 0 Swamps -> opponent discards nothing.
    let mut zero = Duel::new(SEED, swamp())
        .battlefield(0, &[swamp(), swamp(), swamp(), swamp()])
        .hand(0, &[sink_into_takenuma()])
        .hand(1, &[plains(), island(), mountain()])
        .start();
    keep_mulligans(&mut zero);
    reach_main_phase(&mut zero, p0);

    cast_from_hand(&mut zero, p0, sink_into_takenuma());
    zero.apply(
        p0,
        PlayerAction::ChooseTargets {
            objects: vec![],
            players: vec![p1],
        },
    )
    .unwrap();
    pass_until(&mut zero, |e| {
        matches!(e.pending(), Pending::ChooseCards { .. })
    });
    zero.apply(p0, PlayerAction::ChooseObjects { objects: vec![] })
        .unwrap();
    pass_until(&mut zero, stack_is_empty);

    assert_eq!(lands_of(&zero, p0).len(), 4);
    assert_eq!(
        zero.state().zones.list(ZoneLocation::Hand(p1)).len(),
        3,
        "sweeping 0 Swamps causes 0 discards"
    );
}
