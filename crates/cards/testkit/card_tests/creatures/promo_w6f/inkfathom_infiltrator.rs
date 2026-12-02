//! `cards/creatures/promo_w6f/inkfathom_infiltrator.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;
use baylee_card_testkit::card_tests::legends_kit as lk;

fn inkfathom_infiltrator() -> CardIndex {
    card_index("2b43c7de-8c21-4137-b6b8-45965e4bb558")
}

/// Inkfathom Infiltrator ({U/B}{U/B} 2/1 Merfolk Rogue):
/// "This creature can't block and can't be blocked."
#[test]
fn inkfathom_infiltrator_cannot_block_and_cannot_be_blocked() {
    let mut e = lk::game(
        SEED,
        &[inkfathom_infiltrator()],
        &[grizzly_bears()],
        &[],
        &[],
    );
    let inf = lk::obj(&e, lk::P0, inkfathom_infiltrator());
    let opp_bear = lk::obj(&e, lk::P1, grizzly_bears());

    assert_eq!(pt(&e, inf), (2, 1));
    assert!(keywords(&e, inf).contains(KeywordSet::CANT_BLOCK));
    assert!(keywords(&e, inf).contains(KeywordSet::UNBLOCKABLE));

    // On opponent's turn, untapped Infiltrator cannot block Grizzly Bears.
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
    let Pending::ChooseBlockers { blockers, .. } = e.pending().clone() else {
        unreachable!();
    };
    assert!(!lk::may_block(&blockers, inf, opp_bear));
    lk::block(&mut e, &[]);
    lk::through_combat(&mut e);

    // Back on P0's turn (with a fresh untapped opponent blocker), Infiltrator can't be blocked.
    let mut e2 = lk::game(
        SEED,
        &[inkfathom_infiltrator()],
        &[grizzly_bears()],
        &[],
        &[],
    );
    let inf2 = lk::obj(&e2, lk::P0, inkfathom_infiltrator());
    let opp_bear2 = lk::obj(&e2, lk::P1, grizzly_bears());
    let offer = lk::attack(&mut e2, &[inf2]);
    assert!(!lk::may_block(&offer, opp_bear2, inf2));
    lk::block(&mut e2, &[]);
    lk::through_combat(&mut e2);
    assert_eq!(lk::life(&e2, lk::P1), 18);
}
