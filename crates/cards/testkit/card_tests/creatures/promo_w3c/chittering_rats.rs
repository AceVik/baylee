//! Chittering Rats — {1}{B}{B} — Creature — Rat (2/2)
//! "When this creature enters, target opponent puts a card from their hand on top of
//! their library."

#[allow(clippy::wildcard_imports)]
use super::*;
use baylee_card_testkit::card_tests::legends_kit as lk;

fn chittering_rats() -> CardIndex {
    card_index("08dfe42e-35c0-4be0-abba-57269792ff3d")
}

#[test]
fn chittering_rats_etb_puts_card_from_target_opponents_hand_on_top_of_library() {
    let mut e = lk::game(
        5,
        &[],
        &[],
        &[chittering_rats()],
        &[savannah_lions(), grizzly_bears()],
    );
    let lions = in_hand(&e, lk::P1, savannah_lions()).expect("P1 holds Lions");
    let lib_before = e.state().zones.list(ZoneLocation::Library(lk::P1)).len();

    lk::float(&mut e, lk::P0, &[(ManaColor::Black, 3)]);
    cast_with_floating(&mut e, lk::P0, chittering_rats());
    lk::settle(&mut e);

    let Pending::ChooseTargets { player_options, .. } = e.pending().clone() else {
        panic!("expected target opponent prompt, got {:?}", e.pending());
    };
    assert!(player_options.contains(&lk::P1));
    assert!(!player_options.contains(&lk::P0));
    lk::aim(&mut e, &[], &[lk::P1]);

    pass_until(&mut e, |e| {
        matches!(e.pending(), Pending::ChooseCards { .. })
    });
    let Pending::ChooseCards {
        player, options, ..
    } = e.pending().clone()
    else {
        panic!("expected P1 hand choice, got {:?}", e.pending());
    };
    assert_eq!(player, lk::P1);
    assert!(options.contains(&lions));
    e.apply(
        lk::P1,
        PlayerAction::ChooseObjects {
            objects: vec![lions],
        },
    )
    .unwrap();
    lk::settle(&mut e);

    assert!(in_hand(&e, lk::P1, savannah_lions()).is_none());
    assert!(in_hand(&e, lk::P1, grizzly_bears()).is_some());
    let lib_p1 = e.state().zones.list(ZoneLocation::Library(lk::P1));
    assert_eq!(lib_p1.len(), lib_before + 1);
    assert_eq!(lib_p1.last().copied(), Some(lions));
}
