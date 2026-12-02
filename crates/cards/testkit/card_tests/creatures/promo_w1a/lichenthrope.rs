//! `cards/creatures/promo_w1a/lichenthrope.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;
use baylee_card_testkit::card_tests::legends_kit as lk;

fn lichenthrope() -> CardIndex {
    card_index("ee7f698d-55c5-4a7a-803d-304febe6a758")
}

/// Lichenthrope ({3}{G}{G} 5/5 Plant Fungus):
/// "If damage would be dealt to this creature, put that many -1/-1 counters on
/// it instead.
/// At the beginning of your upkeep, remove a -1/-1 counter from this creature."
#[test]
fn lichenthrope_replaces_damage_with_minus_counters_and_removes_one_each_upkeep() {
    let mut e = lk::game(
        SEED,
        &[lichenthrope()],
        &[grizzly_bears()],
        &[lightning_bolt()],
        &[],
    );
    let lich = lk::obj(&e, lk::P0, lichenthrope());
    let bears = lk::obj(&e, lk::P1, grizzly_bears());
    assert_eq!(pt(&e, lich), (5, 5));

    // Spell damage is replaced by -1/-1 counters, with 0 damage marked.
    lk::float(&mut e, lk::P0, &[(ManaColor::Red, 1)]);
    lk::cast_at(&mut e, lk::P0, lightning_bolt(), &[lich], &[]);
    assert_eq!(lk::damage_on(&e, lich), 0);
    assert_eq!(counters_on(&e, lich, CounterKind::M1M1), 3);
    assert_eq!(pt(&e, lich), (2, 2));

    // At the beginning of P0's next upkeep, one -1/-1 counter is removed.
    reach_their_main_phase(&mut e, lk::P1);
    reach_their_main_phase(&mut e, lk::P0);
    assert_eq!(counters_on(&e, lich, CounterKind::M1M1), 2);
    assert_eq!(pt(&e, lich), (3, 3));

    // Combat damage from a 2/2 blocker is also replaced by two -1/-1 counters.
    let _ = lk::attack(&mut e, &[lich]);
    lk::block(&mut e, &[(bears, lich)]);
    lk::through_combat(&mut e);
    assert!(in_graveyard(&e, lk::P1, grizzly_bears()).is_some());
    assert_eq!(lk::damage_on(&e, lich), 0);
    assert_eq!(counters_on(&e, lich, CounterKind::M1M1), 4);
    assert_eq!(pt(&e, lich), (1, 1));
}
