//! Hercules, Olympian Hero (MSC), played.

use super::*;
use baylee_card_testkit::card_tests::legends_kit as lk;
use baylee_core::generated::index;

/// "Whenever Hercules attacks, put a +1/+1 counter on him. He gains
/// indestructible until end of turn. Whenever Hercules is dealt damage for the
/// first time each turn, put that many +1/+1 counters on him."
#[test]
fn hercules_grows_as_he_attacks_and_by_the_first_damage_of_each_turn() {
    let mut e = lk::game_now(
        SEED,
        &[index::HERCULES_OLYMPIAN_HERO],
        &[index::HILL_GIANT, index::GRIZZLY_BEARS],
        &[index::SHOCK, index::SHOCK],
        &[],
    );
    let hercules = lk::obj(&e, lk::P0, index::HERCULES_OLYMPIAN_HERO);
    let giant = lk::obj(&e, lk::P1, index::HILL_GIANT);
    let bears = lk::obj(&e, lk::P1, index::GRIZZLY_BEARS);
    let counters = |e: &Engine<RegistryLookup>| counters_on(e, hercules, CounterKind::P1P1);
    let shock = |e: &mut Engine<RegistryLookup>| {
        lk::float(e, lk::P0, &[(ManaColor::Red, 1)]);
        lk::cast_at(e, lk::P0, index::SHOCK, &[hercules], &[]);
    };
    lk::attack(&mut e, &[hercules]);
    assert_eq!(counters(&e), 1);
    assert!(keywords(&e, hercules).contains(KeywordSet::INDESTRUCTIBLE));
    lk::block(&mut e, &[(giant, hercules), (bears, hercules)]);
    // How he divides his own four damage is not what this is about.
    pass_until(&mut e, |e| {
        matches!(e.pending(), Pending::ChooseNumber { .. })
    });
    e.apply(lk::P0, PlayerAction::ChooseNumber(4))
        .expect("all four to the first blocker");
    lk::through_combat(&mut e);
    lk::settle(&mut e);
    assert_eq!(counters(&e), 1 + 5, "both blockers at once");
    shock(&mut e);
    assert_eq!(counters(&e), 6, "the second time this turn");

    lk::next_main(&mut e, lk::P0);
    assert!(!keywords(&e, hercules).contains(KeywordSet::INDESTRUCTIBLE));
    shock(&mut e);
    assert_eq!(counters(&e), 6 + 2);
}
