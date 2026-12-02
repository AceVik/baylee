//! `cards/creatures/jud/phantom_tiger.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;
use baylee_card_testkit::card_tests::legends_kit as lk;
use baylee_core::generated::index;

fn phantom_tiger() -> CardIndex {
    card_index("1755b3d4-0e40-40c4-b913-0960d55d411b")
}

/// Phantom Tiger ({2}{G} 1/0 Cat Spirit):
/// "This creature enters with two +1/+1 counters on it."
/// "If damage would be dealt to this creature, prevent that damage. Remove a
/// +1/+1 counter from this creature."
#[test]
fn phantom_tiger_prevents_damage_until_last_counter_then_zero_toughness_dies() {
    let mut e = lk::game(
        SEED,
        &[],
        &[benalish_hero()],
        &[phantom_tiger(), index::SHOCK],
        &[],
    );
    let hero = lk::obj(&e, lk::P1, benalish_hero());

    lk::float(
        &mut e,
        lk::P0,
        &[(ManaColor::Green, 1), (ManaColor::Colorless, 2)],
    );
    cast_with_floating(&mut e, lk::P0, phantom_tiger());
    lk::settle(&mut e);

    let tiger = lk::obj(&e, lk::P0, phantom_tiger());
    assert_eq!(pt(&e, tiger), (3, 2));
    assert_eq!(counters_on(&e, tiger, CounterKind::P1P1), 2);

    reach_their_main_phase(&mut e, lk::P1);
    reach_their_main_phase(&mut e, lk::P0);

    let _ = lk::attack(&mut e, &[tiger]);
    lk::block(&mut e, &[(hero, tiger)]);
    lk::through_combat(&mut e);

    assert!(in_graveyard(&e, lk::P1, benalish_hero()).is_some());
    assert_eq!(counters_on(&e, tiger, CounterKind::P1P1), 1);
    assert_eq!(pt(&e, tiger), (2, 1));
    assert_eq!(lk::damage_on(&e, tiger), 0);

    lk::float(&mut e, lk::P0, &[(ManaColor::Red, 1)]);
    lk::cast_at(&mut e, lk::P0, index::SHOCK, &[tiger], &[]);
    assert!(in_graveyard(&e, lk::P0, phantom_tiger()).is_some());
}
