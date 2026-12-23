//! `cards/creatures/mv_2/enraging_licid.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;
use baylee_card_testkit::card_tests::legends_kit as lk;
use baylee_card_testkit::card_tests::licid_kit;
use baylee_core::generated::index;

fn enraging_licid() -> CardIndex {
    card_index("5ec9f317-887a-4e08-a165-e7cf15eb071d")
}

/// The Licid's own sentences, and "Enchanted creature has haste": of two
/// creatures cast this turn only the enchanted one can attack. Below revision
/// 6 the Licid was a body.
#[test]
fn enraging_licid_lets_the_creature_it_enchants_attack_at_once() {
    let red = [(ManaColor::Red, 1)];
    licid_kit::lifecycle(enraging_licid(), &red, &red, lk::P0, |e, host, on| {
        assert_eq!(keywords(e, host).contains(KeywordSet::HASTE), on);
    });

    let mut e = lk::game_now(
        SEED,
        &[enraging_licid()],
        &[],
        &[gray_ogre(), index::HILL_GIANT],
        &[],
    );
    for card in [gray_ogre(), index::HILL_GIANT] {
        let mana = if card == gray_ogre() { 3 } else { 4 };
        lk::float(&mut e, lk::P0, &[(ManaColor::Red, mana)]);
        lk::cast_at(&mut e, lk::P0, card, &[], &[]);
    }
    let ogre = lk::obj(&e, lk::P0, gray_ogre());
    licid_kit::enchant(&mut e, enraging_licid(), &red, ogre);
    assert_eq!(lk::attackers_offered(&mut e), vec![ogre]);

    assert!(lk::offers_no_ability_at(5, enraging_licid()));
}
