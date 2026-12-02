//! `cards/sets/2024-q3/src/mb2/under_construction_skyscraper.rs`, played.

#[allow(clippy::wildcard_imports)] // the parent's vocabulary and helpers
use super::*;

fn under_construction_skyscraper() -> CardIndex {
    card_index("b8d7a2fb-ffc7-4f1f-8121-a7cc6b5e8fcb")
}

#[test]
fn under_construction_skyscraper_levels_up_at_sorcery_speed_and_unlocks_tier_one() {
    let (p0, p1) = (PlayerId::new(0), PlayerId::new(1));
    let mut engine = Duel::new(6_320, forest())
        .hand(0, &[under_construction_skyscraper()])
        .start();
    keep_mulligans(&mut engine);
    reach_main_phase(&mut engine, p0);

    let land = play_land(&mut engine, p0, under_construction_skyscraper());
    assert!(!entered_tapped(&engine, land));

    // Level 0: only base {C} mana ability (ab1); ab2 and ab3 are inactive.
    assert!(!ability_offered(&engine, land, 2));
    assert!(!ability_offered(&engine, land, 3));
    activate(&mut engine, p0, under_construction_skyscraper(), 1);
    assert_eq!(
        engine.state().players[0]
            .mana_pool
            .available(ManaColor::Colorless),
        1
    );

    // Level up is sorcery-only.
    reach_their_main_phase(&mut engine, p1);
    pass_until(
        &mut engine,
        |e| matches!(e.pending(), Pending::Priority { player, .. } if *player == p0),
    );
    float_mana(&mut engine, p0, ManaColor::Colorless, 1);
    assert!(!ability_offered(&engine, land, 0));

    // Level 1: ab2 opens ({W}/{B}/{G}/{C}); ab3 stays locked.
    cross_into_the_next_own_main(&mut engine, p0);
    float_mana(&mut engine, p0, ManaColor::Colorless, 1);
    activate(&mut engine, p0, under_construction_skyscraper(), 0);
    pass_until(&mut engine, stack_is_empty);
    assert_eq!(counters_on(&engine, land, CounterKind::Level), 1);
    assert!(ability_offered(&engine, land, 2));
    assert!(!ability_offered(&engine, land, 3));

    activate(&mut engine, p0, under_construction_skyscraper(), 2);
    let Pending::ChooseColor { options, .. } = engine.pending().clone() else {
        panic!("expected ChooseColor, got {:?}", engine.pending());
    };
    assert_eq!(
        options,
        vec![
            ManaColor::White,
            ManaColor::Black,
            ManaColor::Green,
            ManaColor::Colorless,
        ]
    );
    engine
        .apply(p0, PlayerAction::ChooseColor(ManaColor::Green))
        .unwrap();
    assert_eq!(
        engine.state().players[0]
            .mana_pool
            .available(ManaColor::Green),
        1
    );
}

#[test]
fn under_construction_skyscraper_switches_from_tier_one_to_scry_mana_at_level_eight() {
    let p0 = PlayerId::new(0);
    let mut engine = Duel::new(6_321, forest())
        .hand(0, &[under_construction_skyscraper(), sol_ring()])
        .start();
    keep_mulligans(&mut engine);
    reach_main_phase(&mut engine, p0);

    let land = play_land(&mut engine, p0, under_construction_skyscraper());
    float_mana(&mut engine, p0, ManaColor::Colorless, 8);
    for _ in 0..7 {
        activate(&mut engine, p0, under_construction_skyscraper(), 0);
        pass_until(&mut engine, stack_is_empty);
    }
    assert_eq!(counters_on(&engine, land, CounterKind::Level), 7);
    assert!(ability_offered(&engine, land, 2));
    assert!(!ability_offered(&engine, land, 3));

    activate(&mut engine, p0, under_construction_skyscraper(), 0);
    pass_until(&mut engine, stack_is_empty);
    assert_eq!(counters_on(&engine, land, CounterKind::Level), 8);
    assert!(!ability_offered(&engine, land, 2));
    assert!(ability_offered(&engine, land, 3));

    let ring = hand_to_library_top(&mut engine, p0, sol_ring());
    let lib_before = library_size(&engine, p0);
    activate(&mut engine, p0, under_construction_skyscraper(), 3);
    engine
        .apply(p0, PlayerAction::ChooseColor(ManaColor::Black))
        .unwrap();

    let Pending::Arrange {
        cards,
        piles,
        prompt: baylee_engine::choice::ArrangePrompt::Scry,
        ..
    } = engine.pending().clone()
    else {
        panic!("expected Scry prompt, got {:?}", engine.pending());
    };
    assert_eq!(piles, scry_piles(1));
    assert_eq!(cards, vec![ring]);
    engine.apply(p0, look_answer(&cards, &cards)).unwrap();
    assert!(stack_is_empty(&engine));
    assert_eq!(
        engine.state().players[0]
            .mana_pool
            .available(ManaColor::Black),
        1
    );
    assert_eq!(library_size(&engine, p0), lib_before);

    // Bottoming the Sol Ring means the next draw step draws a Forest, not Sol Ring.
    cross_into_the_next_own_main(&mut engine, p0);
    assert!(in_hand(&engine, p0, sol_ring()).is_none());
}
