//! `cards/creatures/mv_1/sacred_guide.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;
use baylee_card_testkit::card_tests::legends_kit as lk;
use baylee_card_testkit::card_tests::partials_w1b_kit as kit;
use baylee_core::generated::index;

fn sacred_guide() -> CardIndex {
    card_index("de9e8b71-897d-4a9d-942b-af10f31e0425")
}

/// The Guide's ability, resolved over a library that holds exactly `top_first`.
fn guided(top_first: &[CardIndex]) -> (Engine<RegistryLookup>, Vec<ObjectId>) {
    let mut e = lk::game_now(SEED, &[sacred_guide()], &[], top_first, &[]);
    let cards = kit::replace_library(&mut e, lk::P0, top_first);
    let guide = lk::obj(&e, lk::P0, sacred_guide());
    lk::float(&mut e, lk::P0, &[(ManaColor::White, 2)]);
    activate(&mut e, lk::P0, sacred_guide(), 0);
    assert_eq!(lk::zone_of(&e, guide), Zone::Graveyard, "a cost");
    lk::settle(&mut e);
    (e, cards)
}

/// "{1}{W}, Sacrifice this creature: Reveal cards from the top of your library
/// until you reveal a white card. Put that card into your hand and exile all
/// other cards revealed this way." It stops at the first white card. Below
/// revision 6 there was no ability.
#[test]
fn sacred_guide_digs_to_a_white_card_and_exiles_the_rest() {
    let (e, cards) = guided(&[
        gray_ogre(),
        forest(),
        index::SAVANNAH_LIONS,
        index::PEARLED_UNICORN,
    ]);
    let zones: Vec<Zone> = cards.iter().map(|c| lk::zone_of(&e, *c)).collect();
    assert_eq!(zones, [Zone::Exile, Zone::Exile, Zone::Hand, Zone::Library]);

    let (e, cards) = guided(&[gray_ogre(), forest()]);
    assert!(
        cards.iter().all(|c| lk::zone_of(&e, *c) == Zone::Exile),
        "without a white card everything was revealed"
    );

    assert!(lk::offers_no_ability_at(5, sacred_guide()));
}
