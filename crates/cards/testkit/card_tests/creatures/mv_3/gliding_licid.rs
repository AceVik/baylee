//! `cards/creatures/mv_3/gliding_licid.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;
use baylee_card_testkit::card_tests::legends_kit as lk;
use baylee_card_testkit::card_tests::licid_kit;
use baylee_core::generated::index;

fn gliding_licid() -> CardIndex {
    card_index("a07b8619-224d-46d0-a17a-38d04aba574e")
}

/// The Licid's own sentences, and "Enchanted creature has flying": a creature
/// on the ground can't block it, one with flying can. Below revision 6 the
/// Licid was a body.
#[test]
fn gliding_licid_lifts_the_creature_it_enchants() {
    let blue = [(ManaColor::Blue, 1)];
    licid_kit::lifecycle(gliding_licid(), &blue, &blue, lk::P0, |e, host, on| {
        assert_eq!(keywords(e, host).contains(KeywordSet::FLYING), on);
    });

    let mut e = lk::game_now(
        SEED,
        &[gliding_licid(), gray_ogre()],
        &[index::HILL_GIANT, index::AIR_ELEMENTAL],
        &[],
        &[],
    );
    let ogre = lk::obj(&e, lk::P0, gray_ogre());
    licid_kit::enchant(&mut e, gliding_licid(), &blue, ogre);
    let offer = lk::attack(&mut e, &[ogre]);
    let giant = lk::obj(&e, lk::P1, index::HILL_GIANT);
    let air = lk::obj(&e, lk::P1, index::AIR_ELEMENTAL);
    assert!(!lk::may_block(&offer, giant, ogre));
    assert!(lk::may_block(&offer, air, ogre));

    assert!(lk::offers_no_ability_at(5, gliding_licid()));
}
