//! Akuta, Born of Ash — {2}{B}{B} — Legendary Creature — Spirit (3/2)
//! "Haste; At the beginning of your upkeep, if you have more cards in hand than each
//!  opponent, you may sacrifice a Swamp. If you do, return Akuta from your graveyard to
//!  the battlefield."

#[allow(clippy::wildcard_imports)]
use super::*;
use baylee_card_testkit::card_tests::legends_kit as lk;

fn akuta_born_of_ash() -> CardIndex {
    card_index("29169659-309f-4e1c-86ba-1d36420ed41e")
}

#[test]
fn akuta_returns_from_graveyard_at_upkeep_with_strictly_more_cards_and_has_haste() {
    let mut e = lk::game(
        2,
        &[swamp()],
        &[],
        &[akuta_born_of_ash(), plains(), mountain()],
        &[],
    );
    _ = hand_to_graveyard(&mut e, lk::P0, akuta_born_of_ash());

    reach_their_main_phase(&mut e, lk::P1);
    pass_until(&mut e, |e| matches!(e.pending(), Pending::YesNo { .. }));
    lk::yes_no(&mut e, true);
    pass_until(&mut e, |e| {
        matches!(e.pending(), Pending::ChooseCards { .. })
    });
    let swp = lk::obj(&e, lk::P0, swamp());
    e.apply(lk::P0, PlayerAction::ChooseObjects { objects: vec![swp] })
        .unwrap();
    pass_until(&mut e, |e| {
        e.state().turn.active == lk::P0
            && matches!(e.state().turn.phase, Phase::FirstMain)
            && matches!(e.pending(), Pending::Priority { .. })
    });

    let akuta = lk::obj(&e, lk::P0, akuta_born_of_ash());
    assert!(in_graveyard(&e, lk::P0, swamp()).is_some());
    assert!(keywords(&e, akuta).contains(KeywordSet::HASTE));
    let _ = lk::attack(&mut e, &[akuta]);
    lk::block(&mut e, &[]);
    lk::through_combat(&mut e);
    assert_eq!(lk::life(&e, lk::P1), 17);
}

#[test]
fn akuta_does_not_trigger_when_not_holding_more_cards_than_opponent() {
    let mut e = lk::game(
        3,
        &[swamp()],
        &[],
        &[akuta_born_of_ash(), plains()],
        &[island(), forest()],
    );
    _ = hand_to_graveyard(&mut e, lk::P0, akuta_born_of_ash());

    reach_their_main_phase(&mut e, lk::P1);
    reach_their_main_phase(&mut e, lk::P0);

    assert!(in_graveyard(&e, lk::P0, akuta_born_of_ash()).is_some());
    assert!(on_battlefield(&e, lk::P0, swamp()).is_some());
}
