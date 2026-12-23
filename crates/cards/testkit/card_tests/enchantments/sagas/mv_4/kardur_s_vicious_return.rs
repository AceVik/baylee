//! Kardur's Vicious Return, played: a sacrifice burns, all discard, and the creature comes back.

use super::*;
use baylee_card_testkit::card_tests::legends_kit as kit;
use kit::{P0, P1};

fn card() -> CardIndex {
    card_index("6ca1d5ca-cc97-4783-9c0a-f47097f35ba8")
}

#[test]
fn the_three_chapters_run_in_order() {
    let mut e = kit::game_now(
        SEED,
        &[gray_ogre()],
        &[serra_angel()],
        &[card(), plains()],
        &[plains()],
    );
    let ogre = kit::obj(&e, P0, gray_ogre());
    let angel = kit::obj(&e, P1, serra_angel());
    let mine = in_hand(&e, P0, plains()).unwrap();
    let theirs = in_hand(&e, P1, plains()).unwrap();
    kit::float(&mut e, P0, &[(ManaColor::Black, 3), (ManaColor::Red, 1)]);
    cast_with_floating(&mut e, P0, card());
    kit::resolve_with(&mut e, &[ogre, angel]);
    assert_eq!(kit::zone_of(&e, ogre), Zone::Graveyard);
    assert_eq!(kit::damage_on(&e, angel), 3);

    pass_until(&mut e, |e| e.state().turn.active == P1);
    pass_until(&mut e, |e| {
        matches!(e.pending(), Pending::ChooseCards { .. }) && e.state().turn.active == P0
    });
    kit::resolve_with(&mut e, &[mine, theirs]);
    assert_eq!(kit::zone_of(&e, mine), Zone::Graveyard);
    assert_eq!(kit::zone_of(&e, theirs), Zone::Graveyard);

    pass_until(&mut e, |e| e.state().turn.active == P1);
    pass_until(&mut e, |e| {
        matches!(e.pending(), Pending::ChooseTargets { .. }) && e.state().turn.active == P0
    });
    kit::resolve_with(&mut e, &[ogre]);
    let back = kit::obj(&e, P0, gray_ogre());
    assert_eq!(pt(&e, back), (3, 3), "a 2/2 with a counter");
    assert!(keywords(&e, back).contains(baylee_cards_dsl::KeywordSet::HASTE));
    pass_until(&mut e, |e| e.state().turn.active == P1);
    assert!(
        keywords(&e, back).contains(baylee_cards_dsl::KeywordSet::HASTE),
        "until your next turn"
    );
    pass_until(&mut e, |e| e.state().turn.active == P0);
    assert!(!keywords(&e, back).contains(baylee_cards_dsl::KeywordSet::HASTE));
}

#[test]
fn nothing_sacrificed_nothing_burnt() {
    let mut e = kit::game_now(SEED, &[gray_ogre()], &[], &[card()], &[]);
    kit::float(&mut e, P0, &[(ManaColor::Black, 3), (ManaColor::Red, 1)]);
    cast_with_floating(&mut e, P0, card());
    assert_eq!(kit::until_asked(&mut e), P0);
    kit::yes_no(&mut e, false);
    assert!(stack_is_empty(&e), "no trigger follows a refusal");
    assert_eq!((kit::life(&e, P0), kit::life(&e, P1)), (20, 20));
}
