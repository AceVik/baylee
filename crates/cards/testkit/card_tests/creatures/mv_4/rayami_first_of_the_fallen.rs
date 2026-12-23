//! Rayami, First of the Fallen: nontoken creatures that would die are exiled
//! with a blood counter, whoever controls them, and Rayami has their
//! keywords.

use super::*;
use baylee_card_testkit::card_tests::legends_kit as kit;
use baylee_core::generated::index;
use kit::{P0, P1};

fn card() -> CardIndex {
    card_index("f196ae91-be5c-461b-a69f-aecb538923b4")
}

/// Whether it has each of these keywords.
fn has(e: &Engine<RegistryLookup>, id: ObjectId, keywords: KeywordSet) -> bool {
    let now = e.state().object(id).unwrap().characteristics().keywords;
    now.contains(keywords)
}

/// Player 0's Bolts kill player 1's Serra Avenger and Black Knight. The Angel
/// has flying and vigilance, the Knight first strike and protection from white.
#[test]
fn the_fallen_give_their_keywords() {
    let hand = [
        index::LIGHTNING_BOLT,
        index::LIGHTNING_BOLT,
        index::SWORDS_TO_PLOWSHARES,
    ];
    let theirs = [index::SERRA_AVENGER, index::BLACK_KNIGHT];
    let mut e = kit::game_now(SEED, &[card()], &theirs, &hand, &[]);
    let rayami = kit::obj(&e, P0, card());
    let avenger = kit::obj(&e, P1, index::SERRA_AVENGER);
    let knight = kit::obj(&e, P1, index::BLACK_KNIGHT);
    kit::float(&mut e, P0, &[(ManaColor::Red, 2), (ManaColor::White, 1)]);
    kit::cast_at(&mut e, P0, index::LIGHTNING_BOLT, &[avenger], &[]);
    assert_eq!(kit::zone_of(&e, avenger), Zone::Exile);
    assert_eq!(
        counters_on(&e, avenger, baylee_cards_dsl::counters::BLOOD),
        1
    );
    assert!(has(
        &e,
        rayami,
        KeywordSet::FLYING.union(KeywordSet::VIGILANCE)
    ));
    assert!(!has(&e, rayami, KeywordSet::FIRST_STRIKE));
    assert!(kit::castable(&e, P0, index::SWORDS_TO_PLOWSHARES));
    kit::cast_at(&mut e, P0, index::LIGHTNING_BOLT, &[knight], &[]);
    assert_eq!(kit::zone_of(&e, knight), Zone::Exile);
    assert!(has(&e, rayami, KeywordSet::FIRST_STRIKE));
    assert!(
        !kit::castable(&e, P0, index::SWORDS_TO_PLOWSHARES),
        "protection from white, and no other creature to aim at"
    );
}

/// A card in exile without a blood counter gives nothing.
#[test]
fn an_exiled_card_without_the_counter_counts_for_nothing() {
    let hand = [index::SWORDS_TO_PLOWSHARES];
    let mut e = kit::game_now(SEED, &[card()], &[index::SERRA_ANGEL], &hand, &[]);
    let rayami = kit::obj(&e, P0, card());
    let angel = kit::obj(&e, P1, index::SERRA_ANGEL);
    kit::float(&mut e, P0, &[(ManaColor::White, 1)]);
    kit::cast_at(&mut e, P0, index::SWORDS_TO_PLOWSHARES, &[angel], &[]);
    assert_eq!(kit::zone_of(&e, angel), Zone::Exile);
    assert!(!has(&e, rayami, KeywordSet::FLYING));
}
