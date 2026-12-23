//! Cairn Wanderer: the keywords, landwalk and protection of the creature
//! cards in every graveyard.

use super::*;
use baylee_card_testkit::card_tests::legends_kit as kit;
use baylee_core::generated::index;
use kit::{P0, P1};

fn card() -> CardIndex {
    card_index("a549d54f-2640-455c-8a93-bef4df2f9e8b")
}

/// Whether it has each of these keywords.
fn has(e: &Engine<RegistryLookup>, id: ObjectId, keywords: KeywordSet) -> bool {
    let now = e.state().object(id).unwrap().characteristics().keywords;
    now.contains(keywords)
}

/// Serra Angel lies in player 1's graveyard, Black Knight and Bog Wraith in
/// player 0's.
#[test]
fn creature_cards_in_any_graveyard_count() {
    let own = [
        index::BLACK_KNIGHT,
        index::BOG_WRAITH,
        index::SWORDS_TO_PLOWSHARES,
    ];
    let mut e = kit::game_now(SEED, &[card()], &[], &own, &[index::SERRA_ANGEL]);
    let wanderer = kit::obj(&e, P0, card());
    kit::float(&mut e, P0, &[(ManaColor::White, 1)]);
    assert!(kit::castable(&e, P0, index::SWORDS_TO_PLOWSHARES));
    assert!(!has(&e, wanderer, KeywordSet::FLYING));
    kit::into_graveyard(&mut e, P1, index::SERRA_ANGEL);
    kit::into_graveyard(&mut e, P0, index::BOG_WRAITH);
    kit::into_graveyard(&mut e, P0, index::BLACK_KNIGHT);
    let all = KeywordSet::FLYING
        .union(KeywordSet::VIGILANCE)
        .union(KeywordSet::SWAMPWALK)
        .union(KeywordSet::FIRST_STRIKE);
    assert!(has(&e, wanderer, all));
    assert!(
        !kit::castable(&e, P0, index::SWORDS_TO_PLOWSHARES),
        "protection from white"
    );
}

/// Dryad Sophisticate has nonbasic landwalk: a blocker with a Wasteland beside
/// it may not block, one beside a Forest may.
#[test]
fn landwalk_that_names_no_basic_type_counts() {
    for (land, blocks) in [(index::WASTELAND, false), (index::FOREST, true)] {
        let theirs = [index::HILL_GIANT, land];
        let hand = [index::DRYAD_SOPHISTICATE];
        let mut e = kit::game_now(SEED, &[card()], &theirs, &hand, &[]);
        let wanderer = kit::obj(&e, P0, card());
        let giant = kit::obj(&e, P1, index::HILL_GIANT);
        kit::into_graveyard(&mut e, P0, index::DRYAD_SOPHISTICATE);
        let offer = kit::attack(&mut e, &[wanderer]);
        assert_eq!(kit::may_block(&offer, giant, wanderer), blocks);
    }
}
