//! Scarred Puma ({R}, 2/1 Cat) — can't attack unless a black or green creature also attacks; can block alone.
#[allow(clippy::wildcard_imports)]
use super::*;
use baylee_core::generated::index;

const P0: PlayerId = PlayerId::new(0);
const P1: PlayerId = PlayerId::new(1);

#[test]
fn scarred_puma_requires_black_or_green_co_attacker_and_still_blocks_alone() {
    let mut e = Duel::new(2805, forest())
        .battlefield(
            0,
            &[
                index::SCARRED_PUMA,
                index::RAGING_GOBLIN,
                index::LLANOWAR_ELVES,
            ],
        )
        .battlefield(1, &[index::SCARRED_PUMA])
        .start();
    keep_mulligans(&mut e);
    pass_until(&mut e, |e| {
        matches!(e.pending(), Pending::ChooseAttackers { .. })
    });

    let puma = on_battlefield(&e, P0, index::SCARRED_PUMA).unwrap();
    let red_gob = on_battlefield(&e, P0, index::RAGING_GOBLIN).unwrap();
    let green_elf = on_battlefield(&e, P0, index::LLANOWAR_ELVES).unwrap();
    let opp_puma = on_battlefield(&e, P1, index::SCARRED_PUMA).unwrap();

    // Attacking alone or only with a red creature is illegal:
    assert!(
        e.apply(
            P0,
            PlayerAction::DeclareAttackers {
                attackers: vec![(puma, Defender::Player(P1))],
            },
        )
        .is_err()
    );
    assert!(
        e.apply(
            P0,
            PlayerAction::DeclareAttackers {
                attackers: vec![
                    (puma, Defender::Player(P1)),
                    (red_gob, Defender::Player(P1)),
                ],
            },
        )
        .is_err()
    );
    // Attacking with a green creature succeeds:
    e.apply(
        P0,
        PlayerAction::DeclareAttackers {
            attackers: vec![
                (puma, Defender::Player(P1)),
                (green_elf, Defender::Player(P1)),
            ],
        },
    )
    .unwrap();

    // Scarred Puma has NO block restriction, so P1's Scarred Puma can block alone!
    pass_until(&mut e, |e| {
        matches!(e.pending(), Pending::ChooseBlockers { .. })
    });
    e.apply(
        P1,
        PlayerAction::DeclareBlockers {
            blockers: vec![(opp_puma, puma)],
        },
    )
    .expect("Scarred Puma may block alone");
}
