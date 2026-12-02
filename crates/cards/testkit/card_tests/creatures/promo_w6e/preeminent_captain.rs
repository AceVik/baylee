//! `crates/cards/sets/2008/src/mor/preeminent_captain.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;

fn preeminent_captain() -> CardIndex {
    card_index("b6801429-3995-4571-92f9-ef211675c5d5")
}

fn ballynock_cohort() -> CardIndex {
    card_index("7c415180-c179-474b-8c58-e7096bd2c763")
}

#[test]
fn preeminent_captain_puts_soldier_onto_battlefield_tapped_and_attacking() {
    let (mut e, p0, p1) = cr_start(
        Duel::new(SEED, plains())
            .battlefield(0, &[preeminent_captain()])
            .hand(0, &[ballynock_cohort()]),
    );
    let captain = on_battlefield(&e, p0, preeminent_captain()).expect("Captain");
    let cohort = in_hand(&e, p0, ballynock_cohort()).expect("Cohort");

    pass_until(&mut e, |eng| {
        matches!(eng.pending(), Pending::ChooseAttackers { .. })
    });
    e.apply(
        p0,
        PlayerAction::DeclareAttackers {
            attackers: vec![(captain, Defender::Player(p1))],
        },
    )
    .unwrap();
    pass_until(&mut e, |eng| {
        matches!(eng.pending(), Pending::ChooseCards { .. })
    });
    choose_objects(&mut e, p0, vec![cohort]);
    finish_combat(&mut e);

    assert_eq!(
        e.state().object(cohort).expect("entered").zone,
        Zone::Battlefield
    );
    assert!(is_tapped(&e, cohort));
    assert_eq!(e.state().players[1].life, 16);
}
