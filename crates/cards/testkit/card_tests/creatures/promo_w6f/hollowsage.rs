//! `cards/creatures/promo_w6f/hollowsage.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;
use baylee_card_testkit::card_tests::legends_kit as lk;

fn hollowsage() -> CardIndex {
    card_index("4e1efd99-8bfc-4650-a430-a754578facbd")
}

/// Hollowsage ({3}{B} 2/2 Merfolk Wizard):
/// "Whenever this creature becomes untapped, you may have target player
/// discard a card."
#[test]
fn hollowsage_may_make_target_player_discard_when_it_untaps_or_decline() {
    // Accept the trigger when Hollowsage untaps on your next turn.
    let mut e = lk::game(SEED, &[hollowsage()], &[], &[], &[grizzly_bears()]);
    let sage = lk::obj(&e, lk::P0, hollowsage());
    let opp_bear = in_hand(&e, lk::P1, grizzly_bears()).unwrap();
    assert_eq!(pt(&e, sage), (2, 2));

    // Attack to tap Hollowsage.
    let _ = lk::attack(&mut e, &[sage]);
    lk::block(&mut e, &[]);
    lk::through_combat(&mut e);
    assert!(lk::tapped(&e, sage));

    // Pass through P1's turn; on P0's untap step Hollowsage untaps and triggers.
    reach_their_main_phase(&mut e, lk::P1);
    pass_until(&mut e, |e| {
        matches!(e.pending(), Pending::ChooseTargets { .. })
    });
    lk::aim(&mut e, &[], &[lk::P1]);
    pass_until(&mut e, |e| matches!(e.pending(), Pending::YesNo { .. }));
    lk::yes_no(&mut e, true);
    pass_until(&mut e, |e| {
        matches!(e.pending(), Pending::ChooseCards { .. })
    });
    let Pending::ChooseCards { player, .. } = e.pending().clone() else {
        unreachable!();
    };
    assert_eq!(player, lk::P1);
    e.apply(
        player,
        PlayerAction::ChooseObjects {
            objects: vec![opp_bear],
        },
    )
    .unwrap();
    lk::settle(&mut e);
    assert_eq!(lk::zone_of(&e, opp_bear), Zone::Graveyard);

    // Decline the optional trigger: opponent keeps their hand intact.
    let mut e2 = lk::game(SEED, &[hollowsage()], &[], &[], &[grizzly_bears()]);
    let sage2 = lk::obj(&e2, lk::P0, hollowsage());
    let opp_bear2 = in_hand(&e2, lk::P1, grizzly_bears()).unwrap();
    let _ = lk::attack(&mut e2, &[sage2]);
    lk::block(&mut e2, &[]);
    lk::through_combat(&mut e2);
    reach_their_main_phase(&mut e2, lk::P1);
    pass_until(&mut e2, |e| {
        matches!(e.pending(), Pending::ChooseTargets { .. })
    });
    lk::aim(&mut e2, &[], &[lk::P1]);
    pass_until(&mut e2, |e| matches!(e.pending(), Pending::YesNo { .. }));
    lk::yes_no(&mut e2, false);
    lk::settle(&mut e2);
    assert_eq!(lk::zone_of(&e2, opp_bear2), Zone::Hand);
}
