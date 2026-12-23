//! Pale Wayfarer: the color is the choice of the target's controller, and
//! untapping pays.

use super::*;
use baylee_card_testkit::card_tests::legends_kit as kit;
use baylee_core::generated::index;
use kit::{P0, P1};

fn card() -> CardIndex {
    card_index("06b8acf2-3f2f-4e8f-9584-8d2ffa18a496")
}

/// The Wayfarer is tapped and aims at player 1's Giant: player 1 names the color.
#[test]
fn the_targets_controller_names_the_color() {
    let hand = [index::SHOCK];
    let mut e = kit::game_now(SEED, &[card()], &[index::HILL_GIANT], &hand, &[]);
    let wayfarer = kit::obj(&e, P0, card());
    let giant = kit::obj(&e, P1, index::HILL_GIANT);
    kit::float(&mut e, P0, &[(ManaColor::White, 4)]);
    assert!(!kit::offered(&e, card(), P0, 0), "it is untapped");
    kit::attack(&mut e, &[wayfarer]);
    kit::block(&mut e, &[]);
    assert!(kit::tapped(&e, wayfarer));
    kit::float(&mut e, P0, &[(ManaColor::White, 4)]);
    activate(&mut e, P0, card(), 0);
    kit::aim(&mut e, &[giant], &[]);
    assert!(!kit::tapped(&e, wayfarer), "untapping it is the cost");
    pass_until(&mut e, |e| {
        matches!(e.pending(), Pending::ChooseColor { .. })
    });
    let Pending::ChooseColor { player, .. } = e.pending().clone() else {
        unreachable!()
    };
    assert_eq!(player, P1);
    e.apply(P1, PlayerAction::ChooseColor(ManaColor::Red))
        .unwrap();
    kit::settle(&mut e);
    kit::float(&mut e, P0, &[(ManaColor::Red, 1)]);
    let shock = in_hand(&e, P0, index::SHOCK).unwrap();
    e.apply(P0, PlayerAction::CastSpell { card: shock })
        .unwrap();
    let Pending::ChooseTargets { options, .. } = e.pending().clone() else {
        panic!("a target is owed, got {:?}", e.pending());
    };
    assert_eq!(
        options.as_slice(),
        &[wayfarer],
        "the Giant is protected from red"
    );
}
