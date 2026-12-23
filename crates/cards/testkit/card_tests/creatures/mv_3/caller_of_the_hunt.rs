//! Caller of the Hunt: a creature type chosen as it is cast, and as big as
//! that type is numerous.

use super::*;
use baylee_card_testkit::card_tests::cost_kit as pay;
use baylee_card_testkit::card_tests::legends_kit as kit;
use baylee_core::generated::{index, subtypes};
use kit::{P0, P1};

fn card() -> CardIndex {
    card_index("2ad60059-7a29-40a8-b595-3932f1222d33")
}

/// "Choose a creature type": every player's creatures of it count, and the
/// number follows them.
#[test]
fn it_counts_the_chosen_type_on_every_side() {
    let bears = index::GRIZZLY_BEARS;
    let board = [bears, bears, gray_ogre()];
    let mut e = kit::game_now(SEED, &board, &[bears], &[card(), index::SHOCK], &[]);
    let theirs = kit::obj(&e, P1, bears);
    kit::float(&mut e, P0, &[(ManaColor::Green, 3)]);
    let caller = pay::cast_as(&mut e, P0, card(), CastModeKind::Normal);
    assert!(matches!(
        e.pending(),
        Pending::ChooseSubtype { player: P0, .. }
    ));
    e.apply(P0, PlayerAction::ChooseSubtype(subtypes::creature::BEAR))
        .unwrap();
    pay::is_cast(&e, P0, caller);
    kit::settle(&mut e);
    assert_eq!(pt(&e, caller), (3, 3), "three Bears, the Ogre not");
    kit::float(&mut e, P0, &[(ManaColor::Red, 1)]);
    kit::cast_at(&mut e, P0, index::SHOCK, &[theirs], &[]);
    kit::settle(&mut e);
    assert_eq!(pt(&e, caller), (2, 2));
}

/// A Human chosen, it counts itself; a type nobody has is 0/0.
#[test]
fn its_own_type_counts_itself() {
    for (chosen, lives) in [
        (subtypes::creature::HUMAN, true),
        (subtypes::creature::ELF, false),
    ] {
        let mut e = kit::game_now(SEED, &[], &[index::GRIZZLY_BEARS], &[card()], &[]);
        kit::float(&mut e, P0, &[(ManaColor::Green, 3)]);
        let caller = pay::cast_as(&mut e, P0, card(), CastModeKind::Normal);
        e.apply(P0, PlayerAction::ChooseSubtype(chosen)).unwrap();
        kit::settle(&mut e);
        if lives {
            assert_eq!(pt(&e, caller), (1, 1));
        } else {
            assert_eq!(kit::zone_of(&e, caller), Zone::Graveyard);
        }
    }
}
