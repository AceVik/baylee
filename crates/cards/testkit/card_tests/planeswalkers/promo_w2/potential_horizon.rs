//! `cards/sets/2026-q4/src/yfra/potential_horizon.rs`, played.

#[allow(clippy::wildcard_imports)] // the parent's vocabulary and helpers
use super::*;

fn potential_horizon() -> CardIndex {
    card_index("2f231560-0222-4916-a91c-1b7cd744c494")
}

fn wastes() -> CardIndex {
    lands::wastes()
}

#[test]
fn potential_horizon_checks_starting_player_and_fetches_basic_land_typed_land() {
    let (p0, p1) = (PlayerId::new(0), PlayerId::new(1));

    // Starting player: enters tapped; {T}, Sacrifice searches for basic-typed land (not Wastes).
    let mut starter = Duel::new(7_220, forest())
        .hand(0, &[potential_horizon(), island(), wastes()])
        .start();
    keep_mulligans(&mut starter);
    reach_main_phase(&mut starter, p0);
    assert_eq!(starter.state().starting_player, p0);

    let tapped = play_land(&mut starter, p0, potential_horizon());
    assert!(entered_tapped(&starter, tapped));

    cross_into_the_next_own_main(&mut starter, p0);
    assert!(!is_tapped(&starter, tapped));
    let typed_target = hand_to_library_top(&mut starter, p0, island());
    let untyped = hand_to_library_top(&mut starter, p0, wastes());

    activate(&mut starter, p0, potential_horizon(), 0);
    pass_until(&mut starter, |e| {
        matches!(e.pending(), Pending::ChooseCards { .. })
    });
    let Pending::ChooseCards { options, .. } = starter.pending().clone() else {
        panic!("expected SearchLibrary, got {:?}", starter.pending());
    };
    assert!(options.contains(&typed_target));
    assert!(!options.contains(&untyped));
    starter
        .apply(
            p0,
            PlayerAction::ChooseObjects {
                objects: vec![typed_target],
            },
        )
        .unwrap();
    pass_until(&mut starter, stack_is_empty);

    assert!(in_graveyard(&starter, p0, potential_horizon()).is_some());
    let fetched = on_battlefield(&starter, p0, island()).expect("Island fetched onto battlefield");
    assert!(!is_tapped(&starter, fetched));

    // Non-starting player: enters untapped.
    let mut second = Duel::new(7_221, forest())
        .hand(0, &[potential_horizon()])
        .start();
    keep_mulligans(&mut second);
    reach_main_phase(&mut second, p0);
    second.dev_state_mut(p0).unwrap().starting_player = p1;
    second.refresh_offer();

    let untapped = play_land(&mut second, p0, potential_horizon());
    assert!(!entered_tapped(&second, untapped));
}
