//! Stinkweed Imp — {2}{B} — Creature — Imp (1/2)
//! "Flying; Whenever this creature deals combat damage to a creature, destroy that creature.
//!  Dredge 5"

#[allow(clippy::wildcard_imports)]
use super::*;
use baylee_card_testkit::card_tests::legends_kit as lk;

fn stinkweed_imp() -> CardIndex {
    card_index("e005bc76-4985-4ec6-b9f6-cf6d0d9f5df4")
}

#[test]
fn stinkweed_imp_destroys_combat_damage_victim_and_dredges_5() {
    let mut e = lk::game(41, &[stinkweed_imp()], &[shivan_dragon()], &[], &[]);
    let imp = lk::obj(&e, lk::P0, stinkweed_imp());
    let dragon = lk::obj(&e, lk::P1, shivan_dragon());
    assert!(keywords(&e, imp).contains(KeywordSet::FLYING));

    let _ = lk::attack(&mut e, &[imp]);
    lk::block(&mut e, &[(dragon, imp)]);
    lk::through_combat(&mut e);

    assert!(in_graveyard(&e, lk::P1, shivan_dragon()).is_some());
    let imp_gy = in_graveyard(&e, lk::P0, stinkweed_imp()).expect("Imp died");

    let lib_before = e.state().zones.list(ZoneLocation::Library(lk::P0)).len();
    reach_their_main_phase(&mut e, lk::P1);
    pass_until(&mut e, |e| {
        matches!(e.pending(), Pending::ChooseCards { .. })
    });
    e.apply(
        lk::P0,
        PlayerAction::ChooseObjects {
            objects: vec![imp_gy],
        },
    )
    .unwrap();
    pass_until(&mut e, |e| {
        e.state().turn.active == lk::P0 && matches!(e.state().turn.phase, Phase::FirstMain)
    });

    assert!(in_hand(&e, lk::P0, stinkweed_imp()).is_some());
    assert_eq!(
        e.state().zones.list(ZoneLocation::Library(lk::P0)).len(),
        lib_before - 5
    );
    assert_eq!(
        e.state().zones.list(ZoneLocation::Graveyard(lk::P0)).len(),
        5
    );
}
