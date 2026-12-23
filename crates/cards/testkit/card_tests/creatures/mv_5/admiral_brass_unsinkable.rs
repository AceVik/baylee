//! `cards/creatures/mv_5/admiral_brass_unsinkable.rs`, played.

#[allow(clippy::wildcard_imports)] // the parent's vocabulary and helpers
use super::*;
use baylee_card_testkit::card_tests::legends_kit as lk;
use baylee_core::generated::index;
use baylee_core::preset::RULES_REVISION;
use baylee_engine::turn::Step;

/// "When Admiral Brass enters, mill four cards. At the beginning of combat on
/// your turn, you may return target Pirate creature card from your graveyard
/// to the battlefield with a finality counter on it. It has base power and
/// toughness 4/4. It gains haste until end of turn."
///
/// Crib Swap has every creature type and is no creature card. Dire Fleet
/// Hoarder ("When this creature dies, create a Treasure token") stays a 4/4,
/// loses the haste, and is exiled where it would die.
#[test]
fn admiral_brass_returns_a_pirate_creature_as_a_4_4_with_a_finality_counter() {
    let hand = [
        index::ADMIRAL_BRASS_UNSINKABLE,
        index::DIRE_FLEET_HOARDER,
        index::CRIB_SWAP,
        index::MURDER,
    ];
    let mut e = lk::game_at(RULES_REVISION, SEED, &[], &[], &hand, &[]);
    let hoarder = lk::into_graveyard(&mut e, lk::P0, index::DIRE_FLEET_HOARDER);
    let swap = lk::into_graveyard(&mut e, lk::P0, index::CRIB_SWAP);
    let buried =
        |e: &Engine<RegistryLookup>| e.state().zones.list(ZoneLocation::Graveyard(lk::P0)).len();
    assert_eq!(buried(&e), 2);
    let mana = [
        (ManaColor::Blue, 3),
        (ManaColor::Black, 1),
        (ManaColor::Red, 1),
    ];
    lk::float(&mut e, lk::P0, &mana);
    cast_with_floating(&mut e, lk::P0, index::ADMIRAL_BRASS_UNSINKABLE);
    lk::settle(&mut e);
    assert_eq!(buried(&e), 6, "four cards are milled");

    pass_until(&mut e, |e| {
        matches!(e.pending(), Pending::ChooseTargets { .. })
    });
    let Pending::ChooseTargets { options, .. } = e.pending().clone() else {
        unreachable!()
    };
    assert_eq!(options, [hoarder], "not {swap:?}");
    lk::aim(&mut e, &[hoarder], &[]);
    assert_eq!(lk::until_asked(&mut e), lk::P0);
    lk::yes_no(&mut e, true);
    let size = |e: &Engine<RegistryLookup>| {
        let hoarder = e.state().object(hoarder).unwrap().characteristics();
        (hoarder.power, hoarder.toughness)
    };
    let haste = |e: &Engine<RegistryLookup>| keywords(e, hoarder).contains(KeywordSet::HASTE);
    assert_eq!(lk::zone_of(&e, hoarder), Zone::Battlefield);
    assert_eq!(size(&e), (Some(4), Some(4)));
    assert_eq!(counters_on(&e, hoarder, CounterKind::Finality), 1);
    assert!(haste(&e));

    lk::to_step(&mut e, lk::P1, Step::Upkeep);
    assert_eq!(size(&e), (Some(4), Some(4)));
    assert!(!haste(&e), "until end of turn");

    lk::next_main(&mut e, lk::P0);
    lk::float(&mut e, lk::P0, &[(ManaColor::Black, 3)]);
    cast_with_floating(&mut e, lk::P0, index::MURDER);
    lk::aim(&mut e, &[hoarder], &[]);
    lk::settle(&mut e);
    assert_eq!(lk::zone_of(&e, hoarder), Zone::Exile);
    assert_eq!(tokens_of(&e, lk::P0), [], "it did not die");
}
