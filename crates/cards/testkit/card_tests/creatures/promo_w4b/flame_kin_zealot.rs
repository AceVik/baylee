//! `crates/cards/sets/2005/src/rav/flame_kin_zealot.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;
use baylee_card_testkit::card_tests::legends_kit as lk;
use baylee_core::generated::index;

fn flame_kin_zealot() -> CardIndex {
    card_index("4af23012-16eb-47be-b666-3e536d8f6c1b")
}

/// Flame-Kin Zealot ({1}{R}{R}{W} 2/2 Elemental Berserker):
/// "When this creature enters, creatures you control get +1/+1 and gain haste
/// until end of turn."
#[test]
fn flame_kin_zealot_pumps_and_gives_haste_to_your_creatures_until_eot() {
    let mut e = lk::game(
        SEED,
        &[index::GRIZZLY_BEARS],
        &[index::SCATHE_ZOMBIES],
        &[flame_kin_zealot()],
        &[],
    );
    let bears = lk::obj(&e, lk::P0, index::GRIZZLY_BEARS);
    let zombies = lk::obj(&e, lk::P1, index::SCATHE_ZOMBIES);

    lk::float(
        &mut e,
        lk::P0,
        &[
            (ManaColor::Red, 2),
            (ManaColor::White, 1),
            (ManaColor::Colorless, 1),
        ],
    );
    lk::cast_at(&mut e, lk::P0, flame_kin_zealot(), &[], &[]);
    let zealot = lk::obj(&e, lk::P0, flame_kin_zealot());

    assert_eq!(pt(&e, zealot), (3, 3));
    assert_eq!(pt(&e, bears), (3, 3));
    assert!(keywords(&e, zealot).contains(KeywordSet::HASTE));
    assert!(keywords(&e, bears).contains(KeywordSet::HASTE));
    assert_eq!(pt(&e, zombies), (2, 2), "opponent's creatures unaffected");
    assert!(!keywords(&e, zombies).contains(KeywordSet::HASTE));

    // Haste allows Flame-Kin Zealot to attack on the turn it entered.
    lk::attack(&mut e, &[zealot, bears]);
    lk::block(&mut e, &[]);
    lk::through_combat(&mut e);
    assert_eq!(lk::life(&e, lk::P1), 14, "3 + 3 = 6 damage");

    reach_their_main_phase(&mut e, lk::P1);
    assert_eq!(pt(&e, zealot), (2, 2));
    assert_eq!(pt(&e, bears), (2, 2));
    assert!(!keywords(&e, zealot).contains(KeywordSet::HASTE));
}
