//! Kang Prime (MSC), played.

use super::*;
use baylee_card_testkit::card_tests::{legends_kit as lk, zones2_kit as kit};
use baylee_cards_dsl::CounterKind;
use baylee_core::generated::index;

/// "Flying. Whenever Kang Prime enters or attacks, exile cards from the top of
/// your library until you exile a nonland card. Put two time counters on that
/// card. If it doesn't have suspend, it gains suspend. (At the beginning of your
/// upkeep, remove a time counter. When the last is removed, you may cast it
/// without paying its mana cost. If it's a creature, it has haste.)"
#[test]
fn kang_suspends_the_first_nonland_card() {
    let hand = [index::KANG_PRIME, index::HILL_GIANT, plains()];
    let mut e = kit::table_now(SEED, &[(&[], &hand), (&[], &[])]);
    let giant = lk::put_on_top(&mut e, lk::P0, index::HILL_GIANT);
    let land = lk::put_on_top(&mut e, lk::P0, plains());
    let kang = kit::cast_rich(&mut e, lk::P0, index::KANG_PRIME);
    lk::settle(&mut e);
    assert!(keywords(&e, kang).contains(KeywordSet::FLYING));
    let time = |e: &Engine<RegistryLookup>, id| counters_on(e, id, CounterKind::Time);
    for (card, counters) in [(giant, 2), (land, 0)] {
        assert_eq!(lk::zone_of(&e, card), Zone::Exile);
        assert_eq!(time(&e, card), counters);
    }
    kit::only_mana(&mut e, lk::P0, &ManaColor::ALL.map(|color| (color, 5)));
    assert!(!kit::playable(&e, lk::P0, giant), "it waits");
    lk::next_main(&mut e, lk::P0);
    assert_eq!(time(&e, giant), 1);
    pass_until(&mut e, |e| e.state().turn.active == lk::P1);
    kit::answer_offer(&mut e, true);
    pass_until(&mut e, |e| lk::in_own_main(e, lk::P0));
    assert_eq!(lk::zone_of(&e, giant), Zone::Battlefield);
    assert!(keywords(&e, giant).contains(KeywordSet::HASTE));
}

/// The same as it attacks, with a card that prints suspend itself: Rift Bolt
/// gets the two counters and no second suspend.
#[test]
fn kang_attacks_and_finds_a_card_with_suspend() {
    let mut e = kit::table_now(
        SEED,
        &[(&[index::KANG_PRIME], &[index::RIFT_BOLT]), (&[], &[])],
    );
    lk::next_main(&mut e, lk::P0);
    let bolt = lk::put_on_top(&mut e, lk::P0, index::RIFT_BOLT);
    let kang = lk::obj(&e, lk::P0, index::KANG_PRIME);
    kit::charge(&mut e, &[kang]);
    lk::settle(&mut e);
    assert_eq!(lk::zone_of(&e, bolt), Zone::Exile);
    assert_eq!(counters_on(&e, bolt, CounterKind::Time), 2);
    lk::next_main(&mut e, lk::P0);
    assert_eq!(counters_on(&e, bolt, CounterKind::Time), 1, "one a turn");
}
