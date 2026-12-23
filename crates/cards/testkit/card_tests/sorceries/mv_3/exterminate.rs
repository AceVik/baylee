//! Exterminate!: replicated by tapping Daleks, each copy with a target of its
//! own.

use super::*;
use baylee_card_testkit::card_tests::cost_kit as pay;
use baylee_card_testkit::card_tests::legends_kit as kit;
use baylee_core::generated::index;
use kit::{P0, P1};

fn card() -> CardIndex {
    card_index("90b540ab-b05a-4d29-b896-7ff5da0b101d")
}

/// "Replicate—Tap an untapped Dalek you control": one copy for each, and
/// "you may choose new targets for the copies".
#[test]
fn a_tapped_dalek_makes_a_copy() {
    let dalek = index::DALEK_DRONE;
    let board = [dalek, index::GRIZZLY_BEARS];
    let foes = [index::HILL_GIANT, gray_ogre()];
    let mut e = kit::game_now(SEED, &board, &foes, &[card()], &[]);
    let drone = kit::obj(&e, P0, dalek);
    let (giant, ogre) = (kit::obj(&e, P1, foes[0]), kit::obj(&e, P1, foes[1]));
    kit::float(&mut e, P0, &[(ManaColor::Black, 3)]);
    let before = kit::life(&e, P1);
    let spell = pay::cast_as(&mut e, P0, card(), CastModeKind::Normal);
    let (_, prompt, count, options) = pay::asked(&e);
    assert_eq!((prompt, count), (ChoicePrompt::CostTap, (0, 1)));
    assert_eq!(options, [drone], "a Bear is no Dalek");
    kit::choose(&mut e, &[drone]);
    kit::aim(&mut e, &[giant], &[]);
    pay::is_cast(&e, P0, spell);
    assert!(kit::tapped(&e, drone));
    pass_until(&mut e, |e| {
        matches!(e.pending(), Pending::ChooseTargets { .. })
    });
    kit::aim(&mut e, &[ogre], &[]);
    kit::settle(&mut e);
    assert_eq!(kit::zone_of(&e, giant), Zone::Graveyard);
    assert_eq!(kit::zone_of(&e, ogre), Zone::Graveyard);
    assert_eq!(kit::life(&e, P1), before - 6, "3 for each creature");
}

/// "Its controller loses 3 life": yours, when the creature was yours.
#[test]
fn the_creatures_controller_pays() {
    let mut e = kit::game_now(SEED, &[index::GRIZZLY_BEARS], &[], &[card()], &[]);
    let bears = kit::obj(&e, P0, index::GRIZZLY_BEARS);
    kit::float(&mut e, P0, &[(ManaColor::Black, 3)]);
    let (you, they) = (kit::life(&e, P0), kit::life(&e, P1));
    kit::cast_at(&mut e, P0, card(), &[bears], &[]);
    kit::settle(&mut e);
    assert_eq!(kit::zone_of(&e, bears), Zone::Graveyard);
    assert_eq!((kit::life(&e, P0), kit::life(&e, P1)), (you - 3, they));
}
