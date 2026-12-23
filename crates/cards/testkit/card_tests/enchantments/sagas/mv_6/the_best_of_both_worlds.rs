//! The Best of Both Worlds: a creature assimilated, made strong and sent home.

use super::*;
use baylee_card_testkit::card_tests::legends_kit as kit;
use baylee_core::generated::index;
use baylee_core::generated::subtypes::creature;
use kit::{P0, P1};

const WORLDS: CardIndex = index::THE_BEST_OF_BOTH_WORLDS;
const ANGEL: CardIndex = index::SERRA_ANGEL;
const MEMNITE: CardIndex = index::MEMNITE;
const BEARS: CardIndex = index::GRIZZLY_BEARS;

fn traits(e: &Engine<RegistryLookup>, id: ObjectId) -> (TypeSet, [bool; 2], Option<i16>) {
    let c = e.state().object(id).unwrap().characteristics();
    let is = [creature::BORG, creature::ANGEL].map(|kind| c.subtypes.contains(kind));
    (c.types, is, c.power)
}

fn controller(e: &Engine<RegistryLookup>, id: ObjectId) -> PlayerId {
    e.state().object(id).unwrap().controller
}

/// Chapter I assimilates the Angel; the artifact creature beside it and my own
/// Bears are no targets.
fn assimilated(hand: &[CardIndex]) -> (Engine<RegistryLookup>, ObjectId) {
    let hand = [&[WORLDS], hand].concat();
    let mut e = kit::game_now(SEED, &[MEMNITE, BEARS], &[ANGEL, MEMNITE], &hand, &[]);
    let angel = kit::obj(&e, P1, ANGEL);
    let mana = [(ManaColor::White, 5), (ManaColor::Blue, 1)];
    kit::float(&mut e, P0, &mana);
    cast_with_floating(&mut e, P0, WORLDS);
    assert_eq!(pass_until_targets(&mut e, P0), [angel]);
    kit::aim(&mut e, &[angel], &[]);
    kit::settle(&mut e);
    (e, angel)
}

/// "I — Assimilate target nonartifact creature an opponent controls. II —
/// Artifact creatures you control get +2/+2 until end of turn. III — Exile the
/// Borg assimilated with this Saga, then return it to the battlefield under
/// its owner's control."
#[test]
fn the_angel_becomes_a_borg_and_goes_home() {
    let (mut e, angel) = assimilated(&[]);
    let borg = TypeSet::ARTIFACT.union(TypeSet::CREATURE);
    assert_eq!(controller(&e, angel), P0);
    assert_eq!(traits(&e, angel), (borg, [true, false], Some(5)));
    let [mine, theirs] = [P0, P1].map(|seat| kit::obj(&e, seat, MEMNITE));
    let bears = kit::obj(&e, P0, BEARS);

    kit::next_main(&mut e, P0);
    assert_eq!(traits(&e, angel).2, Some(7), "chapter II");
    assert_eq!(
        [mine, theirs, bears].map(|id| traits(&e, id).2),
        [Some(3), Some(1), Some(2)]
    );

    kit::next_main(&mut e, P0);
    assert_eq!(controller(&e, angel), P1);
    assert_eq!(
        traits(&e, angel),
        (TypeSet::CREATURE, [false, true], Some(4))
    );
    assert_eq!(kit::obj(&e, P1, ANGEL), angel);
    assert_eq!(kit::obj(&e, P0, MEMNITE), mine, "only the one assimilated");
    assert!(
        on_battlefield(&e, P0, WORLDS).is_none(),
        "sacrificed after III"
    );
}

/// The Saga leaves in response to its last chapter, which still knows what was
/// assimilated with it (CR 113.7a).
#[test]
fn the_last_chapter_outlives_the_saga() {
    let (mut e, angel) = assimilated(&[index::DISENCHANT]);
    let saga = kit::obj(&e, P0, WORLDS);
    kit::next_main(&mut e, P0);
    pass_until(&mut e, |e| e.state().turn.active == P1);
    pass_until(&mut e, |e| {
        e.state().turn.active == P0
            && !e.state().zones.stack_is_empty()
            && matches!(e.pending(), Pending::Priority { player, .. } if *player == P0)
    });
    kit::float(&mut e, P0, &[(ManaColor::White, 2)]);
    cast_with_floating(&mut e, P0, index::DISENCHANT);
    kit::aim(&mut e, &[saga], &[]);
    kit::settle(&mut e);
    assert_eq!(kit::zone_of(&e, saga), Zone::Graveyard);
    assert_eq!(controller(&e, angel), P1);
    assert_eq!(traits(&e, angel).1, [false, true]);
}

/// A creature that went away and came back is another object, which no chapter
/// assimilated (CR 400.7).
#[test]
fn a_new_angel_is_left_alone() {
    let (mut e, angel) = assimilated(&[index::UNSUMMON]);
    kit::float(&mut e, P0, &[(ManaColor::Blue, 1)]);
    kit::cast_at(&mut e, P0, index::UNSUMMON, &[angel], &[]);
    kit::next_main(&mut e, P1);
    kit::float(&mut e, P1, &[(ManaColor::White, 5)]);
    cast_with_floating(&mut e, P1, ANGEL);
    kit::settle(&mut e);
    let version = |e: &Engine<RegistryLookup>| e.state().object(angel).unwrap().version;
    let before = version(&e);
    kit::next_main(&mut e, P0);
    kit::next_main(&mut e, P0);
    assert!(
        on_battlefield(&e, P0, WORLDS).is_none(),
        "chapter III is over"
    );
    assert_eq!((version(&e), controller(&e, angel)), (before, P1));
}
