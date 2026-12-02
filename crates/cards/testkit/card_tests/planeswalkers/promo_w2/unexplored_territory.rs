//! `cards/sets/2026-q4/src/trk/unexplored_territory.rs`, played.

#[allow(clippy::wildcard_imports)] // the parent's vocabulary and helpers
use super::*;

fn unexplored_territory() -> CardIndex {
    card_index("6e5d4bbd-4999-4acd-8775-25e02d901035")
}

fn nonbasic_land() -> CardIndex {
    card_index("2f231560-0222-4916-a91c-1b7cd744c494")
}

#[test]
fn unexplored_territory_taps_for_c_and_fetches_a_basic_land_tapped() {
    let p0 = PlayerId::new(0);
    let mut engine = Duel::new(7_340, forest())
        .hand(0, &[unexplored_territory(), island(), nonbasic_land()])
        .start();
    keep_mulligans(&mut engine);
    reach_main_phase(&mut engine, p0);

    let land = play_land(&mut engine, p0, unexplored_territory());
    assert!(!entered_tapped(&engine, land));

    activate(&mut engine, p0, unexplored_territory(), 0);
    assert_eq!(
        engine.state().players[0]
            .mana_pool
            .available(ManaColor::Colorless),
        1
    );

    cross_into_the_next_own_main(&mut engine, p0);
    let basic_island = hand_to_library_top(&mut engine, p0, island());
    let nonbasic = hand_to_library_top(&mut engine, p0, nonbasic_land());

    float_mana(&mut engine, p0, ManaColor::Colorless, 1);
    activate(&mut engine, p0, unexplored_territory(), 1);
    pass_until(&mut engine, |e| {
        matches!(e.pending(), Pending::ChooseCards { .. })
    });
    let Pending::ChooseCards { options, .. } = engine.pending().clone() else {
        panic!("expected SearchLibrary, got {:?}", engine.pending());
    };
    assert!(options.contains(&basic_island));
    assert!(!options.contains(&nonbasic));
    engine
        .apply(
            p0,
            PlayerAction::ChooseObjects {
                objects: vec![basic_island],
            },
        )
        .unwrap();
    pass_until(&mut engine, stack_is_empty);

    assert!(in_graveyard(&engine, p0, unexplored_territory()).is_some());
    let fetched = on_battlefield(&engine, p0, island()).expect("Island entered battlefield");
    assert!(entered_tapped(&engine, fetched));
}
