//! Mitotic Manipulation: one of seven cards may enter if a permanent has its
//! name.

use super::*;
use baylee_card_testkit::card_tests::legends_kit as kit;
use baylee_core::generated::index;
use kit::{P0, P1};

fn card() -> CardIndex {
    card_index("69cc006d-172f-4e4c-bb75-10d772b061b1")
}

/// "Look at the top seven cards of your library. You may put one of those
/// cards onto the battlefield if it has the same name as a permanent. Put the
/// rest on the bottom of your library in any order."
#[test]
fn only_a_card_named_like_a_permanent_may_enter() {
    let (bears, ogre) = (index::GRIZZLY_BEARS, index::GRAY_OGRE);
    let mut e = kit::game_now(SEED, &[], &[bears], &[card(), bears, ogre], &[]);
    let twin = kit::put_on_top(&mut e, P0, bears);
    kit::put_on_top(&mut e, P0, ogre);
    let seven = kit::top_of(&e, P0, 7);
    let size = library_size(&e, P0);
    kit::float(&mut e, P0, &[(ManaColor::Blue, 3)]);
    cast_with_floating(&mut e, P0, card());
    assert_eq!(
        kit::card_choice(&mut e),
        (P0, vec![twin]),
        "their Bears are a permanent too"
    );
    kit::choose(&mut e, &[twin]);
    let rest: Vec<ObjectId> = seven.iter().copied().filter(|id| *id != twin).collect();
    assert_eq!(kit::arrange(&mut e, &rest), P0);
    kit::settle(&mut e);
    assert_eq!(on_battlefield(&e, P0, bears), Some(twin));
    assert_eq!(library_size(&e, P0), size - 1);
    let library = e.state().zones.list(ZoneLocation::Library(P0));
    assert!(
        library[..6].iter().all(|id| rest.contains(id)),
        "the rest is at the bottom"
    );
}
