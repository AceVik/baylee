//! Flameshot: a Mountain card discarded instead of the mana cost, and the
//! damage still divided.

use super::*;
use baylee_card_testkit::card_tests::cost_kit as pay;
use baylee_card_testkit::card_tests::legends_kit as kit;
use baylee_core::generated::index;
use kit::{P0, P1};

fn card() -> CardIndex {
    card_index("26640648-6400-4b80-a78b-f519ab9cd09e")
}

/// "You may discard a Mountain card rather than pay this spell's mana cost.
/// Flameshot deals 3 damage divided as you choose among one, two, or three
/// target creatures."
#[test]
fn a_mountain_card_pays_for_three_damage() {
    let bears = index::GRIZZLY_BEARS;
    let mut e = kit::game_now(
        SEED,
        &[],
        &[bears, gray_ogre()],
        &[card(), mountain(), forest()],
        &[],
    );
    let (bear, ogre) = (kit::obj(&e, P1, bears), kit::obj(&e, P1, gray_ogre()));
    let land = in_hand(&e, P0, mountain()).unwrap();
    let spell = pay::cast_as(&mut e, P0, card(), CastModeKind::Alternative(0));
    kit::aim(&mut e, &[bear, ogre], &[]);
    pay::say(&mut e, 2);
    let (_, prompt, count, options) = pay::asked(&e);
    assert_eq!((prompt, count), (ChoicePrompt::CostDiscard, (1, 1)));
    assert_eq!(options, [land]);
    kit::choose(&mut e, &[land]);
    pay::is_cast(&e, P0, spell);
    assert_eq!(kit::zone_of(&e, land), Zone::Graveyard);
    kit::settle(&mut e);
    assert_eq!(kit::zone_of(&e, bear), Zone::Graveyard);
    assert_eq!(kit::damage_on(&e, ogre), 1);
}
