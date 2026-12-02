//! Mogg Flunkies ({1}{R}, 3/3 Goblin) — can't attack or block alone.
#[allow(clippy::wildcard_imports)]
use super::*;
use baylee_core::generated::index;

const P0: PlayerId = PlayerId::new(0);
const P1: PlayerId = PlayerId::new(1);

#[test]
fn mogg_flunkies_cannot_attack_or_block_alone_and_succeeds_with_ally() {
    let mut e = Duel::new(2802, forest())
        .battlefield(0, &[index::MOGG_FLUNKIES, index::RAGING_GOBLIN])
        .battlefield(1, &[index::MOGG_FLUNKIES, index::GRIZZLY_BEARS])
        .start();
    keep_mulligans(&mut e);
    pass_until(&mut e, |e| {
        matches!(e.pending(), Pending::ChooseAttackers { .. })
    });

    let flunkies = on_battlefield(&e, P0, index::MOGG_FLUNKIES).unwrap();
    let goblin = on_battlefield(&e, P0, index::RAGING_GOBLIN).unwrap();
    let opp_flunkies = on_battlefield(&e, P1, index::MOGG_FLUNKIES).unwrap();
    let opp_bear = on_battlefield(&e, P1, index::GRIZZLY_BEARS).unwrap();

    assert!(
        e.apply(
            P0,
            PlayerAction::DeclareAttackers {
                attackers: vec![(flunkies, Defender::Player(P1))],
            },
        )
        .is_err()
    );
    e.apply(
        P0,
        PlayerAction::DeclareAttackers {
            attackers: vec![
                (flunkies, Defender::Player(P1)),
                (goblin, Defender::Player(P1)),
            ],
        },
    )
    .unwrap();

    pass_until(&mut e, |e| {
        matches!(e.pending(), Pending::ChooseBlockers { .. })
    });
    assert!(
        e.apply(
            P1,
            PlayerAction::DeclareBlockers {
                blockers: vec![(opp_flunkies, flunkies)],
            },
        )
        .is_err()
    );
    e.apply(
        P1,
        PlayerAction::DeclareBlockers {
            blockers: vec![(opp_flunkies, flunkies), (opp_bear, goblin)],
        },
    )
    .unwrap();
}
