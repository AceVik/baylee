//! `cards/sets/2006/src/tsp/crookclaw_transmuter.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;
use baylee_card_testkit::card_tests::legends_kit as lk;
use baylee_core::generated::index;

fn crookclaw_transmuter() -> CardIndex {
    card_index("53501112-bcdb-4bb5-9fd3-674cdba91951")
}

#[test]
fn crookclaw_transmuter_flashes_and_switches_target_pt_until_eot() {
    let mut e = lk::game(
        SEED,
        &[index::SAVANNAH_LIONS],
        &[],
        &[crookclaw_transmuter()],
        &[],
    );
    let lions = lk::obj(&e, lk::P0, index::SAVANNAH_LIONS);
    assert_eq!(pt(&e, lions), (2, 1));

    reach_their_main_phase(&mut e, lk::P1);
    e.apply(lk::P1, PlayerAction::PassPriority).unwrap();
    lk::float(&mut e, lk::P0, &[(ManaColor::Blue, 4)]);
    cast_with_floating(&mut e, lk::P0, crookclaw_transmuter());
    pass_until(&mut e, |e| {
        matches!(e.pending(), Pending::ChooseTargets { .. })
    });
    lk::aim(&mut e, &[lions], &[]);
    lk::settle(&mut e);

    let transmuter = lk::obj(&e, lk::P0, crookclaw_transmuter());
    assert_eq!(pt(&e, transmuter), (3, 1));
    assert!(keywords(&e, transmuter).contains(KeywordSet::FLYING));
    assert_eq!(pt(&e, lions), (1, 2));

    reach_their_main_phase(&mut e, lk::P0);
    assert_eq!(pt(&e, lions), (2, 1), "switch wore off at end of turn");
}
