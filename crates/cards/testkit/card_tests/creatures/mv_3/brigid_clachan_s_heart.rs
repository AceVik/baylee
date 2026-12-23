//! Brigid: gathers the clachan, and lives on it.

use super::*;
use baylee_card_testkit::card_tests::legends_kit as kit;
use baylee_core::generated::index;
use kit::{P0, P1};

const BRIGID: CardIndex = index::BRIGID_CLACHAN_S_HEART;
const BEARS: CardIndex = index::GRIZZLY_BEARS;

/// The creatures of seat 0.
fn crowd(e: &Engine<RegistryLookup>) -> usize {
    let state = e.state();
    let field = state.zones.list(ZoneLocation::Battlefield);
    field
        .iter()
        .filter(|id| state.object(**id).is_some_and(|o| o.controller == P0))
        .count()
}

/// Seat 0's next first main phase, where `mana` answers her question.
#[track_caller]
fn turn_her(e: &mut Engine<RegistryLookup>, mana: ManaColor) {
    pass_until(e, |e| e.state().turn.active == P1);
    pass_until(e, |e| {
        e.state().turn.active == P0 && e.state().turn.phase == Phase::FirstMain
    });
    kit::float(e, P0, &[(mana, 1)]);
    assert_eq!(kit::until_asked(e), P0);
    kit::yes_no(e, true);
    pass_until(e, stack_is_empty);
}

/// "Whenever this creature enters or transforms into Brigid, Clachan's Heart,
/// create a 1/1 green and white Kithkin creature token", and "you may pay {G}.
/// If you do, transform Brigid" there and {W} back.
#[test]
fn she_brings_a_kithkin_each_time_she_is_the_heart() {
    let mut e = kit::game_now(SEED, &[BEARS], &[], &[BRIGID], &[]);
    kit::float(&mut e, P0, &[(ManaColor::White, 3)]);
    kit::cast_at(&mut e, P0, BRIGID, &[], &[]);
    assert_eq!(crowd(&e), 3);
    turn_her(&mut e, ManaColor::Green);
    assert_eq!(crowd(&e), 3, "the Mind brings nobody");
    let brigid = kit::obj(&e, P0, BRIGID);
    // "Add X {G} or X {W}, where X is the number of other creatures you
    // control": one color for all of it.
    e.apply(P0, PlayerAction::ActivateManaAbility { source: brigid })
        .unwrap();
    if matches!(e.pending(), Pending::ChooseColor { .. }) {
        e.apply(P0, PlayerAction::ChooseColor(ManaColor::White))
            .unwrap();
    }
    assert_eq!(kit::pool_of(&e, P0, ManaColor::White), 2);
    assert_eq!(kit::pool_total(&e, P0), 2);
    turn_her(&mut e, ManaColor::White);
    assert_eq!(crowd(&e), 4);
}
