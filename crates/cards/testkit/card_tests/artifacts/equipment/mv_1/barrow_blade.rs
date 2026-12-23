//! Barrow-Blade: whoever crosses it loses every ability.

use super::*;
use baylee_card_testkit::card_tests::legends_kit as kit;
use baylee_core::generated::index;
use kit::{P0, P1};

fn card() -> CardIndex {
    card_index("867c5592-50d5-420c-ac71-50014bc390eb")
}

/// "Equipped creature gets +1/+1. Whenever equipped creature blocks or becomes
/// blocked by a creature, that creature loses all abilities until end of
/// turn." A Nighthawk without deathtouch and lifelink deals two damage to a
/// 3/3 and no more.
#[test]
fn the_blocker_loses_its_deathtouch_and_lifelink() {
    let (bears, hawk) = (index::GRIZZLY_BEARS, index::VAMPIRE_NIGHTHAWK);
    let mut e = kit::game_now(SEED, &[card(), bears], &[hawk], &[], &[]);
    let (mine, theirs) = (kit::obj(&e, P0, bears), kit::obj(&e, P1, hawk));
    let before = kit::life(&e, P1);
    kit::float(&mut e, P0, &[(ManaColor::Green, 1)]);
    kit::use_ability(&mut e, P0, card(), 0, &[mine], &[]);
    assert_eq!(pt(&e, mine), (3, 3));
    kit::attack(&mut e, &[mine]);
    kit::block(&mut e, &[(theirs, mine)]);
    kit::settle(&mut e);
    assert_eq!(keywords(&e, theirs), KeywordSet::EMPTY);
    kit::through_combat(&mut e);
    assert_eq!(kit::zone_of(&e, mine), Zone::Battlefield);
    assert_eq!(kit::damage_on(&e, mine), 2);
    assert_eq!(kit::zone_of(&e, theirs), Zone::Graveyard);
    assert_eq!(kit::life(&e, P1), before);
}
