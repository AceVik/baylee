//! Thunderous Velocipede: one counter for a cheap creature, three for a dear
//! one.

use super::*;
use baylee_card_testkit::card_tests::legends_kit as kit;
use baylee_core::generated::index;
use kit::P0;

fn card() -> CardIndex {
    card_index("899007b5-6a07-4491-9104-bb537106b07d")
}

/// "Each other Vehicle and creature you control enters with an additional
/// +1/+1 counter on it if its mana value is 4 or less. Otherwise, it enters
/// with three additional +1/+1 counters on it."
#[test]
fn the_mana_value_decides_the_counters() {
    let (bears, angel) = (index::GRIZZLY_BEARS, index::SERRA_ANGEL);
    let mut e = kit::game_now(SEED, &[card()], &[], &[bears, angel], &[]);
    kit::float(
        &mut e,
        P0,
        &[(ManaColor::Green, 1), (ManaColor::Colorless, 1)],
    );
    kit::cast_at(&mut e, P0, bears, &[], &[]);
    kit::float(
        &mut e,
        P0,
        &[(ManaColor::White, 2), (ManaColor::Colorless, 3)],
    );
    kit::cast_at(&mut e, P0, angel, &[], &[]);
    let (small, big) = (kit::obj(&e, P0, bears), kit::obj(&e, P0, angel));
    assert_eq!(pt(&e, small), (3, 3));
    assert_eq!(counters_on(&e, small, CounterKind::P1P1), 1);
    assert_eq!(pt(&e, big), (7, 7));
    assert_eq!(counters_on(&e, big, CounterKind::P1P1), 3);
}
