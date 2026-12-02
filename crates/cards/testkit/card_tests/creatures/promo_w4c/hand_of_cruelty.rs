//! Hand of Cruelty — {B}{B} — Creature — Human Samurai (2/2)
//! "Protection from white; Bushido 1"

#[allow(clippy::wildcard_imports)]
use super::*;
use baylee_card_testkit::card_tests::legends_kit as lk;

fn hand_of_cruelty() -> CardIndex {
    card_index("ddbd4d8c-9763-43d7-882f-6edf8efffb0a")
}

#[test]
fn hand_of_cruelty_has_protection_from_white_and_bushido_1() {
    let mut e = lk::game(
        25,
        &[hand_of_cruelty(), scathe_zombies()],
        &[savannah_lions(), grizzly_bears()],
        &[],
        &[swords_to_plowshares()],
    );
    let hand = lk::obj(&e, lk::P0, hand_of_cruelty());
    let zombies = lk::obj(&e, lk::P0, scathe_zombies());
    let lions = lk::obj(&e, lk::P1, savannah_lions());
    let bears = lk::obj(&e, lk::P1, grizzly_bears());

    lk::pass_once(&mut e);
    lk::float(&mut e, lk::P1, &[(ManaColor::White, 1)]);
    cast_with_floating(&mut e, lk::P1, swords_to_plowshares());
    let Pending::ChooseTargets { options, .. } = e.pending().clone() else {
        panic!("expected target choice, got {:?}", e.pending());
    };
    assert!(!options.contains(&hand));
    assert!(options.contains(&zombies));
    lk::aim(&mut e, &[zombies], &[]);
    lk::settle(&mut e);

    let blocks = lk::attack(&mut e, &[hand]);
    assert!(!lk::may_block(&blocks, lions, hand));
    assert!(lk::may_block(&blocks, bears, hand));
    lk::block(&mut e, &[(bears, hand)]);
    lk::settle(&mut e);
    assert_eq!(pt(&e, hand), (3, 3));
    lk::through_combat(&mut e);
    assert!(on_battlefield(&e, lk::P0, hand_of_cruelty()).is_some());
    assert!(in_graveyard(&e, lk::P1, grizzly_bears()).is_some());
}
