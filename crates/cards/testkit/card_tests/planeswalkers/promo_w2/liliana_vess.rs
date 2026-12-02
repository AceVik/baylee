//! `cards/sets/2007/src/lrw/liliana_vess.rs`, played.

#[allow(clippy::wildcard_imports)] // the parent's vocabulary and helpers
use super::*;

fn liliana_vess() -> CardIndex {
    card_index("a6c05941-2cfb-4dac-a7c0-ab808187eb7c")
}

#[test]
fn liliana_vess_discards_tutors_to_top_and_reanimates_all_graveyard_creatures() {
    let (p0, p1) = (PlayerId::new(0), PlayerId::new(1));
    let mut engine = Duel::new(7_190, forest())
        .battlefield(0, &[liliana_vess()])
        .hand(0, &[sol_ring(), llanowar_elves(), plains()])
        .hand(1, &[gray_ogre()])
        .start();
    keep_mulligans(&mut engine);
    reach_main_phase(&mut engine, p0);

    let liliana = on_battlefield(&engine, p0, liliana_vess()).expect("Liliana deployed");
    let opp_ogre = in_hand(&engine, p1, gray_ogre()).expect("ogre in p1 hand");
    hand_to_graveyard(&mut engine, p0, llanowar_elves());
    hand_to_graveyard(&mut engine, p0, plains());

    // +1 makes target player discard a card.
    activate(&mut engine, p0, liliana_vess(), 0);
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
    engine
        .apply(
            p1,
            PlayerAction::ChooseObjects {
                objects: vec![opp_ogre],
            },
        )
        .unwrap();
    pass_until(&mut engine, stack_is_empty);
    assert_eq!(counters_on(&engine, liliana, CounterKind::Loyalty), 6);
    assert!(in_graveyard(&engine, p1, gray_ogre()).is_some());

    // -2 searches library for a card and puts it on top after shuffling.
    cross_into_the_next_own_main(&mut engine, p0);
    let tutored_ring = hand_to_library_top(&mut engine, p0, sol_ring());
    activate(&mut engine, p0, liliana_vess(), 1);
    let Pending::ChooseCards { options, .. } = engine.pending().clone() else {
        panic!("expected SearchLibrary, got {:?}", engine.pending());
    };
    assert!(options.contains(&tutored_ring));
    engine
        .apply(
            p0,
            PlayerAction::ChooseObjects {
                objects: vec![tutored_ring],
            },
        )
        .unwrap();
    pass_until(&mut engine, stack_is_empty);

    // -8 returns all creature cards from all graveyards under your control; Plains stays in GY.
    cross_into_the_next_own_main(&mut engine, p0);
    assert!(in_hand(&engine, p0, sol_ring()).is_some());
    add_loyalty(&mut engine, p0, liliana, 4);
    activate(&mut engine, p0, liliana_vess(), 2);
    pass_until(&mut engine, stack_is_empty);

    assert!(on_battlefield(&engine, p0, llanowar_elves()).is_some());
    assert!(on_battlefield(&engine, p0, gray_ogre()).is_some());
    assert!(in_graveyard(&engine, p0, plains()).is_some());
}
