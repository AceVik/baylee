//! Hand of Honor — {W}{W} — Creature — Human Samurai (2/2)
//! "Protection from black; Bushido 1"

#[allow(clippy::wildcard_imports)]
use super::*;
use baylee_card_testkit::card_tests::legends_kit as lk;

fn hand_of_honor() -> CardIndex {
    card_index("feb65f2e-6f71-4f29-bf31-b210c85f3ab3")
}

fn terror() -> CardIndex {
    card_index("b81f041d-98db-4408-9472-c483e4a502bc")
}

#[test]
fn hand_of_honor_has_protection_from_black_and_bushido_1() {
    let mut e = lk::game(
        26,
        &[hand_of_honor(), savannah_lions()],
        &[scathe_zombies(), grizzly_bears()],
        &[],
        &[terror()],
    );
    let hand = lk::obj(&e, lk::P0, hand_of_honor());
    let lions = lk::obj(&e, lk::P0, savannah_lions());
    let zombies = lk::obj(&e, lk::P1, scathe_zombies());
    let bears = lk::obj(&e, lk::P1, grizzly_bears());

    lk::pass_once(&mut e);
    lk::float(&mut e, lk::P1, &[(ManaColor::Black, 2)]);
    cast_with_floating(&mut e, lk::P1, terror());
    let Pending::ChooseTargets { options, .. } = e.pending().clone() else {
        panic!("expected Terror target choice, got {:?}", e.pending());
    };
    assert!(!options.contains(&hand));
    assert!(options.contains(&lions));
    lk::aim(&mut e, &[lions], &[]);
    lk::settle(&mut e);

    let blocks = lk::attack(&mut e, &[hand]);
    assert!(!lk::may_block(&blocks, zombies, hand));
    assert!(lk::may_block(&blocks, bears, hand));
    lk::block(&mut e, &[(bears, hand)]);
    lk::settle(&mut e);
    assert_eq!(pt(&e, hand), (3, 3));
    lk::through_combat(&mut e);
    assert!(on_battlefield(&e, lk::P0, hand_of_honor()).is_some());
    assert!(in_graveyard(&e, lk::P1, grizzly_bears()).is_some());
}
