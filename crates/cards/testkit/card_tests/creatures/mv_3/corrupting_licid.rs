//! `cards/creatures/mv_3/corrupting_licid.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;
use baylee_card_testkit::card_tests::legends_kit as lk;
use baylee_card_testkit::card_tests::licid_kit;
use baylee_core::generated::index;

fn corrupting_licid() -> CardIndex {
    card_index("503ddd47-4b0c-4a2a-b77a-fb321044b438")
}

/// The Licid's own sentences, and "Enchanted creature has fear": only an
/// artifact creature or a black one can block it. Below revision 6 the Licid
/// was a body.
#[test]
fn corrupting_licid_gives_the_creature_it_enchants_fear() {
    let black = [(ManaColor::Black, 1)];
    licid_kit::lifecycle(corrupting_licid(), &black, &black, lk::P0, |e, host, on| {
        assert_eq!(keywords(e, host).contains(KeywordSet::FEAR), on);
    });

    let mut e = lk::game_now(
        SEED,
        &[corrupting_licid(), gray_ogre()],
        &[index::HILL_GIANT, index::SCATHE_ZOMBIES, index::ORNITHOPTER],
        &[],
        &[],
    );
    let ogre = lk::obj(&e, lk::P0, gray_ogre());
    licid_kit::enchant(&mut e, corrupting_licid(), &black, ogre);
    let offer = lk::attack(&mut e, &[ogre]);
    for (card, able) in [
        (index::HILL_GIANT, false),
        (index::SCATHE_ZOMBIES, true),
        (index::ORNITHOPTER, true),
    ] {
        let blocker = lk::obj(&e, lk::P1, card);
        assert_eq!(lk::may_block(&offer, blocker, ogre), able, "{card:?}");
    }

    assert!(lk::offers_no_ability_at(5, corrupting_licid()));
}
