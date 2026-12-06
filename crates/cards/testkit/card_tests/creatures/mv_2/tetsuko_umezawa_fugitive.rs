//! `cards/creatures/mv_2/tetsuko_umezawa_fugitive.rs`, played (report 01a23c74).
//!
//! Tetsuko Umezawa, Fugitive: "Creatures you control with power or toughness 1
//! or less can't be blocked."

#[allow(clippy::wildcard_imports)] // the parent's vocabulary and helpers
use super::*;
use baylee_engine::turn::Phase;

fn tetsuko_umezawa_fugitive() -> CardIndex {
    card_index("ceeeacbc-01b0-4421-aaca-2ce6cdbe45d7")
}

fn lazotep_plating() -> CardIndex {
    card_index("ba0082fb-2d4c-489e-8140-93a6fa693fd0")
}

/// A Zombie Army with three +1/+1 counters is a 3/3: neither its power nor its
/// toughness is 1 or less, so Tetsuko gives it nothing and a creature may
/// block it. (Amassed in three casts, the Army is a 1/1, then a 2/2, then a
/// 3/3: the condition is read off the current size, not the size it had when
/// the token entered.)
#[test]
#[ignore = "engine: Tetsuko's restriction is applied in layer 6 before counters, report 01a23c74"]
fn a_grown_army_is_not_unblockable_under_tetsuko() {
    let (p0, p1) = (PlayerId::new(0), PlayerId::new(1));
    let mut engine = Duel::new(SEED, island())
        .battlefield(
            0,
            &[
                tetsuko_umezawa_fugitive(),
                island(),
                island(),
                island(),
                island(),
                island(),
                island(),
            ],
        )
        .battlefield(1, &[gray_ogre()])
        .hand(
            0,
            &[lazotep_plating(), lazotep_plating(), lazotep_plating()],
        )
        .start();
    keep_mulligans(&mut engine);
    reach_main_phase(&mut engine, p0);

    tap_all_mana(&mut engine, p0);
    for _ in 0..3 {
        cast_with_floating(&mut engine, p0, lazotep_plating());
        pass_until(&mut engine, stack_is_empty);
    }
    let armies = tokens_of(&engine, p0);
    assert_eq!(armies.len(), 1, "one Army, amassed three times");
    let army = armies[0];
    assert_eq!(counters_on(&engine, army, CounterKind::P1P1), 3);
    assert_eq!(pt(&engine, army), (3, 3));

    // The token was made this turn: it attacks on p0's next turn.
    reach_their_main_phase(&mut engine, p1);
    reach_their_main_phase(&mut engine, p0);
    let ogre = on_battlefield(&engine, p1, gray_ogre()).expect("the Ogre");
    pass_until(&mut engine, |e| {
        matches!(e.pending(), Pending::ChooseAttackers { .. })
    });
    engine
        .apply(
            p0,
            PlayerAction::DeclareAttackers {
                attackers: vec![(army, Defender::Player(p1))],
            },
        )
        .expect("the Army attacks");
    pass_until(&mut engine, |e| {
        matches!(e.pending(), Pending::ChooseBlockers { .. })
            || e.state().turn.phase == Phase::SecondMain
    });
    let Pending::ChooseBlockers { blockers, .. } = engine.pending().clone() else {
        panic!(
            "no block was ever offered: the 3/3 Army is treated as unblockable ({:?})",
            engine.pending()
        );
    };
    assert!(
        blockers
            .iter()
            .any(|b| b.blocker == ogre && b.attackers.contains(&army)),
        "the Ogre may block the 3/3 Army: {blockers:?}"
    );
}
