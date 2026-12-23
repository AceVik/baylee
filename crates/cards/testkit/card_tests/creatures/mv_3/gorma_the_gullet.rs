//! Gorma, the Gullet: it feeds on the dead, and so do those who come after them.

use super::*;
use baylee_card_testkit::card_tests::legends_kit as kit;
use baylee_core::generated::index;
use kit::{P0, P1};

const GORMA: CardIndex = index::GORMA_THE_GULLET;
const BEARS: CardIndex = index::GRIZZLY_BEARS;
const SERRA: CardIndex = index::SERRA_ANGEL;
const MURDER: CardIndex = index::MURDER;

/// "Whenever another creature you control dies, put a +1/+1 counter on Gorma.
/// Nontoken creatures you control enter with an additional +1/+1 counter on
/// them for each creature that died under your control this turn": two of
/// yours, not the one of the other seat.
#[test]
fn two_of_yours_died_and_the_next_one_is_bigger() {
    let mut e = kit::game_now(
        SEED,
        &[GORMA, BEARS, SERRA],
        &[SERRA],
        &[MURDER, MURDER, MURDER, BEARS],
        &[],
    );
    let gorma = kit::obj(&e, P0, GORMA);
    let dead = [
        kit::obj(&e, P0, BEARS),
        kit::obj(&e, P0, SERRA),
        kit::obj(&e, P1, SERRA),
    ];
    for victim in dead {
        kit::float(&mut e, P0, &[(ManaColor::Black, 3)]);
        kit::cast_at(&mut e, P0, MURDER, &[victim], &[]);
    }
    assert_eq!(pt(&e, gorma), (3, 3));
    kit::float(&mut e, P0, &[(ManaColor::Green, 2)]);
    kit::cast_at(&mut e, P0, BEARS, &[], &[]);
    let bears = kit::obj(&e, P0, BEARS);
    assert_eq!(pt(&e, bears), (4, 4));
}

/// A creature you took dies under your control, whosever graveyard it goes to.
#[test]
fn a_borrowed_creature_counts_where_it_died() {
    let mut e = kit::game_now(
        SEED,
        &[GORMA],
        &[SERRA],
        &[index::CONTROL_MAGIC, MURDER, BEARS],
        &[],
    );
    let serra = kit::obj(&e, P1, SERRA);
    kit::float(&mut e, P0, &[(ManaColor::Blue, 4)]);
    kit::cast_at(&mut e, P0, index::CONTROL_MAGIC, &[serra], &[]);
    kit::float(&mut e, P0, &[(ManaColor::Black, 3)]);
    kit::cast_at(&mut e, P0, MURDER, &[serra], &[]);
    kit::float(&mut e, P0, &[(ManaColor::Green, 2)]);
    kit::cast_at(&mut e, P0, BEARS, &[], &[]);
    let bears = kit::obj(&e, P0, BEARS);
    assert_eq!(pt(&e, bears), (3, 3));
}
