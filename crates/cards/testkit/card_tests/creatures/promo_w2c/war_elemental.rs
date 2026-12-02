//! `cards/creatures/mrd/war_elemental.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;
use baylee_card_testkit::card_tests::legends_kit as lk;
use baylee_core::generated::index;

fn war_elemental() -> CardIndex {
    card_index("07947d01-ebb1-46b7-9bdd-ea00e034805b")
}

/// War Elemental ({R}{R}{R} 1/1 Elemental):
/// "When this creature enters, sacrifice it unless an opponent was dealt damage
/// this turn."
/// "Whenever an opponent is dealt damage, put that many +1/+1 counters on
/// this creature."
#[test]
fn war_elemental_sacrificed_unless_opponent_damaged_this_turn() {
    let mut e = lk::game(SEED, &[], &[], &[war_elemental()], &[]);
    lk::float(&mut e, lk::P0, &[(ManaColor::Red, 3)]);
    cast_with_floating(&mut e, lk::P0, war_elemental());
    lk::settle(&mut e);

    assert!(in_graveyard(&e, lk::P0, war_elemental()).is_some());
    assert!(on_battlefield(&e, lk::P0, war_elemental()).is_none());
}

#[test]
fn war_elemental_survives_after_opponent_damage_and_grows_on_damage() {
    let mut e = lk::game(
        SEED,
        &[],
        &[],
        &[lightning_bolt(), war_elemental(), index::SHOCK],
        &[],
    );
    lk::float(&mut e, lk::P0, &[(ManaColor::Red, 1)]);
    lk::cast_at(&mut e, lk::P0, lightning_bolt(), &[], &[lk::P1]);
    assert_eq!(lk::life(&e, lk::P1), 17);

    lk::float(&mut e, lk::P0, &[(ManaColor::Red, 3)]);
    cast_with_floating(&mut e, lk::P0, war_elemental());
    lk::settle(&mut e);

    let elem = lk::obj(&e, lk::P0, war_elemental());
    assert_eq!(pt(&e, elem), (1, 1));

    lk::float(&mut e, lk::P0, &[(ManaColor::Red, 1)]);
    lk::cast_at(&mut e, lk::P0, index::SHOCK, &[], &[lk::P1]);

    assert_eq!(lk::life(&e, lk::P1), 15);
    assert_eq!(counters_on(&e, elem, CounterKind::P1P1), 2);
    assert_eq!(pt(&e, elem), (3, 3));
}
