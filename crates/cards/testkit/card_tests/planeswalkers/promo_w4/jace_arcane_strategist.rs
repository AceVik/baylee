//! `crates/cards/sets/2019/src/war/jace_arcane_strategist.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;

fn jace_arcane_strategist() -> CardIndex {
    card_index("4126bab7-6a2a-43b2-ba65-77299f9bb8cf")
}

#[test]
fn jace_arcane_strategist_second_draw_counter_and_unblockable_ult() {
    let (mut e, p0, p1) = pw_start(
        Duel::new(SEED, island())
            .battlefield(0, &[jace_arcane_strategist(), gray_ogre()])
            .battlefield(1, &[serra_angel()]),
    );
    let jace = on_battlefield(&e, p0, jace_arcane_strategist()).expect("Jace");
    let ogre = on_battlefield(&e, p0, gray_ogre()).expect("Ogre");

    cross_turn(&mut e, p0, p1);
    activate(&mut e, p0, jace_arcane_strategist(), 1);
    pass_until(&mut e, |eng| {
        matches!(eng.pending(), Pending::ChooseTargets { .. })
    });
    choose_targets(&mut e, p0, vec![ogre], vec![]);
    pass_until(&mut e, stack_is_empty);
    assert_eq!(counters_on(&e, jace, CounterKind::Loyalty), 5);
    assert_eq!(counters_on(&e, ogre, CounterKind::P1P1), 1);

    set_loyalty(&mut e, p0, jace, 7);
    cross_turn(&mut e, p0, p1);
    activate(&mut e, p0, jace_arcane_strategist(), 2);
    pass_until(&mut e, stack_is_empty);
    assert!(keywords(&e, ogre).contains(KeywordSet::UNBLOCKABLE));

    pass_until(&mut e, |eng| {
        matches!(eng.pending(), Pending::ChooseAttackers { .. })
    });
    e.apply(
        p0,
        PlayerAction::DeclareAttackers {
            attackers: vec![(ogre, Defender::Player(p1))],
        },
    )
    .unwrap();
    pass_until(&mut e, |eng| {
        matches!(eng.pending(), Pending::ChooseBlockers { .. })
    });
    let Pending::ChooseBlockers { blockers, .. } = e.pending().clone() else {
        panic!("expected ChooseBlockers, got {:?}", e.pending());
    };
    assert!(blockers.is_empty());
    e.apply(p1, PlayerAction::DeclareBlockers { blockers: vec![] })
        .unwrap();
    pass_until(&mut e, |eng| {
        eng.state().turn.phase == Phase::SecondMain && stack_is_empty(eng)
    });
    assert_eq!(e.state().players[1].life, 17);
}

#[test]
fn jace_arcane_strategist_late_blocking_rule() {
    baylee_card_testkit::card_tests::blocking_rule::later(
        card_index("4126bab7-6a2a-43b2-ba65-77299f9bb8cf"),
        baylee_card_testkit::card_tests::blocking_rule::Source::Loyalty,
    );
}
