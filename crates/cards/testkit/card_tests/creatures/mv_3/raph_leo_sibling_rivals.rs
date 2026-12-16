//! `cards/creatures/mv_3/raph_leo_sibling_rivals.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;
use baylee_card_testkit::card_tests::legends_kit as lk;
use baylee_core::generated::index;

fn raph_leo() -> CardIndex {
    card_index("57f39ce2-ecbb-4262-8140-03aba5c4303f")
}

/// "Whenever Raph & Leo attack, if it's the first combat phase of the
/// turn, untap one or two target attacking creatures. After this phase,
/// there is an additional combat phase."
#[test]
fn raph_leo_untap_one_or_two_attackers_and_add_a_combat_from_the_first() {
    let mut e = lk::game(
        SEED,
        &[
            raph_leo(),
            index::GRIZZLY_BEARS,
            index::SAVANNAH_LIONS,
            index::HILL_GIANT,
        ],
        &[index::GOBLIN_PIKER],
        &[],
        &[],
    );
    let turtles = lk::obj(&e, lk::P0, raph_leo());
    let bears = lk::obj(&e, lk::P0, index::GRIZZLY_BEARS);
    let lions = lk::obj(&e, lk::P0, index::SAVANNAH_LIONS);
    let giant = lk::obj(&e, lk::P0, index::HILL_GIANT);
    let theirs = lk::obj(&e, lk::P1, index::GOBLIN_PIKER);
    e.dev_state_mut(lk::P0).unwrap().set_tapped(giant, true);
    e.refresh_offer();

    pass_until(&mut e, |e| {
        matches!(e.pending(), Pending::ChooseAttackers { .. })
    });
    e.apply(
        lk::P0,
        PlayerAction::DeclareAttackers {
            attackers: [turtles, bears, lions]
                .into_iter()
                .map(|a| (a, Defender::Player(lk::P1)))
                .collect(),
        },
    )
    .unwrap();
    pass_until(&mut e, |e| {
        matches!(e.pending(), Pending::ChooseTargets { .. })
    });
    let Pending::ChooseTargets {
        options, min, max, ..
    } = e.pending().clone()
    else {
        unreachable!()
    };
    assert_eq!((min, max), (1, 2), "one or two");
    assert!(
        options.contains(&turtles) && options.contains(&bears) && options.contains(&lions),
        "every attacking creature: {options:?}"
    );
    assert!(
        !options.contains(&giant) && !options.contains(&theirs),
        "no creature that is not attacking: {options:?}"
    );
    assert!(
        e.apply(
            lk::P0,
            PlayerAction::ChooseTargets {
                objects: vec![],
                players: vec![],
            },
        )
        .is_err(),
        "not none"
    );
    lk::aim(&mut e, &[turtles, bears], &[]);
    pass_until(&mut e, |e| {
        matches!(e.pending(), Pending::ChooseBlockers { .. })
    });
    assert!(
        !lk::tapped(&e, turtles) && !lk::tapped(&e, bears),
        "both untap"
    );
    assert!(lk::tapped(&e, lions), "the third attacker was not a target");
    assert!(lk::tapped(&e, giant));
    lk::block(&mut e, &[]);

    // The additional combat is not the first: no trigger, no third combat.
    let able = lk::attackers_offered(&mut e);
    assert!(able.contains(&turtles) && able.contains(&bears) && !able.contains(&lions));
    lk::declare(&mut e, &[turtles]);
    assert!(lk::tapped(&e, turtles));
    lk::block(&mut e, &[]);
    lk::through_combat(&mut e);
    assert_eq!(e.state().per_turn.combat_phases.begun, 2, "one more combat");
    assert_eq!(lk::life(&e, lk::P1), 20 - (2 + 2 + 2) - 2);

    // The next turn, the Bears attack without Raph & Leo: no trigger.
    reach_their_main_phase(&mut e, lk::P1);
    pass_until(&mut e, |e| {
        e.state().turn.active == lk::P0 && matches!(e.pending(), Pending::ChooseAttackers { .. })
    });
    lk::declare(&mut e, &[bears]);
    assert!(lk::tapped(&e, bears));
    lk::block(&mut e, &[]);
    lk::through_combat(&mut e);
    assert_eq!(e.state().per_turn.combat_phases.begun, 1);
}
