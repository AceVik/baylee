//! `cards/sets/2006/src/tsp/ith_high_arcanist.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;
use baylee_card_testkit::card_tests::legends_kit as lk;

fn ith_high_arcanist() -> CardIndex {
    card_index("eb933723-b879-44c8-bbc8-d8c84ce5ab12")
}

#[test]
fn ith_high_arcanist_suspends_four_untaps_attacker_and_prevents_only_combat_damage() {
    let mut e = lk::game(
        SEED,
        &[grizzly_bears()],
        &[grizzly_bears()],
        &[ith_high_arcanist()],
        &[lightning_bolt()],
    );
    let card = in_hand(&e, lk::P0, ith_high_arcanist()).unwrap();
    lk::float(
        &mut e,
        lk::P0,
        &[(ManaColor::White, 1), (ManaColor::Blue, 1)],
    );
    e.apply(lk::P0, PlayerAction::Suspend { card }).unwrap();
    assert_eq!(counters_on(&e, card, CounterKind::Time), 4);

    for _ in 0..3 {
        reach_their_main_phase(&mut e, lk::P1);
        reach_their_main_phase(&mut e, lk::P0);
    }
    reach_their_main_phase(&mut e, lk::P1);
    reach_their_main_phase(&mut e, lk::P0);

    let ith = lk::obj(&e, lk::P0, ith_high_arcanist());
    let p0_bear = lk::obj(&e, lk::P0, grizzly_bears());
    let p1_bear = lk::obj(&e, lk::P1, grizzly_bears());
    assert!(keywords(&e, ith).contains(KeywordSet::VIGILANCE));
    assert!(keywords(&e, ith).contains(KeywordSet::HASTE));

    let _ = lk::attack(&mut e, &[p0_bear]);
    lk::block(&mut e, &[(p1_bear, p0_bear)]);
    assert!(lk::tapped(&e, p0_bear));

    pass_until(
        &mut e,
        |e| matches!(e.pending(), Pending::Priority { player, .. } if *player == lk::P0),
    );
    lk::use_ability(&mut e, lk::P0, ith_high_arcanist(), 1, &[p0_bear], &[]);
    assert!(!lk::tapped(&e, p0_bear), "Ith untapped attacking creature");
    lk::through_combat(&mut e);

    assert!(on_battlefield(&e, lk::P0, grizzly_bears()).is_some());
    assert!(on_battlefield(&e, lk::P1, grizzly_bears()).is_some());

    // Noncombat damage is NOT prevented by Ith's ability.
    lk::float(&mut e, lk::P1, &[(ManaColor::Red, 1)]);
    e.apply(lk::P0, PlayerAction::PassPriority).unwrap();
    lk::cast_at(&mut e, lk::P1, lightning_bolt(), &[p0_bear], &[]);
    assert!(in_graveyard(&e, lk::P0, grizzly_bears()).is_some());
}
