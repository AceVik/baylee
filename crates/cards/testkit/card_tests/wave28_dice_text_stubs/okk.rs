//! Okk ({1}{R}, 4/4 Goblin) — can't attack or block unless a creature with greater power also attacks/blocks.
#[allow(clippy::wildcard_imports)]
use super::*;
use baylee_core::generated::index;

const P0: PlayerId = PlayerId::new(0);
const P1: PlayerId = PlayerId::new(1);

#[test]
fn okk_rejects_equal_power_partner_and_allows_strictly_larger_partner() {
    let mut e = Duel::new(2803, forest())
        .battlefield(0, &[index::OKK, index::SERRA_ANGEL, index::SHIVAN_DRAGON])
        .battlefield(1, &[index::OKK, index::SERRA_ANGEL, index::SHIVAN_DRAGON])
        .start();
    keep_mulligans(&mut e);
    pass_until(&mut e, |e| {
        matches!(e.pending(), Pending::ChooseAttackers { .. })
    });

    let my_okk = on_battlefield(&e, P0, index::OKK).unwrap();
    let my_angel = on_battlefield(&e, P0, index::SERRA_ANGEL).unwrap(); // 4/4 -> NOT > 4
    let my_dragon = on_battlefield(&e, P0, index::SHIVAN_DRAGON).unwrap(); // 5/5 -> > 4
    let opp_okk = on_battlefield(&e, P1, index::OKK).unwrap();
    let opp_angel = on_battlefield(&e, P1, index::SERRA_ANGEL).unwrap();
    let opp_dragon = on_battlefield(&e, P1, index::SHIVAN_DRAGON).unwrap();

    assert!(
        e.apply(
            P0,
            PlayerAction::DeclareAttackers {
                attackers: vec![
                    (my_okk, Defender::Player(P1)),
                    (my_angel, Defender::Player(P1)),
                ],
            },
        )
        .is_err()
    );
    e.apply(
        P0,
        PlayerAction::DeclareAttackers {
            attackers: vec![
                (my_okk, Defender::Player(P1)),
                (my_dragon, Defender::Player(P1)),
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
                blockers: vec![(opp_okk, my_okk), (opp_angel, my_dragon)],
            },
        )
        .is_err()
    );
    e.apply(
        P1,
        PlayerAction::DeclareBlockers {
            blockers: vec![(opp_okk, my_okk), (opp_dragon, my_dragon)],
        },
    )
    .unwrap();
}
