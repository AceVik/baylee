//! `cards/sets/2014/src/c14/daretti_scrap_savant.rs`, played.

#[allow(clippy::wildcard_imports)] // the parent's vocabulary and helpers
use super::*;

fn daretti_scrap_savant() -> CardIndex {
    card_index("ea9f4de3-fc35-435a-8dff-a5657d14a9bd")
}

#[test]
fn daretti_scrap_savant_loots_swaps_graveyard_artifact_and_emblem_recurs() {
    let (p0, p1) = (PlayerId::new(0), PlayerId::new(1));
    assert_eq!(
        baylee_cards::by_index(daretti_scrap_savant())
            .unwrap()
            .commander,
        baylee_cards_dsl::CommanderRule::ExplicitlyAllowed
    );

    let mut engine = Duel::new(7_040, forest())
        .battlefield(0, &[daretti_scrap_savant(), sol_ring(), sol_ring()])
        .hand(0, &[forest(), plains(), ornithopter(), shatter()])
        .start();
    keep_mulligans(&mut engine);
    reach_main_phase(&mut engine, p0);

    let daretti = on_battlefield(&engine, p0, daretti_scrap_savant()).expect("Daretti deployed");
    let rings = all_on_battlefield(&engine, p0, sol_ring());
    let (ring_a, ring_b) = (rings[0], rings[1]);
    let f_card = in_hand(&engine, p0, forest()).expect("forest in hand");
    let p_card = in_hand(&engine, p0, plains()).expect("plains in hand");
    let lib_before = library_size(&engine, p0);

    // +2 discards up to 2 and draws that many.
    activate(&mut engine, p0, daretti_scrap_savant(), 0);
    pass_until(&mut engine, |e| {
        matches!(e.pending(), Pending::ChooseCards { .. })
    });
    engine
        .apply(
            p0,
            PlayerAction::ChooseObjects {
                objects: vec![f_card, p_card],
            },
        )
        .unwrap();
    pass_until(&mut engine, stack_is_empty);
    assert_eq!(counters_on(&engine, daretti, CounterKind::Loyalty), 5);
    assert_eq!(library_size(&engine, p0), lib_before - 2);
    assert!(in_graveyard(&engine, p0, plains()).is_some());

    // -2 sacrifices an artifact and returns target artifact card from graveyard.
    cross_into_the_next_own_main(&mut engine, p0);
    let dead_forge = hand_to_graveyard(&mut engine, p0, ornithopter());
    activate(&mut engine, p0, daretti_scrap_savant(), 1);
    engine
        .apply(
            p0,
            PlayerAction::ChooseTargets {
                objects: vec![dead_forge],
                players: vec![],
            },
        )
        .unwrap();
    pass_until(&mut engine, |e| {
        matches!(e.pending(), Pending::ChooseCards { .. })
    });
    engine
        .apply(
            p0,
            PlayerAction::ChooseObjects {
                objects: vec![ring_a],
            },
        )
        .unwrap();
    pass_until(&mut engine, stack_is_empty);
    assert!(on_battlefield(&engine, p0, ornithopter()).is_some());
    assert!(in_graveyard(&engine, p0, sol_ring()).is_some());

    // -10 emblem returns artifacts put into your graveyard from the battlefield at next end step.
    cross_into_the_next_own_main(&mut engine, p0);
    add_loyalty(&mut engine, p0, daretti, 7);
    activate(&mut engine, p0, daretti_scrap_savant(), 2);
    pass_until(&mut engine, stack_is_empty);

    float_mana(&mut engine, p0, ManaColor::Red, 1);
    float_mana(&mut engine, p0, ManaColor::Colorless, 1);
    cast_from_hand(&mut engine, p0, shatter());
    engine
        .apply(
            p0,
            PlayerAction::ChooseTargets {
                objects: vec![ring_b],
                players: vec![],
            },
        )
        .unwrap();
    pass_until(&mut engine, stack_is_empty);
    assert_eq!(all_on_battlefield(&engine, p0, sol_ring()).len(), 0);

    // Crossing p0's end step into p1's main phase fires the delayed return trigger.
    reach_their_main_phase(&mut engine, p1);
    assert_eq!(all_on_battlefield(&engine, p0, sol_ring()).len(), 1);
}
