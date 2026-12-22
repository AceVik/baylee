//! `cards/creatures/mv_2/nurturing_licid.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;
use baylee_card_testkit::card_tests::legends_kit as lk;
use baylee_card_testkit::card_tests::licid_kit;
fn nurturing_licid() -> CardIndex {
    card_index("537a7af1-2b7e-4828-b645-7e34e86058d5")
}

/// The Licid's own sentences, and "{G}: Regenerate enchanted creature": the
/// enchanted Ogre survives a Lightning Bolt, tapped and undamaged, and still
/// carries the Licid; the next Bolt kills it. Below revision 6 the Licid was
/// a body.
#[test]
fn nurturing_licid_regenerates_the_creature_it_enchants() {
    let green = [(ManaColor::Green, 1)];
    licid_kit::lifecycle(nurturing_licid(), &green, &green, lk::P0, |_, _, _| {});

    let mut e = lk::game_now(
        SEED,
        &[nurturing_licid(), gray_ogre()],
        &[],
        &[lightning_bolt(), lightning_bolt()],
        &[],
    );
    let ogre = lk::obj(&e, lk::P0, gray_ogre());
    let licid = licid_kit::enchant(&mut e, nurturing_licid(), &green, ogre);
    lk::float(&mut e, lk::P0, &green);
    lk::use_ability(&mut e, lk::P0, nurturing_licid(), 1, &[], &[]);
    lk::float(&mut e, lk::P0, &[(ManaColor::Red, 1)]);
    lk::cast_at(&mut e, lk::P0, lightning_bolt(), &[ogre], &[]);
    assert_eq!(lk::zone_of(&e, ogre), Zone::Battlefield);
    assert!(lk::tapped(&e, ogre));
    assert_eq!(lk::damage_on(&e, ogre), 0);
    assert_eq!(e.state().object(licid).unwrap().attached_to, Some(ogre));

    lk::float(&mut e, lk::P0, &[(ManaColor::Red, 1)]);
    lk::cast_at(&mut e, lk::P0, lightning_bolt(), &[ogre], &[]);
    assert_eq!(lk::zone_of(&e, ogre), Zone::Graveyard);
    assert_eq!(lk::zone_of(&e, licid), Zone::Graveyard, "CR 704.5m");

    assert!(lk::offers_no_ability_at(5, nurturing_licid()));
}
