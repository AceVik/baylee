//! `Thieves' Fortune` — `{2}{U}` Kindred Instant — Rogue.

#[allow(clippy::wildcard_imports)]
use super::*;

fn thieves_fortune() -> CardIndex {
    card_index("e0bffcf3-8d34-461b-a1e4-ae47c1e7b19e")
}

/// Oracle: "Prowl {U} (You may cast this for its prowl cost if you dealt combat
/// damage to a player this turn with a Rogue.)
/// Look at the top four cards of your library. Put one of them into your hand and
/// the rest on the bottom of your library in any order."
#[test]
fn thieves_fortune_unlocks_prowl_after_rogue_combat_damage_and_digs_four_keep_one() {
    let (p0, p1) = (PlayerId::new(0), PlayerId::new(1));
    let mut engine = Duel::new(SEED, island())
        .hand(
            0,
            &[
                thieves_fortune(),
                mountain(),
                plains(),
                swamp(),
                forest(),
                island(),
            ],
        )
        .battlefield(0, &[island(), island(), index::INKFATHOM_INFILTRATOR])
        .start();
    keep_mulligans(&mut engine);
    reach_main_phase(&mut engine, p0);

    // Before combat damage with a Rogue, {U} floating cannot pay normal {2}{U} and prowl is locked.
    let tf = in_hand(&engine, p0, thieves_fortune()).unwrap();
    crate::card_tests::instants::float_one_mana(&mut engine, p0);
    let Pending::Priority { legal, .. } = engine.pending() else {
        panic!("expected p0 priority");
    };
    assert!(
        !legal.castable.contains(&tf),
        "Prowl {{U}} is not castable before a Rogue deals combat damage this turn"
    );

    // Attack P1 with unblockable Rogue (Inkfathom Infiltrator).
    let rogue = on_battlefield(&engine, p0, index::INKFATHOM_INFILTRATOR).unwrap();
    pass_until(&mut engine, |e| {
        matches!(e.pending(), Pending::ChooseAttackers { .. })
    });
    engine
        .apply(
            p0,
            PlayerAction::DeclareAttackers {
                attackers: vec![(rogue, Defender::Player(p1))],
            },
        )
        .unwrap();
    pass_until(&mut engine, |e| e.state().turn.phase == Phase::SecondMain);
    assert_eq!(life_of(&engine, p1), 18);

    // Put 5 distinct cards in library (top 4: Mountain, Plains, Swamp, Forest; 5th stays on top).
    let seeded = partials_w1b_kit::replace_library(
        &mut engine,
        p0,
        &[mountain(), plains(), swamp(), forest(), island()],
    );
    let keep_card = seeded[2];
    let untouched_fifth = seeded[4];

    // Now Prowl {U} makes Thieves' Fortune castable off the single remaining Island.
    tap_all_mana(&mut engine, p0);
    let Pending::Priority { legal, .. } = engine.pending() else {
        panic!("expected p0 priority in second main");
    };
    assert!(
        legal.castable.contains(&tf),
        "Prowl {{U}} unlocked after Rogue dealt combat damage"
    );

    engine
        .apply(p0, PlayerAction::CastSpell { card: tf })
        .unwrap();
    if let Pending::ChooseCastMode { options, .. } = engine.pending().clone() {
        let prowl = options
            .iter()
            .position(|o| matches!(o.kind, CastModeKind::Alternative(0)))
            .expect("Prowl alternative cost offered");
        engine.apply(p0, PlayerAction::ChooseMode(prowl)).unwrap();
    }

    let mut saw_pick = false;
    let mut saw_order = false;
    partials_w1b_kit::drive(&mut engine, stack_is_empty, |_, pending| match pending {
        Pending::ChooseCards {
            prompt: ChoicePrompt::PutIntoHand,
            options,
            ..
        } => {
            saw_pick = true;
            assert_eq!(options.len(), 4);
            assert!(options.contains(&keep_card));
            Some(PlayerAction::ChooseObjects {
                objects: vec![keep_card],
            })
        }
        Pending::Arrange {
            cards,
            piles,
            prompt,
            ..
        } => {
            saw_order = true;
            assert_eq!(*prompt, ArrangePrompt::Order);
            assert_eq!(cards.len(), 3);
            let arranged = baylee_engine::choice::default_arrangement(cards, piles).unwrap();
            Some(PlayerAction::Arrange { piles: arranged })
        }
        _ => None,
    });

    assert!(saw_pick);
    assert!(saw_order);
    assert_eq!(partials_w1b_kit::zone_of(&engine, keep_card), Zone::Hand);

    let lib_after = partials_w1b_kit::library_of(&engine, p0);
    assert_eq!(lib_after.len(), 4, "5 cards minus 1 put into hand = 4");
    assert_eq!(
        *lib_after.last().unwrap(),
        untouched_fifth,
        "5th card is now on top after top 4 were split 1 hand / 3 bottom"
    );
    let bottom_three = &lib_after[..3];
    for id in [seeded[0], seeded[1], seeded[3]] {
        assert!(
            bottom_three.contains(&id),
            "unpicked top-4 card {id:?} was placed on the bottom"
        );
    }
}
