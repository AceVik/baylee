//! `voltstorm_angel.rs`, played.

#[allow(clippy::wildcard_imports)] // the parent's vocabulary and helpers
use super::*;
use baylee_card_testkit::card_tests::legends_kit::{self as lk, P0, P1};
use baylee_core::generated::index;

/// Three energy when it enters, two of them for a mode at combat.
#[test]
fn two_energy_buy_one_of_the_modes() {
    let angel = card_index("836609f7-48b8-47b0-9af6-94150b048251");
    let mut e = lk::game_now(SEED, &[index::GRIZZLY_BEARS], &[], &[angel], &[]);
    let bears = lk::obj(&e, P0, index::GRIZZLY_BEARS);
    lk::float(&mut e, P0, &[(ManaColor::White, 5)]);
    lk::cast_at(&mut e, P0, angel, &[], &[]);
    let energy = |e: &Engine<RegistryLookup>| e.state().players[0].counters_of(CounterKind::Energy);
    assert_eq!(energy(&e), 3);
    lk::until_asked(&mut e);
    e.apply(P0, PlayerAction::YesNo(true)).unwrap();
    for _ in 0..8 {
        match e.pending().clone() {
            Pending::Priority { .. } if stack_is_empty(&e) => break,
            Pending::Priority { .. } => lk::pass_once(&mut e),
            Pending::ChooseNumber { player, min, .. } => {
                e.apply(player, PlayerAction::ChooseNumber(min)).unwrap();
            }
            Pending::ChooseCastMode {
                player, options, ..
            } => {
                let index = usize::try_from(options[1].index).unwrap();
                e.apply(player, PlayerAction::ChooseMode(index)).unwrap();
            }
            other => panic!("unexpected {other:?}"),
        }
    }
    assert_eq!(energy(&e), 1);
    assert_eq!(pt(&e, bears), (3, 3));
    let source = lk::obj(&e, P0, angel);
    assert_eq!(pt(&e, source), (4, 4), "other creatures");
}
