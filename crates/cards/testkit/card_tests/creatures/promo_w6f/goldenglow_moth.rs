//! `cards/creatures/promo_w6f/goldenglow_moth.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;
use baylee_card_testkit::card_tests::legends_kit as lk;

fn goldenglow_moth() -> CardIndex {
    card_index("8dcfa697-5350-43b9-896f-c5eefcc3893a")
}

/// Goldenglow Moth ({W} 0/1 Insect):
/// "Flying"
/// "Whenever this creature blocks, you may gain 4 life."
#[test]
fn goldenglow_moth_may_gain_four_life_when_it_blocks_or_decline() {
    // Accept the life gain when blocking.
    let mut e = lk::game(SEED, &[goldenglow_moth()], &[grizzly_bears()], &[], &[]);
    let moth = lk::obj(&e, lk::P0, goldenglow_moth());
    let opp_bear = lk::obj(&e, lk::P1, grizzly_bears());
    assert_eq!(pt(&e, moth), (0, 1));
    assert!(keywords(&e, moth).contains(KeywordSet::FLYING));

    reach_their_main_phase(&mut e, lk::P1);
    pass_until(
        &mut e,
        |e| matches!(e.pending(), Pending::ChooseAttackers { player, .. } if *player == lk::P1),
    );
    e.apply(
        lk::P1,
        PlayerAction::DeclareAttackers {
            attackers: vec![(opp_bear, Defender::Player(lk::P0))],
        },
    )
    .unwrap();
    pass_until(&mut e, |e| {
        matches!(e.pending(), Pending::ChooseBlockers { .. })
    });
    lk::block(&mut e, &[(moth, opp_bear)]);
    pass_until(&mut e, |e| matches!(e.pending(), Pending::YesNo { .. }));
    lk::yes_no(&mut e, true);
    lk::through_combat(&mut e);

    assert_eq!(lk::life(&e, lk::P0), 24);
    assert_eq!(lk::zone_of(&e, moth), Zone::Graveyard);

    // Decline the optional life gain when blocking.
    let mut e2 = lk::game(SEED, &[goldenglow_moth()], &[grizzly_bears()], &[], &[]);
    let moth2 = lk::obj(&e2, lk::P0, goldenglow_moth());
    let opp_bear2 = lk::obj(&e2, lk::P1, grizzly_bears());

    reach_their_main_phase(&mut e2, lk::P1);
    pass_until(
        &mut e2,
        |e| matches!(e.pending(), Pending::ChooseAttackers { player, .. } if *player == lk::P1),
    );
    e2.apply(
        lk::P1,
        PlayerAction::DeclareAttackers {
            attackers: vec![(opp_bear2, Defender::Player(lk::P0))],
        },
    )
    .unwrap();
    pass_until(&mut e2, |e| {
        matches!(e.pending(), Pending::ChooseBlockers { .. })
    });
    lk::block(&mut e2, &[(moth2, opp_bear2)]);
    pass_until(&mut e2, |e| matches!(e.pending(), Pending::YesNo { .. }));
    lk::yes_no(&mut e2, false);
    lk::through_combat(&mut e2);

    assert_eq!(lk::life(&e2, lk::P0), 20);
}
