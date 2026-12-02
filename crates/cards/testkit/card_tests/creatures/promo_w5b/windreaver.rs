//! `crates/cards/sets/2006/src/dis/windreaver.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;
use baylee_card_testkit::card_tests::legends_kit as lk;
use baylee_core::generated::index;

fn windreaver() -> CardIndex {
    card_index("d6b6c27e-8028-49b1-90c6-ae0907159f85")
}

/// Windreaver ({3}{W}{U} 1/3 Elemental):
/// "Flying."
/// "{W}: This creature gains vigilance until end of turn."
/// "{W}: This creature gets +0/+1 until end of turn."
/// "{U}: Switch this creature's power and toughness until end of turn."
/// "{U}: Return this creature to its owner's hand."
#[test]
fn windreaver_exercises_vigilance_toughness_pump_pt_switch_and_self_bounce() {
    let mut e = lk::game(SEED, &[windreaver()], &[index::GRIZZLY_BEARS], &[], &[]);
    let reaver = lk::obj(&e, lk::P0, windreaver());
    let bears = lk::obj(&e, lk::P1, index::GRIZZLY_BEARS);
    assert_eq!(pt(&e, reaver), (1, 3));

    lk::float(
        &mut e,
        lk::P0,
        &[(ManaColor::White, 2), (ManaColor::Blue, 2)],
    );
    // Ability 0: Vigilance; Ability 1: +0/+1 (1/4); Ability 2: switch P/T (4/1).
    lk::use_ability(&mut e, lk::P0, windreaver(), 0, &[], &[]);
    lk::use_ability(&mut e, lk::P0, windreaver(), 1, &[], &[]);
    lk::use_ability(&mut e, lk::P0, windreaver(), 2, &[], &[]);

    assert!(keywords(&e, reaver).contains(KeywordSet::VIGILANCE));
    assert_eq!(pt(&e, reaver), (4, 1));

    let offer = lk::attack(&mut e, &[reaver]);
    assert!(
        !lk::tapped(&e, reaver),
        "Vigilance keeps Windreaver untapped"
    );
    assert!(!lk::may_block(&offer, bears, reaver), "Flying evades Bears");
    lk::block(&mut e, &[]);
    lk::through_combat(&mut e);
    assert_eq!(lk::life(&e, lk::P1), 16, "4/1 dealt 4 damage");

    // Ability 3: {U} returns Windreaver to its owner's hand.
    lk::float(&mut e, lk::P0, &[(ManaColor::Blue, 1)]);
    lk::use_ability(&mut e, lk::P0, windreaver(), 3, &[], &[]);
    assert_eq!(lk::zone_of(&e, reaver), Zone::Hand);
}
