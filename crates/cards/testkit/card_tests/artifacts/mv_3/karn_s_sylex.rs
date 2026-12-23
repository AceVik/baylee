//! Karn's Sylex: it enters tapped, life pays for nothing but mana abilities,
//! and {X} sweeps the board at sorcery speed.

use super::*;
use baylee_card_testkit::card_tests::legends_kit as kit;
use baylee_core::generated::index;
use baylee_engine::turn::Step;
use kit::{P0, P1};

fn card() -> CardIndex {
    card_index("c5e817f9-a003-45b5-8e16-1746e6096166")
}

#[test]
fn it_enters_tapped() {
    let mut e = kit::game_now(SEED, &[], &[], &[card()], &[]);
    kit::float(&mut e, P0, &[(ManaColor::Colorless, 3)]);
    kit::cast_at(&mut e, P0, card(), &[], &[]);
    assert!(kit::tapped(&e, kit::obj(&e, P0, card())));
}

/// "Players can't pay life to cast spells or to activate abilities that aren't
/// mana abilities": Phyrexian mana needs its colour, a fetch land is stuck, and
/// Mana Confluence works.
#[test]
fn life_pays_only_for_mana_abilities() {
    let own = [index::MANA_CONFLUENCE, index::POLLUTED_DELTA];
    let hand = [index::MUTAGENIC_GROWTH, card()];
    let mut e = kit::game_now(SEED, &own, &[], &hand, &[]);
    assert!(kit::castable(&e, P0, index::MUTAGENIC_GROWTH));
    assert!(kit::offered(&e, index::POLLUTED_DELTA, P0, 0));
    kit::float(&mut e, P0, &[(ManaColor::Colorless, 3)]);
    kit::cast_at(&mut e, P0, card(), &[], &[]);
    assert!(!kit::castable(&e, P0, index::MUTAGENIC_GROWTH));
    assert!(!kit::offered(&e, index::POLLUTED_DELTA, P0, 0));
    assert!(kit::offered(&e, index::MANA_CONFLUENCE, P0, 0));
    kit::float(&mut e, P0, &[(ManaColor::Green, 1)]);
    assert!(kit::castable(&e, P0, index::MUTAGENIC_GROWTH), "{{G}} pays");
}

/// "Destroy each nonland permanent with mana value X or less."
#[test]
fn x_sweeps_what_costs_that_much() {
    let theirs = [index::GRAY_OGRE, index::HILL_GIANT, index::FOREST];
    let mut e = kit::game_now(SEED, &[card(), index::GRIZZLY_BEARS], &theirs, &[], &[]);
    let sylex = kit::obj(&e, P0, card());
    let bears = kit::obj(&e, P0, index::GRIZZLY_BEARS);
    let ogre = kit::obj(&e, P1, index::GRAY_OGRE);
    let giant = kit::obj(&e, P1, index::HILL_GIANT);
    let forest = kit::obj(&e, P1, index::FOREST);
    kit::float(&mut e, P0, &[(ManaColor::Colorless, 3)]);
    activate(&mut e, P0, card(), 1);
    let Pending::ChooseNumber { player: P0, .. } = e.pending().clone() else {
        panic!("X is asked for, got {:?}", e.pending())
    };
    e.apply(P0, PlayerAction::ChooseNumber(3)).unwrap();
    assert_eq!(kit::zone_of(&e, sylex), Zone::Exile, "a cost");
    kit::settle(&mut e);
    for (id, zone) in [
        (bears, Zone::Graveyard),
        (ogre, Zone::Graveyard),
        (giant, Zone::Battlefield),
        (forest, Zone::Battlefield),
    ] {
        assert_eq!(kit::zone_of(&e, id), zone);
    }
}

/// "Activate only as a sorcery."
#[test]
fn it_waits_for_a_main_phase() {
    let mut e = kit::game_now(SEED, &[card()], &[], &[], &[]);
    assert!(kit::offered(&e, card(), P0, 1));
    kit::to_step(&mut e, P0, Step::End);
    assert!(!kit::offered(&e, card(), P0, 1));
}
