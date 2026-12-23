//! Clement: sends the smaller ones home, and lives on green and blue.

use super::*;
use baylee_card_testkit::card_tests::legends_kit as kit;
use baylee_core::generated::index;
use kit::P0;

const CLEMENT: CardIndex = index::CLEMENT_THE_WORRYWORT;
const BEARS: CardIndex = index::GRIZZLY_BEARS;
const ELVES: CardIndex = index::LLANOWAR_ELVES;

/// "Return up to one target creature you control with lesser mana value to its
/// owner's hand": the Elves under the Bears, and neither the Bears themselves,
/// nor Clement, nor the Elves of the other side.
#[test]
fn only_a_smaller_creature_goes_home() {
    let mut e = kit::game_now(SEED, &[CLEMENT, ELVES], &[ELVES], &[BEARS], &[]);
    let elves = kit::obj(&e, P0, ELVES);
    kit::float(&mut e, P0, &[(ManaColor::Green, 2)]);
    e.apply(
        P0,
        PlayerAction::CastSpell {
            card: in_hand(&e, P0, BEARS).unwrap(),
        },
    )
    .unwrap();
    assert_eq!(pass_until_targets(&mut e, P0), vec![elves]);
    kit::aim(&mut e, &[elves], &[]);
    kit::settle(&mut e);
    assert_eq!(kit::zone_of(&e, elves), Zone::Hand);
}

/// "Frogs you control have "{T}: Add {G} or {U}. Spend this mana only to cast
/// a creature spell."": Clement is a Frog, and pays for Elves but not for an
/// instant of either color.
#[test]
fn a_frog_pays_for_creatures_only() {
    let hand = [ELVES, index::GIANT_GROWTH, index::UNSUMMON];
    let e = kit::game_now(SEED, &[CLEMENT], &[], &hand, &[]);
    assert!(kit::castable(&e, P0, ELVES));
    assert!(!kit::castable(&e, P0, index::GIANT_GROWTH));
    assert!(!kit::castable(&e, P0, index::UNSUMMON));
}
