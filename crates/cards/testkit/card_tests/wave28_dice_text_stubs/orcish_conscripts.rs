//! Orcish Conscripts ({R}, 2/2 Orc) — requires at least two other attackers / blockers.
#[allow(clippy::wildcard_imports)]
use super::*;
use baylee_core::generated::index;

const P0: PlayerId = PlayerId::new(0);
const P1: PlayerId = PlayerId::new(1);

#[test]
fn orcish_conscripts_requires_two_co_attackers_and_two_co_blockers() {
    let mut e = Duel::new(2804, forest())
        .battlefield(
            0,
            &[
                index::ORCISH_CONSCRIPTS,
                index::GRIZZLY_BEARS,
                index::RAGING_GOBLIN,
            ],
        )
        .battlefield(
            1,
            &[
                index::ORCISH_CONSCRIPTS,
                index::GRIZZLY_BEARS,
                index::LLANOWAR_ELVES,
            ],
        )
        .start();
    keep_mulligans(&mut e);
    pass_until(&mut e, |e| {
        matches!(e.pending(), Pending::ChooseAttackers { .. })
    });

    let orc = on_battlefield(&e, P0, index::ORCISH_CONSCRIPTS).unwrap();
    let bear = on_battlefield(&e, P0, index::GRIZZLY_BEARS).unwrap();
    let gob = on_battlefield(&e, P0, index::RAGING_GOBLIN).unwrap();
    let opp_orc = on_battlefield(&e, P1, index::ORCISH_CONSCRIPTS).unwrap();
    let opp_bear = on_battlefield(&e, P1, index::GRIZZLY_BEARS).unwrap();
    let opp_elf = on_battlefield(&e, P1, index::LLANOWAR_ELVES).unwrap();

    // Only 1 co-attacker is rejected:
    assert!(
        e.apply(
            P0,
            PlayerAction::DeclareAttackers {
                attackers: vec![(orc, Defender::Player(P1)), (bear, Defender::Player(P1))],
            },
        )
        .is_err()
    );
    // 2 co-attackers succeeds:
    e.apply(
        P0,
        PlayerAction::DeclareAttackers {
            attackers: vec![
                (orc, Defender::Player(P1)),
                (bear, Defender::Player(P1)),
                (gob, Defender::Player(P1)),
            ],
        },
    )
    .unwrap();

    pass_until(&mut e, |e| {
        matches!(e.pending(), Pending::ChooseBlockers { .. })
    });
    // Only 1 co-blocker is rejected:
    assert!(
        e.apply(
            P1,
            PlayerAction::DeclareBlockers {
                blockers: vec![(opp_orc, orc), (opp_bear, bear)],
            },
        )
        .is_err()
    );
    // 2 co-blockers succeeds:
    e.apply(
        P1,
        PlayerAction::DeclareBlockers {
            blockers: vec![(opp_orc, orc), (opp_bear, bear), (opp_elf, gob)],
        },
    )
    .unwrap();
}
