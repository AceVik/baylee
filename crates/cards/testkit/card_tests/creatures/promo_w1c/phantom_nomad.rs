//! `cards/creatures/jud/phantom_nomad.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;
use baylee_card_testkit::card_tests::legends_kit as lk;
use baylee_core::generated::index;

fn phantom_nomad() -> CardIndex {
    card_index("bf65a7a7-a590-41eb-9844-184e5d63e32a")
}

/// Phantom Nomad ({1}{W} 0/0 Spirit Nomad):
/// "This creature enters with two +1/+1 counters on it."
/// "If damage would be dealt to this creature, prevent that damage. Remove a
/// +1/+1 counter from this creature."
#[test]
fn phantom_nomad_prevents_damage_and_dies_when_last_counter_removed() {
    let mut e = lk::game(
        SEED,
        &[],
        &[],
        &[phantom_nomad(), lightning_bolt(), index::SHOCK],
        &[],
    );
    lk::float(&mut e, lk::P0, &[(ManaColor::White, 2)]);
    cast_with_floating(&mut e, lk::P0, phantom_nomad());
    lk::settle(&mut e);

    let nomad = lk::obj(&e, lk::P0, phantom_nomad());
    assert_eq!(pt(&e, nomad), (2, 2));
    assert_eq!(counters_on(&e, nomad, CounterKind::P1P1), 2);

    lk::float(&mut e, lk::P0, &[(ManaColor::Red, 1)]);
    lk::cast_at(&mut e, lk::P0, lightning_bolt(), &[nomad], &[]);
    assert_eq!(lk::zone_of(&e, nomad), Zone::Battlefield);
    assert_eq!(counters_on(&e, nomad, CounterKind::P1P1), 1);
    assert_eq!(pt(&e, nomad), (1, 1));
    assert_eq!(lk::damage_on(&e, nomad), 0);

    lk::float(&mut e, lk::P0, &[(ManaColor::Red, 1)]);
    lk::cast_at(&mut e, lk::P0, index::SHOCK, &[nomad], &[]);
    assert!(in_graveyard(&e, lk::P0, phantom_nomad()).is_some());
}
