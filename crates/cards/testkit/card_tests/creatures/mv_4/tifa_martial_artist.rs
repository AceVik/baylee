//! Tifa: one strong hit, and everybody goes again.

use super::*;
use baylee_card_testkit::card_tests::legends_kit as kit;
use baylee_core::generated::index;
use kit::{P0, P1};

const TIFA: CardIndex = index::TIFA_MARTIAL_ARTIST;
const BEARS: CardIndex = index::GRIZZLY_BEARS;

/// Life of seat 1 after a turn in which Tifa, with `counters` +1/+1 counters,
/// and the Bears attack as often as they can.
#[track_caller]
fn turn_with(counters: u16) -> i32 {
    let mut e = kit::game_now(SEED, &[TIFA, BEARS], &[], &[], &[]);
    let (tifa, bears) = (kit::obj(&e, P0, TIFA), kit::obj(&e, P0, BEARS));
    kit::set_counters(&mut e, tifa, CounterKind::P1P1, counters);
    for combat in 0..4 {
        pass_until(&mut e, |e| {
            matches!(e.pending(), Pending::ChooseAttackers { .. }) || e.state().turn.active == P1
        });
        if e.state().turn.active == P1 {
            assert_eq!(combat, if counters == 2 { 2 } else { 1 }, "combat phases");
            break;
        }
        kit::declare(&mut e, &[tifa, bears]);
    }
    kit::life(&e, P1)
}

/// "Whenever one or more creatures you control with power 7 or greater deal
/// combat damage to a player, untap all creatures you control. If it's the
/// first combat phase of your turn, there is an additional combat phase".
/// Melee makes the four and two counters a seven, and the second combat gives
/// no third.
#[test]
fn seven_power_untaps_everybody_for_one_more_combat() {
    assert_eq!(turn_with(2), 20 - 2 * (7 + 2));
    assert_eq!(turn_with(1), 20 - (6 + 2));
}
