//! Rebbec, Architect of Ascension: artifacts have protection from each mana
//! value among them, and lose it when the artifact with that value leaves.

use super::*;
use baylee_card_testkit::card_tests::legends_kit as kit;
use baylee_core::generated::index;
use kit::{P0, P1};

fn card() -> CardIndex {
    card_index("ccad9b56-3c31-445f-8b78-b5bbdb3d077a")
}

/// Mind Stone and Ornithopter have mana values 2 and 0: Naturalize (2) may aim
/// at neither of them, Krosan Grip (3) at both.
#[test]
fn a_mana_value_among_them_is_protected_from() {
    let own = [card(), index::MIND_STONE, index::ORNITHOPTER];
    let hand = [index::NATURALIZE, index::KROSAN_GRIP];
    let mut e = kit::game_now(SEED, &own, &[], &hand, &[]);
    let stone = kit::obj(&e, P0, index::MIND_STONE);
    kit::float(&mut e, P0, &[(ManaColor::Green, 7)]);
    assert!(
        !kit::castable(&e, P0, index::NATURALIZE),
        "mana value 2, as Mind Stone"
    );
    assert!(
        kit::castable(&e, P0, index::KROSAN_GRIP),
        "no artifact has mana value 3"
    );
    // Without the Stone there is no value of 2 left among them.
    kit::cast_at(&mut e, P0, index::KROSAN_GRIP, &[stone], &[]);
    assert_eq!(kit::zone_of(&e, stone), Zone::Graveyard);
    assert!(
        kit::castable(&e, P0, index::NATURALIZE),
        "at the Ornithopter"
    );
}

/// An opponent's artifacts are neither protected nor counted.
#[test]
fn an_opponents_artifact_takes_no_part() {
    let theirs = [index::MIND_STONE, index::SOL_RING];
    let hand = [index::NATURALIZE];
    let mut e = kit::game_now(SEED, &[card(), index::ORNITHOPTER], &theirs, &hand, &[]);
    kit::float(&mut e, P0, &[(ManaColor::Green, 2)]);
    let id = in_hand(&e, P0, index::NATURALIZE).unwrap();
    assert!(kit::castable(&e, P0, index::NATURALIZE));
    e.apply(P0, PlayerAction::CastSpell { card: id }).unwrap();
    let Pending::ChooseTargets { options, .. } = e.pending().clone() else {
        panic!("a target is owed, got {:?}", e.pending());
    };
    assert_eq!(
        options.len(),
        3,
        "both of theirs, and the Ornithopter: no 2 among yours"
    );
}
