//! Painwracker Oni — {3}{B}{B} — Creature — Demon Spirit (5/4)
//! "Fear; At the beginning of your upkeep, sacrifice a creature if you don't control an Ogre."

#[allow(clippy::wildcard_imports)]
use super::*;
use baylee_card_testkit::card_tests::legends_kit as lk;

fn painwracker_oni() -> CardIndex {
    card_index("4c033502-2005-4e13-96b6-3f8c0a4b6a81")
}

fn sokenzan_bruiser() -> CardIndex {
    card_index("934d42b2-5dca-4a29-82d3-6778796178d9")
}

fn iron_myr() -> CardIndex {
    card_index("6c5cbab6-ee27-46f5-97a7-df85698d1e9f")
}

#[test]
fn painwracker_oni_sacrifices_a_creature_at_upkeep_when_you_control_no_ogre() {
    let mut e = lk::game(
        28,
        &[savannah_lions()],
        &[grizzly_bears(), iron_myr()],
        &[painwracker_oni()],
        &[],
    );
    let lions = lk::obj(&e, lk::P0, savannah_lions());
    let bears = lk::obj(&e, lk::P1, grizzly_bears());
    let myr = lk::obj(&e, lk::P1, iron_myr());

    lk::float(&mut e, lk::P0, &[(ManaColor::Black, 5)]);
    cast_with_floating(&mut e, lk::P0, painwracker_oni());
    lk::settle(&mut e);
    let oni = lk::obj(&e, lk::P0, painwracker_oni());

    reach_their_main_phase(&mut e, lk::P1);
    pass_until(&mut e, |e| {
        matches!(e.pending(), Pending::ChooseCards { .. })
    });
    let Pending::ChooseCards {
        player, options, ..
    } = e.pending().clone()
    else {
        panic!("expected creature sacrifice choice, got {:?}", e.pending());
    };
    assert_eq!(player, lk::P0);
    assert!(options.contains(&lions));
    assert!(options.contains(&oni));
    e.apply(
        lk::P0,
        PlayerAction::ChooseObjects {
            objects: vec![lions],
        },
    )
    .unwrap();
    pass_until(&mut e, |e| {
        e.state().turn.active == lk::P0
            && matches!(e.state().turn.phase, Phase::FirstMain)
            && matches!(e.pending(), Pending::Priority { .. })
    });
    assert!(in_graveyard(&e, lk::P0, savannah_lions()).is_some());
    assert!(on_battlefield(&e, lk::P0, painwracker_oni()).is_some());

    let blocks = lk::attack(&mut e, &[oni]);
    assert!(!lk::may_block(&blocks, bears, oni));
    assert!(lk::may_block(&blocks, myr, oni));
    lk::block(&mut e, &[]);
    lk::through_combat(&mut e);
    assert_eq!(lk::life(&e, lk::P1), 15);
}

#[test]
fn painwracker_oni_requires_no_sacrifice_when_you_control_an_ogre() {
    let mut e = lk::game(
        29,
        &[sokenzan_bruiser(), savannah_lions()],
        &[],
        &[painwracker_oni()],
        &[],
    );
    lk::float(&mut e, lk::P0, &[(ManaColor::Black, 5)]);
    cast_with_floating(&mut e, lk::P0, painwracker_oni());
    lk::settle(&mut e);

    reach_their_main_phase(&mut e, lk::P1);
    reach_their_main_phase(&mut e, lk::P0);

    assert!(on_battlefield(&e, lk::P0, painwracker_oni()).is_some());
    assert!(on_battlefield(&e, lk::P0, sokenzan_bruiser()).is_some());
    assert!(on_battlefield(&e, lk::P0, savannah_lions()).is_some());
}
