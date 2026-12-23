//! Wormfang Crab: an opponent picks what it swallows, and it comes back when the Crab leaves.

use super::*;
use baylee_card_testkit::card_tests::legends_kit as kit;
use baylee_core::generated::index;
use kit::{P0, P1};

fn card() -> CardIndex {
    card_index("4216f9ce-bdd9-4213-8c3f-e2ef4cd848f9")
}

/// "When this creature enters, an opponent chooses a permanent you control other than this creature
/// and exiles it. When this creature leaves the battlefield, return the exiled card to the
/// battlefield under its owner's control."
#[test]
fn an_opponent_chooses_and_the_card_returns_when_the_crab_leaves() {
    let (bears, ogre, bolt) = (
        index::GRIZZLY_BEARS,
        index::GRAY_OGRE,
        index::LIGHTNING_BOLT,
    );
    let mut e = kit::game_now(SEED, &[bears, ogre], &[bears], &[card(), bolt, bolt], &[]);
    let (mine, other) = (kit::obj(&e, P0, bears), kit::obj(&e, P0, ogre));
    kit::float(&mut e, P0, &[(ManaColor::Blue, 4)]);
    cast_with_floating(&mut e, P0, card());

    let (asked, mut options) = kit::card_choice(&mut e);
    let crab = kit::obj(&e, P0, card());
    let mut expected = vec![mine, other];
    options.sort_unstable();
    expected.sort_unstable();
    assert_eq!(
        (asked, options),
        (P1, expected),
        "not the Crab, not their own"
    );
    kit::choose(&mut e, &[other]);
    kit::settle(&mut e);
    assert_eq!(kit::zone_of(&e, other), Zone::Exile);
    assert!(keywords(&e, crab).contains(KeywordSet::UNBLOCKABLE));

    kit::float(&mut e, P0, &[(ManaColor::Red, 2)]);
    kit::cast_at(&mut e, P0, bolt, &[crab], &[]);
    assert_eq!(kit::zone_of(&e, other), Zone::Exile, "the Crab still lives");
    kit::cast_at(&mut e, P0, bolt, &[crab], &[]);
    assert_eq!(kit::zone_of(&e, crab), Zone::Graveyard);
    assert!(
        on_battlefield(&e, P0, ogre).is_some(),
        "its owner has it back"
    );
}

/// Until rules revision 5 the card was a stub, and a game below 6 plays it as
/// one (`COMPAT(rules_revision 6)`).
#[test]
fn a_game_at_revision_five_plays_the_stub() {
    assert!(kit::silent_at(5, card()));
}
