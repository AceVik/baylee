//! Thoughtpicker Witch — {B} — Creature — Human Wizard (1/1)
//! "{1}, Sacrifice a creature: Look at the top two cards of target opponent's library,
//!  then exile one of them."

#[allow(clippy::wildcard_imports)]
use super::*;
use baylee_card_testkit::card_tests::legends_kit as lk;

fn thoughtpicker_witch() -> CardIndex {
    card_index("6f78d21b-1959-4edc-9f28-d7ada539abef")
}

#[test]
fn thoughtpicker_witch_sacrifices_creature_to_exile_one_of_opponents_top_two() {
    let mut e = lk::game(
        46,
        &[thoughtpicker_witch(), savannah_lions()],
        &[],
        &[],
        &[grizzly_bears(), scathe_zombies()],
    );
    let lions = lk::obj(&e, lk::P0, savannah_lions());
    let bears = hand_to_library_top(&mut e, lk::P1, grizzly_bears());
    let zombies = hand_to_library_top(&mut e, lk::P1, scathe_zombies());

    lk::float(&mut e, lk::P0, &[(ManaColor::Colorless, 1)]);
    activate(&mut e, lk::P0, thoughtpicker_witch(), 0);
    lk::aim(&mut e, &[], &[lk::P1]);
    let Pending::ChooseCards { player, .. } = e.pending().clone() else {
        panic!("expected creature sacrifice prompt, got {:?}", e.pending());
    };
    assert_eq!(player, lk::P0);
    e.apply(
        lk::P0,
        PlayerAction::ChooseObjects {
            objects: vec![lions],
        },
    )
    .unwrap();
    pass_until(&mut e, |e| {
        matches!(e.pending(), Pending::ChooseCards { .. })
    });

    let Pending::ChooseCards {
        player, options, ..
    } = e.pending().clone()
    else {
        panic!("expected top-two exile choice, got {:?}", e.pending());
    };
    assert_eq!(player, lk::P0);
    assert!(options.contains(&bears));
    assert!(options.contains(&zombies));
    e.apply(
        lk::P0,
        PlayerAction::ChooseObjects {
            objects: vec![zombies],
        },
    )
    .unwrap();
    lk::settle(&mut e);

    assert!(in_graveyard(&e, lk::P0, savannah_lions()).is_some());
    assert_eq!(lk::zone_of(&e, zombies), Zone::Exile);
    assert_eq!(
        e.state()
            .zones
            .list(ZoneLocation::Library(lk::P1))
            .last()
            .copied(),
        Some(bears)
    );
}
