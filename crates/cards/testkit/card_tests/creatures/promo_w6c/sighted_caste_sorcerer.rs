//! `cards/sets/2008/src/ala/sighted_caste_sorcerer.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;
use baylee_card_testkit::card_tests::legends_kit as lk;

fn sighted_caste_sorcerer() -> CardIndex {
    card_index("f9921c9e-3248-488d-ad7b-8b064c5387e7")
}

#[test]
fn sighted_caste_sorcerer_exalts_and_gains_shroud_until_eot() {
    let mut e = lk::game(SEED, &[sighted_caste_sorcerer()], &[], &[], &[]);
    let sorc = lk::obj(&e, lk::P0, sighted_caste_sorcerer());

    lk::float(&mut e, lk::P0, &[(ManaColor::Blue, 1)]);
    activate(&mut e, lk::P0, sighted_caste_sorcerer(), 1);
    lk::settle(&mut e);
    assert!(keywords(&e, sorc).contains(KeywordSet::SHROUD));

    let _ = lk::attack(&mut e, &[sorc]);
    assert_eq!(pt(&e, sorc), (2, 2), "exalted triggers even with shroud");
    lk::block(&mut e, &[]);
    lk::through_combat(&mut e);
    assert_eq!(lk::life(&e, lk::P1), 18);

    reach_their_main_phase(&mut e, lk::P1);
    assert!(!keywords(&e, sorc).contains(KeywordSet::SHROUD));
}
