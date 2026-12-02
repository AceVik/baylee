//! `cards/sets/2025-q3/src/om1/multiversal_passage.rs`, played.

#[allow(clippy::wildcard_imports)] // the parent's vocabulary and helpers
use super::*;

fn multiversal_passage() -> CardIndex {
    card_index("17770eeb-ecbf-4510-af2d-acececfbe146")
}

#[test]
fn multiversal_passage_pays_two_life_to_enter_untapped_as_chosen_basic_type() {
    use baylee_core::generated::subtypes::land;
    use baylee_engine::choice::YesNoPrompt;

    let p0 = PlayerId::new(0);
    let mut engine = Duel::new(6_300, forest())
        .hand(0, &[multiversal_passage()])
        .start();
    keep_mulligans(&mut engine);
    reach_main_phase(&mut engine, p0);

    let land_id = play_land(&mut engine, p0, multiversal_passage());
    let Pending::YesNo {
        player,
        prompt: YesNoPrompt::PayLifeOrEnterTapped { amount: 2 },
        ..
    } = engine.pending().clone()
    else {
        panic!("expected PayLifeOrEnterTapped, got {:?}", engine.pending());
    };
    assert_eq!(player, p0);
    engine.apply(p0, PlayerAction::YesNo(true)).unwrap();

    let Pending::ChooseSubtype { player, options } = engine.pending().clone() else {
        panic!("expected ChooseSubtype, got {:?}", engine.pending());
    };
    assert_eq!(player, p0);
    assert_eq!(options.len(), 5);
    assert!(options.contains(&land::ISLAND));
    engine
        .apply(p0, PlayerAction::ChooseSubtype(land::ISLAND))
        .unwrap();
    pass_until(&mut engine, stack_is_empty);

    assert!(!entered_tapped(&engine, land_id));
    assert_eq!(engine.state().players[0].life, 18);
    let subs = &engine
        .state()
        .object(land_id)
        .unwrap()
        .characteristics()
        .subtypes;
    assert!(subs.contains(land::ISLAND));
    assert!(!subs.contains(land::PLAINS) && !subs.contains(land::FOREST));
    assert!(priority_offer(&engine).mana_abilities.contains(&land_id));
    engine
        .apply(p0, PlayerAction::ActivateManaAbility { source: land_id })
        .unwrap();
    assert_eq!(
        engine.state().players[0]
            .mana_pool
            .available(ManaColor::Blue),
        1
    );
}

#[test]
fn multiversal_passage_enters_tapped_when_declined_or_unable_to_pay() {
    use baylee_core::generated::subtypes::land;

    let p0 = PlayerId::new(0);

    // Declined -> enters tapped as chosen type, no life lost, taps next turn.
    let mut declined = Duel::new(6_301, forest())
        .hand(0, &[multiversal_passage()])
        .start();
    keep_mulligans(&mut declined);
    reach_main_phase(&mut declined, p0);

    let swamp_pass = play_land(&mut declined, p0, multiversal_passage());
    declined.apply(p0, PlayerAction::YesNo(false)).unwrap();
    declined
        .apply(p0, PlayerAction::ChooseSubtype(land::SWAMP))
        .unwrap();
    pass_until(&mut declined, stack_is_empty);

    assert!(entered_tapped(&declined, swamp_pass));
    assert_eq!(declined.state().players[0].life, 20);
    assert!(
        declined
            .state()
            .object(swamp_pass)
            .unwrap()
            .characteristics()
            .subtypes
            .contains(land::SWAMP)
    );
    cross_into_the_next_own_main(&mut declined, p0);
    declined
        .apply(p0, PlayerAction::ActivateManaAbility { source: swamp_pass })
        .unwrap();
    assert_eq!(
        declined.state().players[0]
            .mana_pool
            .available(ManaColor::Black),
        1
    );

    // At 1 life, cannot pay 2 life -> skips prompt and enters tapped.
    let mut low_life = Duel::new(6_302, forest())
        .life(0, 1)
        .hand(0, &[multiversal_passage()])
        .start();
    keep_mulligans(&mut low_life);
    reach_main_phase(&mut low_life, p0);

    let mt_pass = play_land(&mut low_life, p0, multiversal_passage());
    low_life
        .apply(p0, PlayerAction::ChooseSubtype(land::MOUNTAIN))
        .unwrap();
    assert!(matches!(low_life.pending(), Pending::Priority { .. }));
    assert!(entered_tapped(&low_life, mt_pass));
    assert_eq!(low_life.state().players[0].life, 1);
}
