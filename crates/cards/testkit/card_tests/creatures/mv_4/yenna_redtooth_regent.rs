//! Yenna, Redtooth Regent: one Crusade is copied, two Bad Moons are not.

use super::*;
use baylee_card_testkit::card_tests::legends_kit as kit;
use baylee_core::generated::index;
use kit::{P0, P1};

fn card() -> CardIndex {
    card_index("0adede77-5181-4190-8066-4797cefe0189")
}

/// "Choose target enchantment you control that doesn't have the same name as
/// another permanent you control": the pair is not offered. The Crusade's copy
/// is no Aura, so she stays tapped.
#[test]
fn only_a_name_she_has_once_is_copied() {
    let board = [card(), index::CRUSADE, index::BAD_MOON, index::BAD_MOON];
    let mut e = kit::game_now(SEED, &board, &[], &[], &[]);
    let crusade = kit::obj(&e, P0, index::CRUSADE);
    kit::float(&mut e, P0, &[(ManaColor::Colorless, 2)]);
    activate(&mut e, P0, card(), 0);
    let Pending::ChooseTargets { options, .. } = e.pending().clone() else {
        panic!("a target is chosen: {:?}", e.pending());
    };
    assert_eq!(options, vec![crusade]);
    kit::aim(&mut e, &[crusade], &[]);
    kit::settle(&mut e);
    assert_eq!(tokens_of(&e, P0).len(), 1);
    assert!(kit::tapped(&e, kit::obj(&e, P0, card())));
}

/// "If the token is an Aura, untap Yenna, then scry 2."
#[test]
fn an_aura_untaps_her() {
    let hand = [index::HOLY_STRENGTH];
    let mut e = kit::game_now(SEED, &[card()], &[], &hand, &[]);
    let yenna = kit::obj(&e, P0, card());
    kit::cast_at(&mut e, P0, index::HOLY_STRENGTH, &[yenna], &[]);
    let aura = kit::obj(&e, P0, index::HOLY_STRENGTH);
    kit::float(&mut e, P0, &[(ManaColor::Colorless, 2)]);
    activate(&mut e, P0, card(), 0);
    kit::aim(&mut e, &[aura], &[]);
    for _ in 0..8 {
        match e.pending() {
            Pending::Priority { .. } => kit::pass_once(&mut e),
            Pending::ChooseCards { .. } => kit::choose(&mut e, &[yenna]),
            _ => break,
        }
    }
    assert!(
        matches!(e.pending(), Pending::Arrange { .. }),
        "{:?}",
        e.pending()
    );
    assert!(!kit::tapped(&e, yenna));
    assert_eq!(tokens_of(&e, P0).len(), 1);
}
