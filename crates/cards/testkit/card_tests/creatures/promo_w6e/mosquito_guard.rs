//! `crates/cards/sets/2008/src/mor/mosquito_guard.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;

fn mosquito_guard() -> CardIndex {
    card_index("6beaeec2-b4e9-4904-b817-c0118549d4a9")
}

#[test]
fn mosquito_guard_has_first_strike_and_reinforces_from_hand() {
    let (mut e, p0, _p1) = cr_start(
        Duel::new(SEED, plains())
            .battlefield(0, &[mosquito_guard(), gray_ogre()])
            .hand(0, &[mosquito_guard()]),
    );
    let bf_guard = on_battlefield(&e, p0, mosquito_guard()).expect("Guard");
    let ogre = on_battlefield(&e, p0, gray_ogre()).expect("Ogre");
    assert!(keywords(&e, bf_guard).contains(KeywordSet::FIRST_STRIKE));

    let hand_guard = in_hand(&e, p0, mosquito_guard()).expect("hand Guard");
    float_all_mana(&mut e, p0, 2);
    activate(&mut e, p0, mosquito_guard(), 0);
    choose_targets(&mut e, p0, vec![ogre], vec![]);
    pass_until(&mut e, stack_is_empty);

    assert_eq!(
        e.state().object(hand_guard).expect("discarded").zone,
        Zone::Graveyard
    );
    assert_eq!(counters_on(&e, ogre, CounterKind::P1P1), 1);
    assert_eq!(pt(&e, ogre), (3, 3));
}
