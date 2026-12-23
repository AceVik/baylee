//! Mul Daya Channelers: 5/5 under a creature, two mana under a land.

use super::*;
use baylee_card_testkit::card_tests::legends_kit as kit;
use baylee_core::generated::index;
use kit::{P0, P1};

fn card() -> CardIndex {
    card_index("d3daca53-d40e-4537-a16a-f1e97333bc87")
}

/// The card on top decides, and the next one decides anew.
#[test]
fn the_top_card_decides() {
    let mut e = kit::game_now(SEED, &[card()], &[], &[], &[]);
    let elf = kit::obj(&e, P0, card());
    let offers = |e: &Engine<RegistryLookup>| match e.pending() {
        Pending::Priority { legal, .. } => legal.mana_abilities.contains(&elf),
        other => panic!("nobody is asked: {other:?}"),
    };
    kit::put_on_top(&mut e, P0, index::HILL_GIANT);
    kit::pass_once(&mut e);
    pass_until(
        &mut e,
        |e| matches!(e.pending(), Pending::Priority { player, .. } if *player == P0),
    );
    assert_eq!(pt(&e, elf), (5, 5));
    assert!(!offers(&e), "no land on top");
    kit::put_on_top(&mut e, P0, index::FOREST);
    kit::pass_once(&mut e);
    pass_until(
        &mut e,
        |e| matches!(e.pending(), Pending::Priority { player, .. } if *player == P0),
    );
    assert_eq!(pt(&e, elf), (2, 2));
    assert!(offers(&e), "a land on top");
}
