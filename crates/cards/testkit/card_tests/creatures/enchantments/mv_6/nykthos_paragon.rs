//! `cards/creatures/enchantments/mv_6/nykthos_paragon.rs`, played.

#[allow(clippy::wildcard_imports)] // the parent's vocabulary and helpers
use super::*;
use baylee_card_testkit::card_tests::legends_kit as kit;
use baylee_core::generated::index;
use kit::{P0, P1};

fn paragon() -> CardIndex {
    card_index("367ac7e2-5056-48f3-a296-87d6cb1f7b54")
}

fn board(salves: usize) -> Engine<RegistryLookup> {
    let mut hand = vec![index::HEALING_SALVE; salves];
    hand.push(index::CLOUDSHIFT);
    kit::game_now(
        SEED,
        &[paragon(), index::GRIZZLY_BEARS],
        &[index::HILL_GIANT],
        &hand,
        &[],
    )
}

/// `target` gains 3 life off my Healing Salve. Returns whether I was asked
/// about the counters, and answers `yes`.
fn gain(e: &mut Engine<RegistryLookup>, target: PlayerId, yes: bool) -> bool {
    kit::float(e, P0, &[(ManaColor::White, 1)]);
    let before = kit::life(e, target);
    kit::announce(e, P0, index::HEALING_SALVE, 0, 0, &[], &[target]);
    pass_until(e, |e| {
        matches!(e.pending(), Pending::YesNo { .. }) || stack_is_empty(e)
    });
    assert_eq!(kit::life(e, target), before + 3);
    let asked = matches!(e.pending(), Pending::YesNo { player: P0, .. });
    if asked {
        kit::yes_no(e, yes);
        kit::settle(e);
    }
    asked
}

/// The +1/+1 counters on my Bears, my Paragon and the opponent's Giant.
fn counters(e: &Engine<RegistryLookup>) -> [u16; 3] {
    [
        kit::obj(e, P0, index::GRIZZLY_BEARS),
        kit::obj(e, P0, paragon()),
        kit::obj(e, P1, index::HILL_GIANT),
    ]
    .map(|id| counters_on(e, id, CounterKind::P1P1))
}

#[test]
fn that_many_counters_on_each_creature_you_control_once_each_turn() {
    let mut e = board(5);
    assert!(!gain(&mut e, P1, true), "an opponent's life is not yours");
    assert!(gain(&mut e, P0, false));
    assert_eq!(counters(&e), [0, 0, 0], "declined");
    assert!(gain(&mut e, P0, true), "declining spent nothing");
    assert_eq!(counters(&e), [3, 3, 0]);
    assert!(!gain(&mut e, P0, true), "done this turn");
    assert_eq!(counters(&e), [3, 3, 0]);

    // The opponent's turn is a new turn too.
    reach_their_main_phase(&mut e, P1);
    kit::pass_once(&mut e);
    assert!(gain(&mut e, P0, true));
    assert_eq!(counters(&e), [6, 6, 0]);
}

#[test]
fn a_paragon_that_left_and_returned_may_do_it_again() {
    let mut e = board(2);
    assert!(gain(&mut e, P0, true));
    let old = kit::obj(&e, P0, paragon());
    kit::float(&mut e, P0, &[(ManaColor::White, 1)]);
    kit::cast_at(&mut e, P0, index::CLOUDSHIFT, &[old], &[]);
    assert_eq!(counters(&e), [3, 0, 0], "a new permanent");
    assert!(gain(&mut e, P0, true));
    assert_eq!(counters(&e), [6, 3, 0]);
}
