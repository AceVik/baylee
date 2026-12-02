//! `cards/sets/2006/src/tsp/celestial_crusader.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;
use baylee_card_testkit::card_tests::legends_kit as lk;
use baylee_core::generated::index;

fn celestial_crusader() -> CardIndex {
    card_index("af06a811-7a57-4f68-9d87-7903e043f36d")
}

#[test]
fn celestial_crusader_flashes_with_split_second_and_buffs_other_white_creatures() {
    let mut e = lk::game(
        SEED,
        &[serra_angel(), grizzly_bears()],
        &[index::SAVANNAH_LIONS, index::VISCERA_SEER, mountain()],
        &[celestial_crusader()],
        &[lightning_bolt()],
    );
    let p0_angel = lk::obj(&e, lk::P0, serra_angel());
    let p0_bear = lk::obj(&e, lk::P0, grizzly_bears());
    let p1_lions = lk::obj(&e, lk::P1, index::SAVANNAH_LIONS);

    reach_their_main_phase(&mut e, lk::P1);
    e.apply(lk::P1, PlayerAction::PassPriority).unwrap();
    lk::float(&mut e, lk::P0, &[(ManaColor::White, 4)]);
    lk::float(&mut e, lk::P1, &[(ManaColor::Red, 1)]);
    cast_with_floating(&mut e, lk::P0, celestial_crusader());
    e.apply(lk::P0, PlayerAction::PassPriority).unwrap();

    // While Celestial Crusader is on the stack, split second locks spells & non-mana abilities.
    let Pending::Priority { player, legal, .. } = e.pending().clone() else {
        panic!("expected P1 priority under split second");
    };
    assert_eq!(player, lk::P1);
    assert!(legal.castable.is_empty());
    assert!(legal.abilities.is_empty());
    assert!(!legal.mana_abilities.is_empty());

    lk::settle(&mut e);
    let crusader = lk::obj(&e, lk::P0, celestial_crusader());
    assert!(keywords(&e, crusader).contains(KeywordSet::FLYING));
    assert_eq!(pt(&e, crusader), (2, 2), "does not buff itself");
    assert_eq!(pt(&e, p0_angel), (5, 5), "your white creature gets +1/+1");
    assert_eq!(pt(&e, p1_lions), (3, 2), "their white creature gets +1/+1");
    assert_eq!(pt(&e, p0_bear), (2, 2), "nonwhite creature unchanged");
}
