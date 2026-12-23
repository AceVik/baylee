//! March of Burgeoning Life: green cards exiled from hand for {2} each, and a
//! card named like the target enters tapped.

use super::*;
use baylee_card_testkit::card_tests::cost_kit as pay;
use baylee_card_testkit::card_tests::legends_kit as kit;
use baylee_core::generated::index;
use kit::{P0, P1};

fn card() -> CardIndex {
    card_index("a81fd70c-c2bc-4863-97a0-facde86f024c")
}

/// One green card and {G}{G}: X is 3, and a creature of mana value 2 is
/// "less than X". The card found enters tapped.
#[test]
fn a_second_bear_comes_from_the_library() {
    let growth = index::GIANT_GROWTH;
    let bears = index::GRIZZLY_BEARS;
    let mut e = kit::game_now(SEED, &[], &[bears, gray_ogre()], &[card(), growth], &[]);
    let theirs = kit::obj(&e, P1, bears);
    let found = kit::put_on_top(&mut e, P0, bears);
    kit::put_on_top(&mut e, P0, llanowar_elves());
    let named = in_hand(&e, P0, growth).unwrap();
    kit::float(&mut e, P0, &[(ManaColor::Green, 2)]);
    let spell = pay::cast_as(&mut e, P0, card(), CastModeKind::Normal);
    kit::choose(&mut e, &[named]);
    pay::say(&mut e, 3);
    let Pending::ChooseTargets { options, .. } = e.pending().clone() else {
        panic!("a target is chosen, got {:?}", e.pending());
    };
    assert_eq!(
        options,
        [theirs],
        "mana value 2; the Ogre's 3 is not less than 3"
    );
    kit::aim(&mut e, &[theirs], &[]);
    pay::is_cast(&e, P0, spell);
    kit::resolve_with(&mut e, &[found]);
    assert_eq!(kit::zone_of(&e, found), Zone::Battlefield);
    assert!(kit::tapped(&e, found), "onto the battlefield tapped");
    assert_eq!(kit::obj(&e, P0, bears), found, "under your control");
}
