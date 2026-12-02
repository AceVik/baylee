//! `cards/2005/src/psal/sinstriker_s_will.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;

fn sinstriker_s_will() -> CardIndex {
    card_index("98e7b75b-f24d-4317-8b45-9397a4742081")
}

/// `Sinstriker's Will` ({3}{W}, Enchantment — Aura):
/// Grants `{T}: This creature deals damage equal to its power to target
/// attacking or blocking creature`, restricting targets to combat participants.
#[test]
fn sinstriker_s_will_grants_tap_ping_for_power_to_attacking_or_blocking_creature() {
    let (p0, p1) = (PlayerId::new(0), PlayerId::new(1));
    let mut engine = Duel::new(SEED, plains())
        .battlefield(
            0,
            &[plains(), plains(), plains(), plains(), earth_elemental()],
        )
        .battlefield(1, &[grizzly_bears(), llanowar_elves()])
        .hand(0, &[sinstriker_s_will()])
        .start();
    keep_mulligans(&mut engine);
    reach_main_phase(&mut engine, p0);

    let elemental = on_battlefield(&engine, p0, earth_elemental()).unwrap();
    let p1_bears = on_battlefield(&engine, p1, grizzly_bears()).unwrap();
    let p1_elves = on_battlefield(&engine, p1, llanowar_elves()).unwrap();

    cast_from_hand(&mut engine, p0, sinstriker_s_will());
    engine
        .apply(
            p0,
            PlayerAction::ChooseObjects {
                objects: vec![elemental],
            },
        )
        .unwrap();
    pass_until(&mut engine, stack_is_empty);

    // On P1's turn, P1 attacks with Grizzly Bears and leaves Llanowar Elves idle.
    reach_their_main_phase(&mut engine, p1);
    pass_until(
        &mut engine,
        |e| matches!(e.pending(), Pending::ChooseAttackers { player, .. } if *player == p1),
    );
    engine
        .apply(
            p1,
            PlayerAction::DeclareAttackers {
                attackers: vec![(p1_bears, Defender::Player(p0))],
            },
        )
        .unwrap();
    pass_until(
        &mut engine,
        |e| matches!(e.pending(), Pending::Priority { player, .. } if *player == p0),
    );

    let Pending::Priority { legal, .. } = engine.pending().clone() else {
        unreachable!()
    };
    let &(_, ability_index) = legal
        .abilities
        .iter()
        .find(|&&(src, _)| src == elemental)
        .expect("Sinstriker's Will grants tap ability");
    engine
        .apply(
            p0,
            PlayerAction::ActivateAbility {
                source: elemental,
                ability_index,
            },
        )
        .unwrap();
    let Pending::ChooseTargets { options, .. } = engine.pending().clone() else {
        unreachable!()
    };
    assert!(options.contains(&p1_bears));
    assert!(
        !options.contains(&p1_elves),
        "idle Elves cannot be targeted"
    );
    engine
        .apply(
            p0,
            PlayerAction::ChooseTargets {
                objects: vec![p1_bears],
                players: vec![],
            },
        )
        .unwrap();
    pass_until(&mut engine, stack_is_empty);

    assert!(in_graveyard(&engine, p1, grizzly_bears()).is_some());
    assert!(is_tapped(&engine, elemental));
    assert_eq!(life_of(&engine, p0), 20);
}
