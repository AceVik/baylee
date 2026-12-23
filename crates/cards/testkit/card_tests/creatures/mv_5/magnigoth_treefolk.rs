//! Magnigoth Treefolk: it walks the basic land types of its own controller's lands.

use super::*;
use baylee_card_testkit::card_tests::legends_kit as kit;
use baylee_core::generated::index;
use kit::{P0, P1};

fn card() -> CardIndex {
    card_index("b153e4c4-6557-43a6-8404-e4450f879945")
}

/// "Domain — For each basic land type among lands you control, this creature has landwalk of that
/// type."
#[test]
fn it_walks_only_the_types_its_controller_has_too() {
    for (mine, theirs, blockable) in [
        (island(), island(), false),
        (island(), swamp(), true),
        (swamp(), swamp(), false),
        (plains(), island(), true),
    ] {
        let (bears, ogre) = (index::GRIZZLY_BEARS, gray_ogre());
        let mut e = kit::game_now(SEED, &[card(), mine, ogre], &[bears, theirs], &[], &[]);
        let treefolk = kit::obj(&e, P0, card());
        let blocker = kit::obj(&e, P1, bears);
        let other = kit::obj(&e, P0, ogre);
        let offer = kit::attack(&mut e, &[treefolk, other]);
        assert_eq!(kit::may_block(&offer, blocker, treefolk), blockable);
        assert!(kit::may_block(&offer, blocker, other));
    }
}

/// All five at once, and none without a land.
#[test]
fn every_type_counts_for_itself() {
    let all = [
        KeywordSet::PLAINSWALK,
        KeywordSet::ISLANDWALK,
        KeywordSet::SWAMPWALK,
        KeywordSet::MOUNTAINWALK,
        KeywordSet::FORESTWALK,
    ];
    let lands = [card(), plains(), island(), swamp(), mountain(), forest()];
    for (board, walks) in [(&lands[..], true), (&lands[..1], false)] {
        let e = kit::game_now(SEED, board, &lands[1..], &[], &[]);
        let treefolk = kit::obj(&e, P0, card());
        assert!(
            all.iter()
                .all(|walk| keywords(&e, treefolk).contains(*walk) == walks)
        );
    }
}

/// Until rules revision 5 the card was a stub, and a game below 6 plays it as
/// one (`COMPAT(rules_revision 6)`).
#[test]
fn a_game_at_revision_five_plays_the_stub() {
    assert!(kit::silent_at(5, card()));
}
