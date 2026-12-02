//! `cards/creatures/promo_w4/frenzied_goblin.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;
use baylee_card_testkit::card_tests::legends_kit as lk;

fn frenzied_goblin() -> CardIndex {
    card_index("6ac470a1-c2be-4971-a5ca-10bb189ebe4d")
}

/// Frenzied Goblin ({R} 1/1 Goblin Berserker):
/// "Whenever this creature attacks, you may pay {R}. If you do, target creature
/// can't block this turn."
#[test]
fn frenzied_goblin_pays_red_on_attack_to_stop_blocker_or_declines() {
    // Pay {R}: target creature cannot block this turn.
    let mut e = lk::game(SEED, &[frenzied_goblin()], &[grizzly_bears()], &[], &[]);
    let gob = lk::obj(&e, lk::P0, frenzied_goblin());
    let opp_bear = lk::obj(&e, lk::P1, grizzly_bears());
    assert_eq!(pt(&e, gob), (1, 1));

    let _ = lk::attackers_offered(&mut e);
    e.apply(
        lk::P0,
        PlayerAction::DeclareAttackers {
            attackers: vec![(gob, Defender::Player(lk::P1))],
        },
    )
    .unwrap();
    lk::aim(&mut e, &[opp_bear], &[]);
    lk::float(&mut e, lk::P0, &[(ManaColor::Red, 1)]);
    pass_until(&mut e, |e| matches!(e.pending(), Pending::YesNo { .. }));
    lk::yes_no(&mut e, true);
    lk::settle(&mut e);

    assert_eq!(lk::pool_total(&e, lk::P0), 0);
    assert!(keywords(&e, opp_bear).contains(KeywordSet::CANT_BLOCK));
    pass_until(&mut e, |e| {
        matches!(e.pending(), Pending::ChooseBlockers { .. })
    });
    let Pending::ChooseBlockers { blockers, .. } = e.pending().clone() else {
        unreachable!();
    };
    assert!(!lk::may_block(&blockers, opp_bear, gob));

    // Decline {R}: target creature can still block.
    let mut e2 = lk::game(SEED, &[frenzied_goblin()], &[grizzly_bears()], &[], &[]);
    let gob2 = lk::obj(&e2, lk::P0, frenzied_goblin());
    let opp_bear2 = lk::obj(&e2, lk::P1, grizzly_bears());
    let _ = lk::attackers_offered(&mut e2);
    e2.apply(
        lk::P0,
        PlayerAction::DeclareAttackers {
            attackers: vec![(gob2, Defender::Player(lk::P1))],
        },
    )
    .unwrap();
    lk::aim(&mut e2, &[opp_bear2], &[]);
    lk::float(&mut e2, lk::P0, &[(ManaColor::Red, 1)]);
    pass_until(&mut e2, |e| matches!(e.pending(), Pending::YesNo { .. }));
    lk::yes_no(&mut e2, false);
    lk::settle(&mut e2);

    assert_eq!(lk::pool_total(&e2, lk::P0), 1);
    assert!(!keywords(&e2, opp_bear2).contains(KeywordSet::CANT_BLOCK));
}
