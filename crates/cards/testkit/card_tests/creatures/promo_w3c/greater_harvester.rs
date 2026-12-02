//! Greater Harvester — {2}{B}{B}{B} — Creature — Horror (5/6)
//! "At the beginning of your upkeep, sacrifice a permanent.
//!  Whenever this creature deals combat damage to a player, that player sacrifices
//!  two permanents of their choice."

#[allow(clippy::wildcard_imports)]
use super::*;
use baylee_card_testkit::card_tests::legends_kit as lk;

fn greater_harvester() -> CardIndex {
    card_index("1e8f17ab-4616-44de-adfd-010882cfcd42")
}

fn iron_myr() -> CardIndex {
    card_index("6c5cbab6-ee27-46f5-97a7-df85698d1e9f")
}

#[test]
fn greater_harvester_forces_upkeep_sacrifice_and_two_opponent_sacrifices_on_combat_damage() {
    let mut e = lk::game(
        13,
        &[swamp(), mountain(), iron_myr()],
        &[island(), plains(), forest()],
        &[greater_harvester()],
        &[],
    );
    let myr = lk::obj(&e, lk::P0, iron_myr());
    let fst = lk::obj(&e, lk::P1, forest());

    lk::float(&mut e, lk::P0, &[(ManaColor::Black, 5)]);
    cast_with_floating(&mut e, lk::P0, greater_harvester());
    lk::settle(&mut e);
    let harvester = lk::obj(&e, lk::P0, greater_harvester());

    reach_their_main_phase(&mut e, lk::P1);
    pass_until(&mut e, |e| {
        matches!(e.pending(), Pending::ChooseCards { .. })
    });
    let Pending::ChooseCards {
        player, min, max, ..
    } = e.pending().clone()
    else {
        panic!("expected P0 upkeep sacrifice, got {:?}", e.pending());
    };
    assert_eq!((player, min, max), (lk::P0, 1, 1));
    e.apply(lk::P0, PlayerAction::ChooseObjects { objects: vec![myr] })
        .unwrap();
    pass_until(&mut e, |e| {
        e.state().turn.active == lk::P0
            && matches!(e.state().turn.phase, Phase::FirstMain)
            && matches!(e.pending(), Pending::Priority { .. })
    });
    assert!(in_graveyard(&e, lk::P0, iron_myr()).is_some());

    let _ = lk::attack(&mut e, &[harvester]);
    lk::block(&mut e, &[]);
    pass_until(&mut e, |e| {
        matches!(e.pending(), Pending::ChooseCards { .. })
    });
    let Pending::ChooseCards {
        player, min, max, ..
    } = e.pending().clone()
    else {
        panic!("expected P1 permanent sacrifice, got {:?}", e.pending());
    };
    // equalize asks for permanents to KEEP: 3 controlled - 2 sacrificed = keep 1.
    assert_eq!((player, min, max), (lk::P1, 1, 1));
    e.apply(lk::P1, PlayerAction::ChooseObjects { objects: vec![fst] })
        .unwrap();
    lk::through_combat(&mut e);

    assert_eq!(lk::life(&e, lk::P1), 15);
    assert!(in_graveyard(&e, lk::P1, island()).is_some());
    assert!(in_graveyard(&e, lk::P1, plains()).is_some());
    assert!(on_battlefield(&e, lk::P1, forest()).is_some());
}
