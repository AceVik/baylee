//! Radiant Grace: the enchanted creature dead, the card returns as a Curse on
//! an opponent.

use super::*;
use baylee_card_testkit::card_tests::legends_kit as kit;
use baylee_core::generated::index;
use kit::{P0, P1};

fn card() -> CardIndex {
    card_index("93cddbad-92ef-4b30-a0e7-981aee714bce")
}

/// "Enchanted creature gets +1/+0 and has vigilance. When enchanted creature
/// dies, return this card to the battlefield transformed under your control
/// attached to target opponent." "Creatures enchanted player controls enter
/// tapped."
#[test]
fn it_returns_as_a_curse_that_taps_what_enters() {
    let (bears, ogre) = (index::GRIZZLY_BEARS, index::GRAY_OGRE);
    let mut e = kit::game_now(SEED, &[bears], &[], &[card(), bears], &[ogre]);
    let host = kit::obj(&e, P0, bears);
    let grace = in_hand(&e, P0, card()).unwrap();
    kit::float(&mut e, P0, &[(ManaColor::White, 1)]);
    kit::cast_at(&mut e, P0, card(), &[host], &[]);
    assert_eq!(pt(&e, host), (3, 2));
    bury(&mut e, &[host]);
    kit::pass_once(&mut e);
    kit::resolve_with(&mut e, &[]);
    let curse = e.state().object(grace).unwrap();
    assert_eq!((curse.zone, curse.controller), (Zone::Battlefield, P0));
    assert_eq!((curse.attached_player(), curse.face_index), (Some(P1), 1));
    kit::next_main(&mut e, P1);
    kit::float(&mut e, P1, &[(ManaColor::Red, 3)]);
    kit::cast_at(&mut e, P1, ogre, &[], &[]);
    assert!(kit::tapped(&e, kit::obj(&e, P1, ogre)));
    kit::next_main(&mut e, P0);
    kit::float(&mut e, P0, &[(ManaColor::Green, 2)]);
    kit::cast_at(&mut e, P0, bears, &[], &[]);
    assert!(!kit::tapped(&e, kit::obj(&e, P0, bears)), "yours don't");
}
