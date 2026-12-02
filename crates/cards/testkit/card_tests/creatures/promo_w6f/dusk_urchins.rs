//! `cards/creatures/promo_w6f/dusk_urchins.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;
use baylee_card_testkit::card_tests::legends_kit as lk;

fn dusk_urchins() -> CardIndex {
    card_index("1c2cc166-dc59-44ce-86d5-ed6013b0bf67")
}

/// Dusk Urchins ({2}{B} 4/3 Ouphe):
/// "Whenever this creature attacks or blocks, put a -1/-1 counter on it."
/// "When this creature dies, draw a card for each -1/-1 counter on it."
#[test]
fn dusk_urchins_gains_counters_attacking_and_blocking_then_draws_that_many_on_death() {
    let mut e = lk::game(SEED, &[dusk_urchins()], &[grizzly_bears()], &[], &[]);
    let urchins = lk::obj(&e, lk::P0, dusk_urchins());
    let opp_bear = lk::obj(&e, lk::P1, grizzly_bears());
    assert_eq!(pt(&e, urchins), (4, 3));

    // Attacking puts the first -1/-1 counter on it (now 3/2), unblocked deals 3.
    let _ = lk::attack(&mut e, &[urchins]);
    lk::block(&mut e, &[]);
    lk::through_combat(&mut e);
    assert_eq!(counters_on(&e, urchins, CounterKind::M1M1), 1);
    assert_eq!(pt(&e, urchins), (3, 2));
    assert_eq!(lk::life(&e, lk::P1), 17);

    // Cycle back to P0's turn so Dusk Urchins untaps, then pass to P1's turn to block.
    reach_their_main_phase(&mut e, lk::P1);
    assert!(walk_to_own_main(&mut e, lk::P0));
    assert!(!lk::tapped(&e, urchins));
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

    // Blocking puts a second -1/-1 counter on it (2/1), then the 2/2 Bear kills it -> draw 2.
    let hand_before = hand_size(&e, lk::P0);
    lk::block(&mut e, &[(urchins, opp_bear)]);
    lk::through_combat(&mut e);

    assert_eq!(lk::zone_of(&e, urchins), Zone::Graveyard);
    assert_eq!(hand_size(&e, lk::P0), hand_before + 2);
}
