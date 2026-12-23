//! Wizard's Spellbook: the die sets the price of the copy, and a twenty
//! copies everything it exiled.

use super::*;
use baylee_card_testkit::card_tests::legends_kit as kit;
use baylee_core::generated::index;
use kit::{P0, P1};

fn card() -> CardIndex {
    card_index("740fe41a-16bb-4c97-a03c-f678f15a0a0c")
}

/// What the d20 showed since `from` entries into the journal.
#[track_caller]
fn roll_since(e: &Engine<RegistryLookup>, from: usize) -> u32 {
    let rolls = e.state().journal.entries()[from..].iter();
    let mut rolls = rolls.filter_map(|entry| match entry.event {
        baylee_engine::event::GameEvent::DiceRolled {
            sides: 20, result, ..
        } => Some(result),
        _ => None,
    });
    rolls.next().expect("a d20 was rolled")
}

/// The table's rows: the copy at its own cost, for {1}, and for nothing. The
/// card itself stays in exile, and one in another graveyard is not touched.
#[test]
fn each_row_of_the_table_has_its_price() {
    let blast = index::LIGHTNING_BLAST;
    let mut played = [false; 3];
    for seed in 0..200 {
        let mut e = kit::game_now(seed, &[card()], &[], &[blast], &[blast]);
        let mine = kit::into_graveyard(&mut e, P0, blast);
        let theirs = kit::into_graveyard(&mut e, P1, blast);
        kit::float(&mut e, P0, &[(ManaColor::Red, 4)]);
        let from = e.state().journal.entries().len();
        activate(&mut e, P0, card(), 0);
        kit::aim(&mut e, &[theirs], &[]);
        pass_until(&mut e, |e| !matches!(e.pending(), Pending::Priority { .. }));
        let roll = roll_since(&e, from);
        kit::resolve_with(&mut e, &[theirs]);
        let row = usize::from(roll > 9) + usize::from(roll > 19);
        assert_eq!(kit::pool_total(&e, P0), [0, 3, 4][row], "a roll of {roll}");
        assert_eq!(kit::life(&e, P0) + kit::life(&e, P1), 36, "a copy was cast");
        assert_eq!(kit::zone_of(&e, theirs), Zone::Exile);
        assert_eq!(kit::zone_of(&e, mine), Zone::Graveyard);
        played[row] = true;
        if played == [true; 3] {
            break;
        }
    }
    assert_eq!(played, [true; 3]);
}

/// "Copy each card exiled with this artifact": on a twenty the card of an
/// earlier turn is copied as well, and any number of the copies are cast.
#[test]
fn a_twenty_copies_what_was_exiled_before_as_well() {
    let blast = index::LIGHTNING_BLAST;
    for seed in 0..400 {
        let mut e = kit::game_now(seed, &[card()], &[], &[blast, blast], &[]);
        let first = kit::into_graveyard(&mut e, P0, blast);
        let second = kit::into_graveyard(&mut e, P0, blast);
        activate(&mut e, P0, card(), 0);
        kit::aim(&mut e, &[first], &[]);
        // Without mana the copy can't be cast unless the die says nothing.
        kit::resolve_with(&mut e, &[]);
        kit::next_main(&mut e, P0);
        let from = e.state().journal.entries().len();
        activate(&mut e, P0, card(), 0);
        kit::aim(&mut e, &[second], &[]);
        let lives = kit::life(&e, P0) + kit::life(&e, P1);
        kit::resolve_with(&mut e, &[first, second]);
        let copies = if roll_since(&e, from) == 20 { 2 } else { 0 };
        assert_eq!(kit::life(&e, P0) + kit::life(&e, P1), lives - 4 * copies);
        if copies == 2 {
            return;
        }
    }
    panic!("no twenty in all these games");
}
