//! Pearl Collector (MBC), played.

use super::*;
use baylee_card_testkit::card_tests::legends_kit as lk;
use baylee_core::generated::index;

fn collector() -> CardIndex {
    card_index("a5ce937f-425f-4c24-a9d3-1bf8a244632b")
}

/// "Deathtouch, lifelink. At the beginning of your second main phase, if you
/// gained 4 or more life this turn, conjure a card named Mox Pearl into your
/// hand. This ability triggers only once. {2}{W}: Another target creature
/// perpetually gains lifelink."
#[test]
fn pearl_collector_conjures_one_mox_for_four_life_and_teaches_lifelink_for_good() {
    let goblin_card = index::MONS_S_GOBLIN_RAIDERS;
    let mut e = lk::game_now(
        SEED,
        &[collector(), goblin_card],
        &[],
        &[index::UNSUMMON],
        &[],
    );
    let warlock = lk::obj(&e, lk::P0, collector());
    let goblin = lk::obj(&e, lk::P0, goblin_card);
    let both = KeywordSet::DEATHTOUCH.union(KeywordSet::LIFELINK);
    assert!(keywords(&e, warlock).contains(both));
    let mox = |e: &Engine<RegistryLookup>| in_hand(e, lk::P0, index::MOX_PEARL).is_some();
    // One attack with both, up to the second main phase's end of triggers:
    // the life it gained.
    let gained = |e: &mut Engine<RegistryLookup>| {
        let before = lk::life(e, lk::P0);
        lk::attack(e, &[warlock, goblin]);
        lk::through_combat(e);
        lk::settle(e);
        lk::life(e, lk::P0) - before
    };

    assert_eq!(gained(&mut e), 3);
    assert!(!mox(&e), "three life is not enough");
    lk::float(&mut e, lk::P0, &[(ManaColor::White, 3)]);
    activate(&mut e, lk::P0, collector(), 1);
    let Pending::ChooseTargets { options, .. } = e.pending().clone() else {
        panic!("a target, got {:?}", e.pending())
    };
    assert_eq!(options, [goblin], "another creature");
    lk::aim(&mut e, &[goblin], &[]);
    lk::settle(&mut e);
    assert!(keywords(&e, goblin).contains(KeywordSet::LIFELINK));

    lk::next_main(&mut e, lk::P0);
    assert_eq!(gained(&mut e), 3 + 1);
    assert!(mox(&e), "four life");
    cast_with_floating(&mut e, lk::P0, index::MOX_PEARL);
    lk::settle(&mut e);
    assert!(on_battlefield(&e, lk::P0, index::MOX_PEARL).is_some());

    lk::next_main(&mut e, lk::P0);
    assert_eq!(gained(&mut e), 4);
    assert!(!mox(&e), "it triggers only once");

    // The card keeps it through a hand and the stack.
    lk::float(&mut e, lk::P0, &[(ManaColor::Blue, 1)]);
    lk::cast_at(&mut e, lk::P0, index::UNSUMMON, &[goblin], &[]);
    lk::float(&mut e, lk::P0, &[(ManaColor::Red, 1)]);
    lk::cast_at(&mut e, lk::P0, goblin_card, &[], &[]);
    let again = lk::obj(&e, lk::P0, goblin_card);
    assert!(keywords(&e, again).contains(KeywordSet::LIFELINK));
}
