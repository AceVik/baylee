//! `cards/creatures/promo_w6f/kinscaer_harpoonist.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;
use baylee_card_testkit::card_tests::legends_kit as lk;

fn kinscaer_harpoonist() -> CardIndex {
    card_index("8ee98d6a-6a7e-411d-818c-816d84cfb7cd")
}

/// Kinscaer Harpoonist ({3}{U} 2/2 Kithkin Soldier):
/// "Flying"
/// "Whenever this creature attacks, you may have target creature lose flying
/// until end of turn."
#[test]
fn kinscaer_harpoonist_may_strip_flying_on_attack_preventing_a_flyer_from_blocking() {
    // Accept: target Serra Angel loses flying until EOT and cannot block Harpoonist.
    let mut e = lk::game(SEED, &[kinscaer_harpoonist()], &[serra_angel()], &[], &[]);
    let harpoonist = lk::obj(&e, lk::P0, kinscaer_harpoonist());
    let angel = lk::obj(&e, lk::P1, serra_angel());
    assert_eq!(pt(&e, harpoonist), (2, 2));
    assert!(keywords(&e, harpoonist).contains(KeywordSet::FLYING));

    let _ = lk::attackers_offered(&mut e);
    e.apply(
        lk::P0,
        PlayerAction::DeclareAttackers {
            attackers: vec![(harpoonist, Defender::Player(lk::P1))],
        },
    )
    .unwrap();
    lk::aim(&mut e, &[angel], &[]);
    pass_until(&mut e, |e| matches!(e.pending(), Pending::YesNo { .. }));
    lk::yes_no(&mut e, true);
    pass_until(&mut e, |e| {
        matches!(e.pending(), Pending::ChooseBlockers { .. })
    });
    assert!(!keywords(&e, angel).contains(KeywordSet::FLYING));
    let Pending::ChooseBlockers { blockers, .. } = e.pending().clone() else {
        unreachable!();
    };
    assert!(!lk::may_block(&blockers, angel, harpoonist));
    lk::block(&mut e, &[]);
    lk::through_combat(&mut e);
    assert_eq!(lk::life(&e, lk::P1), 18);

    // Flying returns on the next turn.
    reach_their_main_phase(&mut e, lk::P1);
    assert!(keywords(&e, angel).contains(KeywordSet::FLYING));

    // Decline: Serra Angel keeps flying and can still block Harpoonist.
    let mut e2 = lk::game(SEED, &[kinscaer_harpoonist()], &[serra_angel()], &[], &[]);
    let harpoonist2 = lk::obj(&e2, lk::P0, kinscaer_harpoonist());
    let angel2 = lk::obj(&e2, lk::P1, serra_angel());
    let _ = lk::attackers_offered(&mut e2);
    e2.apply(
        lk::P0,
        PlayerAction::DeclareAttackers {
            attackers: vec![(harpoonist2, Defender::Player(lk::P1))],
        },
    )
    .unwrap();
    lk::aim(&mut e2, &[angel2], &[]);
    pass_until(&mut e2, |e| matches!(e.pending(), Pending::YesNo { .. }));
    lk::yes_no(&mut e2, false);
    pass_until(&mut e2, |e| {
        matches!(e.pending(), Pending::ChooseBlockers { .. })
    });
    assert!(keywords(&e2, angel2).contains(KeywordSet::FLYING));
    let Pending::ChooseBlockers { blockers, .. } = e2.pending().clone() else {
        unreachable!();
    };
    assert!(lk::may_block(&blockers, angel2, harpoonist2));
}
