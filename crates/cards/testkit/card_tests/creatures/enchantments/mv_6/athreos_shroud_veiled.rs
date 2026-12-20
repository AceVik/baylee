//! `creatures/enchantments/mv_6/athreos_shroud_veiled.rs`, played.

#[allow(clippy::wildcard_imports)] // the parent's vocabulary and helpers
use super::*;
use baylee_card_testkit::card_tests::legends_kit as lk;
use baylee_core::generated::index;

const P0: PlayerId = PlayerId::new(0);
const P1: PlayerId = PlayerId::new(1);

fn athreos() -> CardIndex {
    card_index("9aacc1ce-8d0d-4a24-9a15-74635f2f127d")
}

fn is_creature(e: &Engine<RegistryLookup>, id: ObjectId) -> bool {
    e.state()
        .object(id)
        .expect("object exists")
        .characteristics()
        .types
        .contains(baylee_core::types::TypeSet::CREATURE)
}

/// Plays to P0's end step and puts the coin on `creature`.
fn coin(e: &mut Engine<RegistryLookup>, creature: ObjectId) {
    pass_until(e, |e| matches!(e.pending(), Pending::ChooseTargets { .. }));
    assert_eq!(e.state().turn.active, P0, "at your end step");
    assert_eq!(e.state().turn.step, Step::End);
    lk::aim(e, &[creature], &[]);
    lk::settle(e);
    assert_eq!(coins(e, creature), 1);
}

fn coins(e: &Engine<RegistryLookup>, id: ObjectId) -> u16 {
    e.state()
        .object(id)
        .expect("object exists")
        .counters
        .get(baylee_cards_dsl::counters::COIN)
}

/// "As long as your devotion to white and black is less than seven, Athreos
/// isn't a creature.": two from himself, three from Benalish Marshal, two
/// from White Knight.
#[test]
fn athreos_is_a_creature_from_seven_devotion_to_white_and_black() {
    let mut e = lk::game_now(
        SEED,
        &[athreos(), index::BENALISH_MARSHAL],
        &[],
        &[index::WHITE_KNIGHT],
        &[],
    );
    let god = lk::obj(&e, P0, athreos());
    assert!(!is_creature(&e, god), "five is less than seven");
    lk::float(&mut e, P0, &[(ManaColor::White, 2)]);
    lk::cast_at(&mut e, P0, index::WHITE_KNIGHT, &[], &[]);
    assert!(is_creature(&e, god), "seven is not");
    // "Another target creature": himself is not on the menu.
    pass_until(&mut e, |e| {
        matches!(e.pending(), Pending::ChooseTargets { .. })
    });
    let Pending::ChooseTargets { options, .. } = e.pending() else {
        unreachable!()
    };
    // White Knight has protection from black, and Athreos is black.
    let marshal = lk::obj(&e, P0, index::BENALISH_MARSHAL);
    assert_eq!(options, &[marshal], "another creature, not Athreos");
}

/// An opponent's creature with a coin counter dies and returns under P0's
/// control; its second death, without a counter, is final.
#[test]
fn athreos_returns_a_coined_creature_that_dies_under_your_control() {
    let mut e = lk::game_now(
        SEED,
        &[athreos()],
        &[index::GRIZZLY_BEARS, index::HILL_GIANT],
        &[],
        &[],
    );
    let bears = lk::obj(&e, P1, index::GRIZZLY_BEARS);
    let giant = lk::obj(&e, P1, index::HILL_GIANT);
    coin(&mut e, bears);

    kill(&mut e, giant);
    assert_eq!(
        lk::zone_of(&e, giant),
        Zone::Graveyard,
        "no coin, no return"
    );
    kill(&mut e, bears);
    let back = lk::obj(&e, P0, index::GRIZZLY_BEARS);
    assert_eq!(e.state().object(back).unwrap().owner, P1);
    assert_eq!(coins(&e, back), 0, "a new object without the counter");
    kill(&mut e, back);
    assert_eq!(lk::zone_of(&e, back), Zone::Graveyard);
}

/// "or is put into exile": Swords to Plowshares on P0's own coined creature
/// brings it back too.
#[test]
fn athreos_returns_a_coined_creature_that_is_exiled() {
    let mut e = lk::game_now(
        SEED,
        &[athreos(), index::GRIZZLY_BEARS],
        &[index::HILL_GIANT],
        &[index::SWORDS_TO_PLOWSHARES, index::SWORDS_TO_PLOWSHARES],
        &[],
    );
    let bears = lk::obj(&e, P0, index::GRIZZLY_BEARS);
    let giant = lk::obj(&e, P1, index::HILL_GIANT);
    coin(&mut e, giant);
    pass_until(
        &mut e,
        |e| matches!(e.pending(), Pending::Priority { player, .. } if *player == P0),
    );
    lk::float(&mut e, P0, &[(ManaColor::White, 2)]);
    lk::cast_at(&mut e, P0, index::SWORDS_TO_PLOWSHARES, &[bears], &[]);
    assert_eq!(lk::zone_of(&e, bears), Zone::Exile, "no coin, no return");
    lk::float(&mut e, P0, &[(ManaColor::White, 1)]);
    lk::cast_at(&mut e, P0, index::SWORDS_TO_PLOWSHARES, &[giant], &[]);
    assert!(
        on_battlefield(&e, P0, index::HILL_GIANT).is_some(),
        "under P0's control"
    );
}
