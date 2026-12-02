//! Leonin Battlemage — {3}{W} — Creature — Cat Wizard (2/3)
//! "{T}: Target creature gets +1/+1 until end of turn.
//!  Whenever you cast a spell, you may untap this creature."

#[allow(clippy::wildcard_imports)]
use super::*;
use baylee_card_testkit::card_tests::legends_kit as lk;

fn leonin_battlemage() -> CardIndex {
    card_index("7c0e4731-d384-4f63-a36c-b571d8f79922")
}

fn ornithopter() -> CardIndex {
    card_index("a3a98bc9-caa0-49b7-951c-fe4e4f54e4ba")
}

#[test]
fn leonin_battlemage_pumps_and_may_untap_on_your_spells_only() {
    let mut e = lk::game(
        15,
        &[leonin_battlemage(), grizzly_bears()],
        &[],
        &[ornithopter()],
        &[ornithopter()],
    );
    let mage = lk::obj(&e, lk::P0, leonin_battlemage());
    let bears = lk::obj(&e, lk::P0, grizzly_bears());

    lk::use_ability(&mut e, lk::P0, leonin_battlemage(), 1, &[bears], &[]);
    assert!(lk::tapped(&e, mage));
    assert_eq!(pt(&e, bears), (3, 3));

    cast_with_floating(&mut e, lk::P0, ornithopter());
    pass_until(&mut e, |e| matches!(e.pending(), Pending::YesNo { .. }));
    lk::yes_no(&mut e, true);
    lk::settle(&mut e);
    assert!(!lk::tapped(&e, mage));

    lk::use_ability(&mut e, lk::P0, leonin_battlemage(), 1, &[bears], &[]);
    assert!(lk::tapped(&e, mage));
    assert_eq!(pt(&e, bears), (4, 4));

    reach_their_main_phase(&mut e, lk::P1);
    assert_eq!(pt(&e, bears), (2, 2));
    assert!(lk::tapped(&e, mage));

    cast_with_floating(&mut e, lk::P1, ornithopter());
    lk::settle(&mut e);
    assert!(lk::tapped(&e, mage));
}
