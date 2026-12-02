//! Quicksilver Behemoth — {6}{U} — Creature — Beast (4/5)
//! "Affinity for artifacts; When this creature attacks or blocks, return it to its owner's
//!  hand at end of combat."

#[allow(clippy::wildcard_imports)]
use super::*;
use baylee_card_testkit::card_tests::legends_kit as lk;

fn quicksilver_behemoth() -> CardIndex {
    card_index("799f31fc-3b6f-419a-8e70-b41c8e97f000")
}

fn welding_jar() -> CardIndex {
    card_index("e4a6c421-bef1-4360-a2dc-ae9c61d86b2f")
}

#[test]
fn quicksilver_behemoth_has_affinity_and_bounces_at_end_of_combat_when_attacking() {
    let mut e = lk::game(
        31,
        &[sol_ring(), welding_jar(), quicksilver_behemoth()],
        &[],
        &[quicksilver_behemoth()],
        &[],
    );
    let attacker = lk::obj(&e, lk::P0, quicksilver_behemoth());

    lk::float(
        &mut e,
        lk::P0,
        &[(ManaColor::Blue, 1), (ManaColor::Colorless, 3)],
    );
    assert!(!lk::castable(&e, lk::P0, quicksilver_behemoth()));
    lk::float(&mut e, lk::P0, &[(ManaColor::Colorless, 1)]);
    assert!(lk::castable(&e, lk::P0, quicksilver_behemoth()));

    let _ = lk::attack(&mut e, &[attacker]);
    lk::block(&mut e, &[]);
    pass_until(&mut e, |e| {
        e.state().turn.step == baylee_engine::turn::Step::CombatDamage
            && matches!(e.pending(), Pending::Priority { .. })
    });
    assert!(on_battlefield(&e, lk::P0, quicksilver_behemoth()).is_some());

    lk::through_combat(&mut e);
    assert!(on_battlefield(&e, lk::P0, quicksilver_behemoth()).is_none());
    assert_eq!(lk::zone_of(&e, attacker), Zone::Hand);
}

#[test]
fn quicksilver_behemoth_bounces_when_blocking_surviving_but_stays_in_gy_if_killed() {
    let mut e = lk::game(32, &[quicksilver_behemoth()], &[grizzly_bears()], &[], &[]);
    let behemoth = lk::obj(&e, lk::P0, quicksilver_behemoth());
    let bears = lk::obj(&e, lk::P1, grizzly_bears());

    reach_their_main_phase(&mut e, lk::P1);
    let _ = lk::attack(&mut e, &[bears]);
    lk::block(&mut e, &[(behemoth, bears)]);
    lk::through_combat(&mut e);

    assert!(in_graveyard(&e, lk::P1, grizzly_bears()).is_some());
    assert!(in_hand(&e, lk::P0, quicksilver_behemoth()).is_some());

    let mut e2 = lk::game(
        33,
        &[quicksilver_behemoth()],
        &[baylee_core::generated::index::CRAW_WURM],
        &[],
        &[],
    );
    let behemoth2 = lk::obj(&e2, lk::P0, quicksilver_behemoth());
    let dragon = lk::obj(&e2, lk::P1, baylee_core::generated::index::CRAW_WURM);

    reach_their_main_phase(&mut e2, lk::P1);
    let _ = lk::attack(&mut e2, &[dragon]);
    lk::block(&mut e2, &[(behemoth2, dragon)]);
    lk::through_combat(&mut e2);

    assert!(in_graveyard(&e2, lk::P0, quicksilver_behemoth()).is_some());
    assert!(in_hand(&e2, lk::P0, quicksilver_behemoth()).is_none());
}
