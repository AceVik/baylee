//! Soulflayer: the keywords of the creature cards its delve exiled.

use super::*;
use baylee_card_testkit::card_tests::legends_kit as kit;
use baylee_core::generated::index;
use kit::{P0, P1};

fn card() -> CardIndex {
    card_index("d45cf9b1-d916-48bf-8b99-60cd09230a4b")
}

/// Whether it has each of these keywords.
fn has(e: &Engine<RegistryLookup>, id: ObjectId, keywords: KeywordSet) -> bool {
    let now = e.state().object(id).unwrap().characteristics().keywords;
    now.contains(keywords)
}

/// Serra Angel and Flight pay for two of the four generic mana.
#[test]
fn it_has_what_the_delved_creature_cards_had() {
    let hand = [
        card(),
        index::SERRA_ANGEL,
        index::FLIGHT,
        index::VAMPIRE_NIGHTHAWK,
    ];
    let mut e = kit::game_now(SEED, &[], &[], &hand, &[]);
    let angel = kit::into_graveyard(&mut e, P0, index::SERRA_ANGEL);
    let flight = kit::into_graveyard(&mut e, P0, index::FLIGHT);
    let nighthawk = kit::into_graveyard(&mut e, P0, index::VAMPIRE_NIGHTHAWK);
    kit::float(
        &mut e,
        P0,
        &[(ManaColor::Black, 2), (ManaColor::Colorless, 2)],
    );
    cast_with_floating(&mut e, P0, card());
    kit::resolve_with(&mut e, &[angel, flight]);
    assert_eq!(kit::zone_of(&e, angel), Zone::Exile, "it paid for {1}");
    assert_eq!(kit::zone_of(&e, nighthawk), Zone::Graveyard);
    let flayer = kit::obj(&e, P0, card());
    assert!(has(
        &e,
        flayer,
        KeywordSet::FLYING.union(KeywordSet::VIGILANCE)
    ));
    assert!(
        !has(&e, flayer, KeywordSet::LIFELINK),
        "the Nighthawk stayed behind"
    );
}
