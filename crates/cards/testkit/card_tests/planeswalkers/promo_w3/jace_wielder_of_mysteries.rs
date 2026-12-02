//! `crates/cards/sets/2019/src/pwar/jace_wielder_of_mysteries.rs`, played.
#[allow(clippy::wildcard_imports)]
use super::*;

fn card() -> CardIndex {
    card_index("5277a68e-1ceb-4b40-8e10-3d0564f5d7be")
}

#[test]
fn jace_wielder_of_mysteries_mills_and_wins_on_empty_draw() {
    let (p0, p1) = (PlayerId::new(0), PlayerId::new(1));
    let mut engine = Duel::new(SEED, forest()).hand(0, &[card()]).start();
    keep_mulligans(&mut engine);
    reach_main_phase(&mut engine, p0);

    float_mana(&mut engine, p0, ManaColor::Blue, 4);
    cast_with_floating(&mut engine, p0, card());
    pass_until(&mut engine, stack_is_empty);

    // Clear p0's library down to 0 cards, leaving 1 card in hand.
    let lib = engine.state().zones.list(ZoneLocation::Library(p0)).clone();
    for id in lib {
        engine
            .dev_state_mut(p0)
            .unwrap()
            .move_object(
                id,
                ZoneLocation::Exile(p0),
                ZonePosition::Top,
                Cause::Effect,
            )
            .unwrap();
    }
    assert_eq!(library_size(&engine, p0), 0);

    // +1 (index 1) mills target player for 2, then draws from empty library -> replacement wins.
    let opp_lib_before = library_size(&engine, p1);
    activate(&mut engine, p0, card(), 1);
    target_player(&mut engine, p0, p1);
    pass_until(&mut engine, |e| matches!(e.pending(), Pending::GameOver(_)));
    assert_eq!(library_size(&engine, p1), opp_lib_before - 2);
    let Pending::GameOver(result) = engine.pending().clone() else {
        panic!("expected game over");
    };
    assert_eq!(result.winner, Some(baylee_engine::win::Victor::Player(p0)));
}

#[test]
fn jace_wielder_of_mysteries_ultimate_wins_when_library_emptied() {
    let p0 = PlayerId::new(0);
    let mut engine = Duel::new(SEED, forest()).battlefield(0, &[card()]).start();
    keep_mulligans(&mut engine);
    reach_main_phase(&mut engine, p0);

    let jace = on_battlefield(&engine, p0, card()).expect("Jace");
    add_loyalty(&mut engine, p0, jace, 4);
    // Leave 7 cards in library so the 7-card draw empties it before winning.
    let lib = engine.state().zones.list(ZoneLocation::Library(p0)).clone();
    for id in lib.into_iter().skip(7) {
        engine
            .dev_state_mut(p0)
            .unwrap()
            .move_object(
                id,
                ZoneLocation::Exile(p0),
                ZonePosition::Top,
                Cause::Effect,
            )
            .unwrap();
    }
    assert_eq!(library_size(&engine, p0), 7);

    activate(&mut engine, p0, card(), 2);
    pass_until(&mut engine, |e| matches!(e.pending(), Pending::GameOver(_)));
    assert_eq!(library_size(&engine, p0), 0);
    let Pending::GameOver(result) = engine.pending().clone() else {
        panic!("expected game over");
    };
    assert_eq!(result.winner, Some(baylee_engine::win::Victor::Player(p0)));
}
