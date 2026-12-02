#[allow(clippy::wildcard_imports)]
use super::*;

#[test]
fn order_exiles_attacking_creature_and_chaos_stops_future_blockers_too() {
    let mut e = prepared(
        &[index::ORDER],
        &[index::GRIZZLY_BEARS],
        &[index::HILL_GIANT],
    );
    let p0_bears = on_battlefield(&e, P0, index::GRIZZLY_BEARS).unwrap();
    cast_with_floating(&mut e, P0, index::ORDER);
    let chaos = choose_cast_kind(&e, CastModeKind::Face(1));
    e.apply(P0, PlayerAction::ChooseMode(chaos)).unwrap();
    pass_until(&mut e, stack_is_empty);
    let blockers = attack_and_collect_blocks(&mut e, p0_bears, P1);
    assert!(blockers.is_empty(), "Chaos stops blockers: {blockers:?}");
}

#[test]
fn chaos_applies_cant_block_to_creature_entering_later_this_turn_and_order_exiles_attacker() {
    let mut e = Duel::new(SEED, index::PLAINS)
        .hand(0, &[index::ORDER])
        .battlefield(
            0,
            &[
                index::GRIZZLY_BEARS,
                index::PLAINS,
                index::PLAINS,
                index::PLAINS,
                index::PLAINS,
            ],
        )
        .battlefield(1, &[index::HILL_GIANT])
        .start();
    keep_mulligans(&mut e);
    reach_their_main_phase(&mut e, P1);
    let giant = on_battlefield(&e, P1, index::HILL_GIANT).unwrap();
    pass_until(&mut e, |e| {
        matches!(e.pending(), Pending::ChooseAttackers { .. })
    });
    e.apply(
        P1,
        PlayerAction::DeclareAttackers {
            attackers: vec![(giant, Defender::Player(P0))],
        },
    )
    .unwrap();
    pass_until(
        &mut e,
        |e| matches!(e.pending(), Pending::Priority { player, .. } if *player == P0),
    );
    cast_from_hand(&mut e, P0, index::ORDER);
    if matches!(e.pending(), Pending::ChooseCastMode { .. }) {
        let order_idx = choose_cast_kind(&e, CastModeKind::Normal);
        e.apply(P0, PlayerAction::ChooseMode(order_idx)).unwrap();
    }
    e.apply(
        P0,
        PlayerAction::ChooseTargets {
            objects: vec![giant],
            players: vec![],
        },
    )
    .unwrap();
    pass_until(&mut e, stack_is_empty);
    assert_eq!(kit2::zone_of(&e, giant), Zone::Exile);

    // On P0's turn, Chaos affects a creature entering after resolution too (CR 611.2c).
    let mut e2 = Duel::new(SEED, index::FOREST)
        .hand(0, &[index::ORDER])
        .hand(1, &[index::SAVANNAH_LIONS])
        .battlefield(0, &[index::GRIZZLY_BEARS])
        .start();
    keep_mulligans(&mut e2);
    reach_main_phase(&mut e2, P0);
    kit2::float(&mut e2, P0, ManaColor::Red, 3);
    let p0_bears = on_battlefield(&e2, P0, index::GRIZZLY_BEARS).unwrap();
    cast_with_floating(&mut e2, P0, index::ORDER);
    if matches!(e2.pending(), Pending::ChooseCastMode { .. }) {
        let chaos = choose_cast_kind(&e2, CastModeKind::Face(1));
        e2.apply(P0, PlayerAction::ChooseMode(chaos)).unwrap();
    }
    pass_until(&mut e2, stack_is_empty);
    let post_lions = in_hand(&e2, P1, index::SAVANNAH_LIONS).unwrap();
    e2.dev_state_mut(P1)
        .unwrap()
        .move_object(
            post_lions,
            ZoneLocation::Battlefield,
            ZonePosition::Top,
            Cause::Effect,
        )
        .unwrap();
    kit1::let_the_engine_step(&mut e2);
    let blockers = attack_and_collect_blocks(&mut e2, p0_bears, P1);
    assert!(
        blockers.is_empty(),
        "creature entering after Chaos resolves cannot block this turn: {blockers:?}"
    );
}
