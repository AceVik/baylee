//! `crates/cards/sets/2019/src/pwar/ral_storm_conduit.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;

fn ral_storm_conduit() -> CardIndex {
    card_index("b7da26c9-78a6-41c5-a5ef-6555e8274d7a")
}

#[test]
fn ral_storm_conduit_scries_copies_sorcery_and_pings_twice() {
    let (mut e, p0, p1) = pw_start(
        Duel::new(SEED, island())
            .battlefield(0, &[ral_storm_conduit()])
            .hand(0, &[counsel_of_the_soratami()]),
    );
    let ral = on_battlefield(&e, p0, ral_storm_conduit()).expect("Ral");

    activate(&mut e, p0, ral_storm_conduit(), 1);
    pass_until(&mut e, |eng| {
        matches!(eng.pending(), Pending::Arrange { .. })
    });
    let Pending::Arrange { cards, .. } = e.pending().clone() else {
        unreachable!();
    };
    e.apply(p0, look_answer(&cards, &[])).unwrap();
    pass_until(&mut e, stack_is_empty);
    assert_eq!(counters_on(&e, ral, CounterKind::Loyalty), 6);

    cross_turn(&mut e, p0, p1);
    activate(&mut e, p0, ral_storm_conduit(), 2);
    pass_until(&mut e, stack_is_empty);
    assert_eq!(counters_on(&e, ral, CounterKind::Loyalty), 4);

    float_all_mana(&mut e, p0, 4);
    let hand_before = e.state().zones.list(ZoneLocation::Hand(p0)).len();
    cast_with_floating(&mut e, p0, counsel_of_the_soratami());
    for _ in 0..100 {
        if stack_is_empty(&e) && matches!(e.pending(), Pending::Priority { .. }) {
            break;
        }
        match e.pending().clone() {
            Pending::Priority { player, .. } => {
                e.apply(player, PlayerAction::PassPriority).unwrap();
            }
            Pending::ChooseTargets { player, .. } => {
                choose_targets(&mut e, player, vec![], vec![p1]);
            }
            other => panic!("unexpected pending prompt: {other:?}"),
        }
    }
    assert!(stack_is_empty(&e));
    assert_eq!(
        e.state().zones.list(ZoneLocation::Hand(p0)).len(),
        hand_before + 3
    );
    assert_eq!(e.state().players[1].life, 18);
}
