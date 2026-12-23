//! Escaped Shapeshifter: flying, first strike, trample and protection from
//! colors as an opponent's creature has them.

use super::*;
use baylee_card_testkit::card_tests::legends_kit as kit;
use baylee_core::generated::index;
use kit::{P0, P1};

fn card() -> CardIndex {
    card_index("17f2342b-4dd8-445a-a7c1-4a15a5688294")
}

/// Whether it has each of these keywords.
fn has(e: &Engine<RegistryLookup>, id: ObjectId, keywords: KeywordSet) -> bool {
    let now = e.state().object(id).unwrap().characteristics().keywords;
    now.contains(keywords)
}

#[test]
fn it_has_what_an_opponents_creature_has() {
    let hand = [index::SHOCK, index::SWORDS_TO_PLOWSHARES];
    let theirs = [index::SERRA_ANGEL, index::BLACK_KNIGHT];
    let mut e = kit::game_now(SEED, &[card()], &theirs, &hand, &[]);
    let shifter = kit::obj(&e, P0, card());
    let knight = kit::obj(&e, P1, index::BLACK_KNIGHT);
    let angel = kit::obj(&e, P1, index::SERRA_ANGEL);
    let both = KeywordSet::FLYING.union(KeywordSet::FIRST_STRIKE);
    assert!(has(&e, shifter, both));
    assert!(
        !has(&e, shifter, KeywordSet::VIGILANCE),
        "not among the named ones"
    );
    // Protection from white: the white Angel may not block it.
    let offer = kit::attack(&mut e, &[shifter]);
    assert!(!kit::may_block(&offer, angel, shifter));
    assert!(!kit::may_block(&offer, knight, shifter), "it flies");
    // The Knight dies, and with it first strike and the protection.
    kit::next_main(&mut e, P0);
    kit::float(&mut e, P0, &[(ManaColor::Red, 1), (ManaColor::White, 1)]);
    kit::cast_at(&mut e, P0, index::SHOCK, &[knight], &[]);
    assert!(!has(&e, shifter, KeywordSet::FIRST_STRIKE));
    kit::cast_at(&mut e, P0, index::SWORDS_TO_PLOWSHARES, &[shifter], &[]);
    assert_eq!(
        kit::zone_of(&e, shifter),
        Zone::Exile,
        "a white spell may aim at it again"
    );
}

/// What its own controller has is nothing to it.
#[test]
fn your_own_creatures_do_not_count() {
    let own = [card(), index::SERRA_ANGEL];
    let e = kit::game_now(SEED, &own, &[index::HILL_GIANT], &[], &[]);
    let shifter = kit::obj(&e, P0, card());
    assert!(!has(&e, shifter, KeywordSet::FLYING));
}

/// Two of them do not feed each other, and War Mammoth gives trample.
#[test]
fn a_namesake_does_not_count() {
    let own = [card(), index::SERRA_ANGEL, index::WAR_MAMMOTH];
    let e = kit::game_now(SEED, &own, &[card()], &[], &[]);
    let mine = kit::obj(&e, P0, card());
    let theirs = kit::obj(&e, P1, card());
    assert_eq!(keywords(&e, mine), KeywordSet::EMPTY);
    assert_eq!(
        keywords(&e, theirs),
        KeywordSet::FLYING.union(KeywordSet::TRAMPLE)
    );
}
