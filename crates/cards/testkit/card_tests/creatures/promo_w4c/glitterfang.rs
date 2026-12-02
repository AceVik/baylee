//! Glitterfang — {R} — Creature — Spirit (1/1)
//! "Haste; At the beginning of the end step, return this creature to its owner's hand."

#[allow(clippy::wildcard_imports)]
use super::*;
use baylee_card_testkit::card_tests::legends_kit as lk;

fn glitterfang() -> CardIndex {
    card_index("226dca3d-9da3-4c3f-89d0-67264fd19c51")
}

#[test]
fn glitterfang_has_haste_and_bounces_at_the_beginning_of_the_end_step() {
    let mut e = lk::game(23, &[], &[], &[glitterfang()], &[]);
    lk::float(&mut e, lk::P0, &[(ManaColor::Red, 1)]);
    cast_with_floating(&mut e, lk::P0, glitterfang());
    lk::settle(&mut e);
    let fang = lk::obj(&e, lk::P0, glitterfang());
    assert!(keywords(&e, fang).contains(KeywordSet::HASTE));

    let _ = lk::attack(&mut e, &[fang]);
    lk::block(&mut e, &[]);
    lk::through_combat(&mut e);
    assert_eq!(lk::life(&e, lk::P1), 19);
    assert!(on_battlefield(&e, lk::P0, glitterfang()).is_some());

    reach_their_main_phase(&mut e, lk::P1);
    assert!(on_battlefield(&e, lk::P0, glitterfang()).is_none());
    assert!(in_hand(&e, lk::P0, glitterfang()).is_some());
}
