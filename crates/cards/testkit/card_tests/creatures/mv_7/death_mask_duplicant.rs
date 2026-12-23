//! Death-Mask Duplicant: imprint creature cards from your own graveyard and
//! have their keywords, landwalk and protection.

use super::*;
use baylee_card_testkit::card_tests::legends_kit as kit;
use baylee_core::generated::index;
use kit::{P0, P1};

fn card() -> CardIndex {
    card_index("8bdaa661-861b-4f91-83ea-467e34e11cc3")
}

/// Whether it has each of these keywords.
fn has(e: &Engine<RegistryLookup>, id: ObjectId, keywords: KeywordSet) -> bool {
    let now = e.state().object(id).unwrap().characteristics().keywords;
    now.contains(keywords)
}

#[test]
fn each_imprinted_card_adds_its_keywords() {
    let hand = [
        index::SERRA_ANGEL,
        index::BLACK_KNIGHT,
        index::SWORDS_TO_PLOWSHARES,
    ];
    let mut e = kit::game_now(SEED, &[card()], &[], &hand, &[]);
    let mask = kit::obj(&e, P0, card());
    let angel = kit::into_graveyard(&mut e, P0, index::SERRA_ANGEL);
    let knight = kit::into_graveyard(&mut e, P0, index::BLACK_KNIGHT);
    kit::float(
        &mut e,
        P0,
        &[(ManaColor::Colorless, 2), (ManaColor::White, 1)],
    );
    kit::use_ability(&mut e, P0, card(), 0, &[angel], &[]);
    assert_eq!(kit::zone_of(&e, angel), Zone::Exile);
    assert!(has(&e, mask, KeywordSet::FLYING));
    assert!(
        !has(&e, mask, KeywordSet::VIGILANCE),
        "the card does not name vigilance"
    );
    assert!(!has(&e, mask, KeywordSet::FIRST_STRIKE));
    assert!(kit::castable(&e, P0, index::SWORDS_TO_PLOWSHARES));
    kit::use_ability(&mut e, P0, card(), 0, &[knight], &[]);
    assert!(has(
        &e,
        mask,
        KeywordSet::FLYING.union(KeywordSet::FIRST_STRIKE)
    ));
    assert!(
        !kit::castable(&e, P0, index::SWORDS_TO_PLOWSHARES),
        "protection from white"
    );
}
