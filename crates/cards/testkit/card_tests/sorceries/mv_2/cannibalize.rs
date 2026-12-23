//! Cannibalize — {1}{B} — Sorcery
//! One is eaten and the other grows.

use super::*;
use baylee_card_testkit::card_tests::legends_kit as kit;
use baylee_core::generated::index;
use kit::{P0, P1};

fn card() -> CardIndex {
    card_index("bf044267-92b9-4983-964f-2bc4ecf76bce")
}

/// "Choose two target creatures controlled by the same player. Exile one of
/// those creatures and put two +1/+1 counters on the other." The first target is
/// the one that is exiled, so the counters must not go by the order of the
/// targets.
#[test]
fn the_survivor_takes_the_counters_in_either_order() {
    for first in [true, false] {
        let (bears, elf) = (index::GRIZZLY_BEARS, index::LLANOWAR_ELVES);
        let mut e = kit::game_now(SEED, &[bears, elf], &[], &[card()], &[]);
        let pair = [bears, elf].map(|c| kit::obj(&e, P0, c));
        let (eaten, fed) = if first {
            (pair[0], pair[1])
        } else {
            (pair[1], pair[0])
        };
        let before = pt(&e, fed);
        kit::float(
            &mut e,
            P0,
            &[(ManaColor::Black, 1), (ManaColor::Colorless, 1)],
        );
        cast_with_floating(&mut e, P0, card());
        kit::aim(&mut e, &pair, &[]);
        let (player, options) = kit::card_choice(&mut e);
        assert_eq!((player, options.len()), (P0, 2));
        kit::choose(&mut e, &[eaten]);
        kit::settle(&mut e);
        assert_eq!(kit::zone_of(&e, eaten), Zone::Exile);
        assert_eq!(counters_on(&e, fed, CounterKind::P1P1), 2);
        assert_eq!(pt(&e, fed), (before.0 + 2, before.1 + 2));
    }
}

/// One creature on each side is no pair.
#[test]
fn two_controllers_are_no_target() {
    let mut e = kit::game_now(
        SEED,
        &[index::GRIZZLY_BEARS],
        &[index::HILL_GIANT],
        &[card()],
        &[],
    );
    kit::float(
        &mut e,
        P0,
        &[(ManaColor::Black, 1), (ManaColor::Colorless, 1)],
    );
    assert!(!kit::castable(&e, P0, card()));
}
