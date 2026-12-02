//! Tidewater Minion — {3}{U}{U} — Creature — Elemental Minion (4/4)
//! "Defender; {4}: This creature loses defender until end of turn.
//!  {T}: Untap target permanent."

#[allow(clippy::wildcard_imports)]
use super::*;
use baylee_card_testkit::card_tests::legends_kit as lk;

fn tidewater_minion() -> CardIndex {
    card_index("80b4a9f7-008d-4979-a3df-7637fae68167")
}

#[test]
fn tidewater_minion_loses_defender_until_eot_and_untaps_target_permanent() {
    let mut e = lk::game(48, &[tidewater_minion(), forest()], &[], &[], &[]);
    let minion = lk::obj(&e, lk::P0, tidewater_minion());
    let fst = lk::obj(&e, lk::P0, forest());
    assert!(keywords(&e, minion).contains(KeywordSet::DEFENDER));

    activate(&mut e, lk::P0, forest(), 0);
    assert!(lk::tapped(&e, fst));
    lk::use_ability(&mut e, lk::P0, tidewater_minion(), 1, &[fst], &[]);
    assert!(!lk::tapped(&e, fst));
    assert!(lk::tapped(&e, minion));

    reach_their_main_phase(&mut e, lk::P1);
    reach_their_main_phase(&mut e, lk::P0);
    lk::float(&mut e, lk::P0, &[(ManaColor::Colorless, 4)]);
    lk::use_ability(&mut e, lk::P0, tidewater_minion(), 0, &[], &[]);
    assert!(!keywords(&e, minion).contains(KeywordSet::DEFENDER));

    let _ = lk::attack(&mut e, &[minion]);
    lk::block(&mut e, &[]);
    lk::through_combat(&mut e);
    assert_eq!(lk::life(&e, lk::P1), 16);

    reach_their_main_phase(&mut e, lk::P1);
    assert!(keywords(&e, minion).contains(KeywordSet::DEFENDER));
}
