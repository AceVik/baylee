#[allow(clippy::wildcard_imports)]
use super::*;

#[test]
fn trade_secrets_lets_target_opponent_choose_whether_to_repeat() {
    let mut e = prepared(&[index::TRADE_SECRETS], &[], &[]);
    let p0_before = e.state().zones.list(ZoneLocation::Hand(P0)).len();
    let p1_before = e.state().zones.list(ZoneLocation::Hand(P1)).len();
    cast_from_hand(&mut e, P0, index::TRADE_SECRETS);
    e.apply(P0, PlayerAction::ChoosePlayer(P1)).unwrap();
    // Pass 1: P1 draws 2, P0 chooses 0..=4 (choose 3).
    pass_until(&mut e, |e| {
        matches!(e.pending(), Pending::ChooseNumber { .. })
    });
    e.apply(P0, PlayerAction::ChooseNumber(3)).unwrap();
    // P1 (target opponent) decides whether to repeat!
    pass_until(&mut e, |e| matches!(e.pending(), Pending::YesNo { .. }));
    let Pending::YesNo { player, .. } = e.pending().clone() else {
        unreachable!();
    };
    assert_eq!(player, P1, "target opponent chooses whether to repeat");
    e.apply(P1, PlayerAction::YesNo(true)).unwrap();
    // Pass 2: P1 draws 2 more, P0 chooses 1, then P1 declines repeat.
    pass_until(&mut e, |e| {
        matches!(e.pending(), Pending::ChooseNumber { .. })
    });
    e.apply(P0, PlayerAction::ChooseNumber(1)).unwrap();
    pass_until(&mut e, |e| matches!(e.pending(), Pending::YesNo { .. }));
    e.apply(P1, PlayerAction::YesNo(false)).unwrap();
    pass_until(&mut e, stack_is_empty);
    assert_eq!(
        e.state().zones.list(ZoneLocation::Hand(P1)).len(),
        p1_before + 4
    );
    assert_eq!(
        e.state().zones.list(ZoneLocation::Hand(P0)).len(),
        p0_before - 1 + 4
    );
}
