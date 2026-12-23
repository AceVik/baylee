//! Jean-Luc: Faeries grow by the creature types that are there already.

use super::*;
use baylee_card_testkit::card_tests::legends_kit as kit;
use baylee_core::generated::index;
use kit::P0;

const JEAN_LUC: CardIndex = index::JEAN_LUC_MON_CAPITAINE;
const SPRITE: CardIndex = index::ZEPHYR_SPRITE;
const DRONE: CardIndex = index::ASSAULT_DRONE;

/// The counters `card` arrives with beside `board`.
fn counters_on(card: CardIndex, board: &[CardIndex]) -> u16 {
    let mut e = kit::game_now(SEED, board, &[index::SERRA_ANGEL], &[card], &[]);
    kit::float(&mut e, P0, &[(ManaColor::Blue, 1), (ManaColor::Green, 2)]);
    cast_with_floating(&mut e, P0, card);
    kit::settle(&mut e);
    let arrived = e.state().object(kit::obj(&e, P0, card)).unwrap();
    arrived.counters.get(CounterKind::P1P1)
}

/// "Faeries you control enter with an additional +1/+1 counter on them for each
/// creature type among non-Borg creatures you already control": Human, Officer
/// and Bear, each once; not the Borg, not the opponent's Angel, and not the
/// Faerie itself.
#[test]
fn a_faerie_grows_by_the_types_that_are_there() {
    let bears = index::GRIZZLY_BEARS;
    assert_eq!(counters_on(SPRITE, &[JEAN_LUC]), 2);
    assert_eq!(counters_on(SPRITE, &[JEAN_LUC, bears, bears, DRONE]), 3);
    assert_eq!(counters_on(SPRITE, &[JEAN_LUC, SPRITE]), 3);
    assert_eq!(counters_on(SPRITE, &[bears]), 0);
    assert_eq!(counters_on(bears, &[JEAN_LUC]), 0);
}
