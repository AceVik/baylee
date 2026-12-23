//! Rogue Class: stolen cards, seen at once and played at level three.

use super::*;
use baylee_card_testkit::card_tests::legends_kit as kit;
use baylee_core::generated::index;
use kit::{P0, P1};

fn card() -> CardIndex {
    card_index("76f0f39a-ce1b-4935-a6b8-5c4e1a27ab24")
}

/// "Whenever a creature you control deals combat damage to a player, exile the
/// top card of that player's library face down. You may look at it for as long
/// as it remains exiled." Level 3: "You may play cards exiled with this Class,
/// and you may spend mana as though it were mana of any color to cast those
/// spells."
#[test]
fn a_card_stolen_at_level_one_is_played_at_level_three_with_any_mana() {
    let (ogre, bolt) = (index::GRAY_OGRE, index::LIGHTNING_BOLT);
    let mut e = kit::game_now(SEED, &[card(), ogre], &[], &[], &[bolt]);
    let stolen = kit::put_on_top(&mut e, P1, bolt);
    let attacker = kit::obj(&e, P0, ogre);
    kit::attack(&mut e, &[attacker]);
    kit::block(&mut e, &[]);
    kit::through_combat(&mut e);
    let object = e.state().object(stolen).unwrap();
    assert_eq!((object.zone, object.owner), (Zone::Exile, P1));
    assert_eq!([P0, P1].map(|p| object.may_look_at_exile(p)), [true, false]);
    kit::float(&mut e, P0, &[(ManaColor::Blue, 5), (ManaColor::Black, 5)]);
    assert!(!kit::playable(&e, P0, stolen), "not yet");
    kit::use_ability(&mut e, P0, card(), 1, &[], &[]);
    assert!(!kit::playable(&e, P0, stolen), "not at level two");
    kit::use_ability(&mut e, P0, card(), 3, &[], &[]);
    assert!(
        kit::playable(&e, P0, stolen),
        "blue and black mana pay for red"
    );
    kit::cast_from(&mut e, P0, stolen, &[], &[P1]);
    assert_eq!(kit::life(&e, P1), 20 - 2 - 3);
    assert_eq!(kit::zone_of(&e, stolen), Zone::Graveyard);
}

/// Level 2: "Creatures you control have menace."
#[test]
fn at_level_two_they_have_menace() {
    let ogre = index::GRAY_OGRE;
    let mut e = kit::game_now(SEED, &[card(), ogre], &[ogre], &[], &[]);
    let (mine, theirs) = (kit::obj(&e, P0, ogre), kit::obj(&e, P1, ogre));
    kit::float(&mut e, P0, &[(ManaColor::Blue, 2), (ManaColor::Black, 1)]);
    assert!(!keywords(&e, mine).contains(KeywordSet::MENACE));
    kit::use_ability(&mut e, P0, card(), 1, &[], &[]);
    assert!(keywords(&e, mine).contains(KeywordSet::MENACE));
    assert!(!keywords(&e, theirs).contains(KeywordSet::MENACE));
}
