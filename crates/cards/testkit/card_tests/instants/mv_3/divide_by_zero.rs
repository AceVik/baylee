//! Divide by Zero, played: anything with a mana value goes back to a hand, then you learn.

use super::*;
use baylee_card_testkit::card_tests::legends_kit as kit;
use kit::{P0, P1};

fn card() -> CardIndex {
    card_index("7b1c1a0c-f443-4eb5-a430-9eea886361ca")
}

#[test]
fn a_permanent_goes_back_and_you_may_trade_a_card() {
    let mut e = kit::game_now(
        SEED,
        &[],
        &[gray_ogre(), forest(), ornithopter()],
        &[card(), lightning_bolt()],
        &[],
    );
    let ogre = kit::obj(&e, P1, gray_ogre());
    let bolt = in_hand(&e, P0, lightning_bolt()).unwrap();
    kit::float(&mut e, P0, &[(ManaColor::Blue, 3)]);
    cast_with_floating(&mut e, P0, card());
    let Pending::ChooseTargets { options, .. } = e.pending().clone() else {
        panic!("a target, got {:?}", e.pending())
    };
    assert_eq!(
        options,
        vec![ogre],
        "neither the land nor the Ornithopter has a mana value"
    );
    kit::aim(&mut e, &[ogre], &[]);
    kit::resolve_with(&mut e, &[bolt]);
    assert_eq!(kit::zone_of(&e, ogre), Zone::Hand);
    assert_eq!(
        kit::zone_of(&e, bolt),
        Zone::Graveyard,
        "learned by discarding"
    );
    assert_eq!(kit::cards_in_hand(&e, P0), 1, "and drawing");
}

#[test]
fn a_spell_goes_back_to_its_owners_hand() {
    let mut e = kit::game_now(SEED, &[], &[], &[card(), gray_ogre()], &[]);
    let ogre = in_hand(&e, P0, gray_ogre()).unwrap();
    kit::float(&mut e, P0, &[(ManaColor::Red, 3)]);
    cast_with_floating(&mut e, P0, gray_ogre());
    kit::float(&mut e, P0, &[(ManaColor::Blue, 3)]);
    kit::announce(&mut e, P0, card(), 0, 0, &[ogre], &[]);
    kit::resolve_with(&mut e, &[]);
    assert!(on_battlefield(&e, P0, gray_ogre()).is_none());
}
