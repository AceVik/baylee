//! `crates/cards/sets/2008/src/mor/stonehewer_giant.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;

fn stonehewer_giant() -> CardIndex {
    card_index("b3d99ea0-d61f-4394-8913-b4057c38ff3e")
}

fn short_sword() -> CardIndex {
    card_index("e842a4e5-ea0b-43ae-9ed8-93e30f4e7b8a")
}

#[test]
fn stonehewer_giant_searches_and_attaches_equipment() {
    let (mut e, p0, _p1) = cr_start(
        Duel::new(SEED, plains())
            .battlefield(0, &[stonehewer_giant()])
            .hand(0, &[short_sword()]),
    );
    let giant = on_battlefield(&e, p0, stonehewer_giant()).expect("Stonehewer");
    assert!(keywords(&e, giant).contains(KeywordSet::VIGILANCE));
    let sword = hand_to_library_top(&mut e, p0, short_sword());

    float_all_mana(&mut e, p0, 2);
    activate(&mut e, p0, stonehewer_giant(), 0);
    pass_until(&mut e, |eng| {
        matches!(eng.pending(), Pending::ChooseCards { .. })
    });
    choose_objects(&mut e, p0, vec![sword]);
    pass_until(&mut e, |eng| {
        matches!(eng.pending(), Pending::ChooseCards { .. })
    });
    choose_objects(&mut e, p0, vec![giant]);
    pass_until(&mut e, stack_is_empty);

    assert_eq!(
        e.state().object(sword).expect("in play").zone,
        Zone::Battlefield
    );
    assert_eq!(
        e.state().object(sword).expect("attached").attached_to,
        Some(giant)
    );
    assert_eq!(pt(&e, giant), (5, 5));
}
