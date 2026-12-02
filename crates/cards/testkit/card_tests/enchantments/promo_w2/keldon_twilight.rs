//! `cards/2001/src/pls/keldon_twilight.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;

fn keldon_twilight() -> CardIndex {
    card_index("c886a076-dbe2-4d80-8dab-537b84d0837a")
}

/// `Keldon Twilight` ({1}{B}{R}, Enchantment):
/// At each player's end step, if no creatures attacked this turn, that player
/// sacrifices a creature controlled since the beginning of the turn; attacking
/// skips the sacrifice, and creatures that entered mid-turn are not eligible.
#[test]
fn keldon_twilight_forces_end_step_sacrifice_unless_a_creature_attacked() {
    let (p0, p1) = (PlayerId::new(0), PlayerId::new(1));
    let mut engine = Duel::new(SEED, forest())
        .battlefield(
            0,
            &[
                keldon_twilight(),
                grizzly_bears(),
                mountain(),
                mountain(),
                mountain(),
            ],
        )
        .battlefield(1, &[festering_goblin()])
        .hand(0, &[gray_ogre()])
        .start();
    keep_mulligans(&mut engine);
    reach_main_phase(&mut engine, p0);

    let bears = on_battlefield(&engine, p0, grizzly_bears()).unwrap();
    cast_from_hand(&mut engine, p0, gray_ogre());
    pass_until(&mut engine, stack_is_empty);
    let ogre = on_battlefield(&engine, p0, gray_ogre()).unwrap();

    // P0 skips combat -> Turn 1 end step only offers Bears (controlled since turn began, not Ogre).
    pass_until(
        &mut engine,
        |e| matches!(e.pending(), Pending::ChooseAttackers { player, .. } if *player == p0),
    );
    engine
        .apply(p0, PlayerAction::DeclareAttackers { attackers: vec![] })
        .unwrap();
    pass_until(&mut engine, |e| {
        e.state().turn.step == Step::End
            && matches!(e.pending(), Pending::ChooseCards { player, .. } if *player == p0)
    });
    let Pending::ChooseCards { options, .. } = engine.pending().clone() else {
        unreachable!()
    };
    assert_eq!(
        options,
        vec![bears],
        "mid-turn Gray Ogre cannot be sacrificed"
    );
    assert!(!options.contains(&ogre));
    engine
        .apply(
            p0,
            PlayerAction::ChooseObjects {
                objects: vec![bears],
            },
        )
        .unwrap();
    pass_until(&mut engine, stack_is_empty);
    assert!(in_graveyard(&engine, p0, grizzly_bears()).is_some());
    assert!(on_battlefield(&engine, p0, gray_ogre()).is_some());

    // P1 attacks with Festering Goblin -> end step does NOT force P1 to sacrifice Goblin.
    let goblin = on_battlefield(&engine, p1, festering_goblin()).unwrap();
    pass_until(
        &mut engine,
        |e| matches!(e.pending(), Pending::ChooseAttackers { player, .. } if *player == p1),
    );
    engine
        .apply(
            p1,
            PlayerAction::DeclareAttackers {
                attackers: vec![(goblin, Defender::Player(p0))],
            },
        )
        .unwrap();
    pass_until(&mut engine, |e| {
        matches!(e.pending(), Pending::ChooseBlockers { .. })
    });
    engine
        .apply(p0, PlayerAction::DeclareBlockers { blockers: vec![] })
        .unwrap();
    reach_their_main_phase(&mut engine, p0);
    assert!(on_battlefield(&engine, p1, festering_goblin()).is_some());
}
