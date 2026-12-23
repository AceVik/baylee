//! Outbreak: a Swamp card discarded instead of the mana cost, and every
//! creature of the chosen type shrinks.

use super::*;
use baylee_card_testkit::card_tests::cost_kit as pay;
use baylee_card_testkit::card_tests::legends_kit as kit;
use baylee_core::generated::index;
use kit::{P0, P1};

fn card() -> CardIndex {
    card_index("05079cee-b190-42d7-b59f-130cb545cab7")
}

/// "You may discard a Swamp card rather than pay this spell's mana cost.
/// Choose a creature type. All creatures of that type get -1/-1 until end of
/// turn."
#[test]
fn a_swamp_card_pays_and_every_bear_shrinks() {
    let bears = index::GRIZZLY_BEARS;
    let mut e = kit::game_now(
        SEED,
        &[bears, gray_ogre()],
        &[bears],
        &[card(), swamp(), bears],
        &[],
    );
    let (mine, theirs) = (kit::obj(&e, P0, bears), kit::obj(&e, P1, bears));
    let ogre = kit::obj(&e, P0, gray_ogre());
    let land = in_hand(&e, P0, swamp()).unwrap();
    let spell = pay::cast_as(&mut e, P0, card(), CastModeKind::Alternative(0));
    let (_, prompt, _, options) = pay::asked(&e);
    assert_eq!((prompt, options), (ChoicePrompt::CostDiscard, vec![land]));
    kit::choose(&mut e, &[land]);
    pay::is_cast(&e, P0, spell);
    pass_until(&mut e, |e| {
        matches!(e.pending(), Pending::ChooseSubtype { .. })
    });
    e.apply(P0, PlayerAction::ChooseSubtype(subtypes::creature::BEAR))
        .unwrap();
    kit::settle(&mut e);
    assert_eq!(
        (pt(&e, mine), pt(&e, theirs)),
        ((1, 1), (1, 1)),
        "all of them"
    );
    assert_eq!(pt(&e, ogre), (2, 2), "of another type");
    // The set was fixed at resolution (CR 611.2c): a Bear that comes later
    // keeps its size.
    let later = in_hand(&e, P0, bears).unwrap();
    kit::float(&mut e, P0, &[(ManaColor::Green, 2)]);
    cast_with_floating(&mut e, P0, bears);
    kit::settle(&mut e);
    assert_eq!(pt(&e, later), (2, 2));
    kit::next_main(&mut e, P0);
    assert_eq!(pt(&e, mine), (2, 2), "until end of turn");
}
