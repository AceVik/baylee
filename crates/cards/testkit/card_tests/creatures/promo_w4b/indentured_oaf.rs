//! `crates/cards/sets/2005/src/rav/indentured_oaf.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;
use baylee_card_testkit::card_tests::legends_kit as lk;
use baylee_core::generated::index;

fn indentured_oaf() -> CardIndex {
    card_index("d82bde29-1576-4736-a755-df9c37765202")
}

/// Indentured Oaf ({3}{R} 4/3 Ogre Warrior):
/// "Prevent all damage that this creature would deal to red creatures."
#[test]
fn indentured_oaf_prevents_its_damage_to_red_creatures_only() {
    let mut e = lk::game(
        SEED,
        &[indentured_oaf()],
        &[index::GRAY_OGRE, index::GRIZZLY_BEARS],
        &[],
        &[],
    );
    let oaf = lk::obj(&e, lk::P0, indentured_oaf());
    let red_ogre = lk::obj(&e, lk::P1, index::GRAY_OGRE);
    let green_bears = lk::obj(&e, lk::P1, index::GRIZZLY_BEARS);

    // Blocked by red 2/2 Gray Ogre -> Oaf's 4 damage is prevented; Ogre survives with 0 damage.
    let offer = lk::attack(&mut e, &[oaf]);
    assert!(lk::may_block(&offer, red_ogre, oaf));
    lk::block(&mut e, &[(red_ogre, oaf)]);
    lk::through_combat(&mut e);

    assert_eq!(lk::zone_of(&e, red_ogre), Zone::Battlefield);
    assert_eq!(
        lk::damage_on(&e, red_ogre),
        0,
        "damage to red creature prevented"
    );
    assert_eq!(lk::damage_on(&e, oaf), 2, "Ogre still damaged Oaf");

    // Next turn, blocked by green 2/2 Grizzly Bears -> Oaf deals 4 damage normally, killing Bears.
    reach_their_main_phase(&mut e, lk::P1);
    reach_their_main_phase(&mut e, lk::P0);
    let offer = lk::attack(&mut e, &[oaf]);
    assert!(lk::may_block(&offer, green_bears, oaf));
    lk::block(&mut e, &[(green_bears, oaf)]);
    lk::through_combat(&mut e);

    assert_eq!(
        lk::zone_of(&e, green_bears),
        Zone::Graveyard,
        "non-red creature takes damage normally"
    );
}
