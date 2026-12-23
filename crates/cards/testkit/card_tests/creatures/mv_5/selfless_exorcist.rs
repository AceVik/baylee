//! Selfless Exorcist: the card it exiles strikes it.

use super::*;
use baylee_card_testkit::card_tests::legends_kit as kit;
use baylee_core::generated::index;
use kit::{P0, P1};

fn card() -> CardIndex {
    card_index("78e875b1-e621-4bf0-ad81-24ed9e2b43f8")
}

/// "{T}: Exile target creature card from a graveyard. That card deals damage equal to its power to
/// this creature."
#[test]
fn the_exiled_card_deals_its_power_to_the_exorcist() {
    let (ogre, bolt) = (index::GRAY_OGRE, index::LIGHTNING_BOLT);
    let mut e = kit::game_now(SEED, &[card()], &[], &[bolt], &[ogre]);
    let exorcist = kit::obj(&e, P0, card());
    kit::into_graveyard(&mut e, P0, bolt);
    let dead = kit::into_graveyard(&mut e, P1, ogre);

    activate(&mut e, P0, card(), 0);
    let Pending::ChooseTargets { options, .. } = e.pending().clone() else {
        panic!("a target is asked for, got {:?}", e.pending());
    };
    assert_eq!(options, [dead], "creature cards, in anybody's graveyard");
    kit::aim(&mut e, &[dead], &[]);
    kit::settle(&mut e);
    assert_eq!(kit::zone_of(&e, dead), Zone::Exile);
    assert_eq!(kit::damage_on(&e, exorcist), 2, "Gray Ogre's power");
    assert_eq!(kit::zone_of(&e, exorcist), Zone::Battlefield);
}

/// A card with more power than the Exorcist's toughness kills it.
#[test]
fn a_strong_card_kills_it() {
    let craw = index::CRAW_WURM;
    let mut e = kit::game_now(SEED, &[card()], &[], &[craw], &[]);
    let exorcist = kit::obj(&e, P0, card());
    let dead = kit::into_graveyard(&mut e, P0, craw);
    kit::use_ability(&mut e, P0, card(), 0, &[dead], &[]);
    assert_eq!(kit::zone_of(&e, dead), Zone::Exile);
    assert_eq!(kit::zone_of(&e, exorcist), Zone::Graveyard);
}

/// Until rules revision 5 the card was a stub, and a game below 6 plays it as
/// one (`COMPAT(rules_revision 6)`).
#[test]
fn a_game_at_revision_five_plays_the_stub() {
    assert!(kit::silent_at(5, card()));
}
