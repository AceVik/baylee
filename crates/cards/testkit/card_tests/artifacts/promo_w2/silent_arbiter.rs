#[allow(clippy::wildcard_imports)]
use super::*;

fn silent_arbiter() -> CardIndex {
    card_index("1cdf30de-d88c-421a-80df-4917bbd2f09e")
}

#[test]
fn silent_arbiter_caps_both_attackers_and_blockers_at_one_per_combat() {
    let p0 = PlayerId::new(0);
    let p1 = PlayerId::new(1);
    let mut engine = Duel::new(SEED, forest())
        .battlefield(0, &[silent_arbiter(), gray_ogre(), llanowar_elves()])
        .battlefield(1, &[gray_ogre(), llanowar_elves()])
        .start();
    keep_mulligans(&mut engine);
    reach_main_phase(&mut engine, p0);

    let p0_ogre = on_battlefield(&engine, p0, gray_ogre()).unwrap();
    let p0_elves = on_battlefield(&engine, p0, llanowar_elves()).unwrap();
    let p1_ogre = on_battlefield(&engine, p1, gray_ogre()).unwrap();
    let p1_elves = on_battlefield(&engine, p1, llanowar_elves()).unwrap();

    // Attacker cap: declaring 2 attackers is illegal; declaring 1 succeeds.
    pass_until(
        &mut engine,
        |e| matches!(e.pending(), Pending::ChooseAttackers { player, .. } if *player == p0),
    );
    assert!(
        engine
            .apply(
                p0,
                PlayerAction::DeclareAttackers {
                    attackers: vec![
                        (p0_ogre, baylee_core::ids::Defender::Player(p1)),
                        (p0_elves, baylee_core::ids::Defender::Player(p1)),
                    ],
                }
            )
            .is_err(),
        "no more than one creature can attack each combat"
    );
    engine
        .apply(
            p0,
            PlayerAction::DeclareAttackers {
                attackers: vec![(p0_ogre, baylee_core::ids::Defender::Player(p1))],
            },
        )
        .unwrap();

    // Blocker cap: declaring 2 blockers against that attacker is illegal; 1 succeeds.
    pass_until(
        &mut engine,
        |e| matches!(e.pending(), Pending::ChooseBlockers { player, .. } if *player == p1),
    );
    assert!(
        engine
            .apply(
                p1,
                PlayerAction::DeclareBlockers {
                    blockers: vec![(p1_ogre, p0_ogre), (p1_elves, p0_ogre)]
                }
            )
            .is_err(),
        "no more than one creature can block each combat"
    );
    legends_kit::block(&mut engine, &[(p1_elves, p0_ogre)]);
    legends_kit::through_combat(&mut engine);
    assert!(in_graveyard(&engine, p1, llanowar_elves()).is_some());

    // Cap applies symmetrically on opponent's combat as well.
    reach_their_main_phase(&mut engine, p1);
    let _ = attack_and_collect_blocks(&mut engine, p1_ogre, p0);
    assert!(
        engine
            .apply(
                p0,
                PlayerAction::DeclareBlockers {
                    blockers: vec![(p0_ogre, p1_ogre), (p0_elves, p1_ogre)]
                }
            )
            .is_err()
    );
    legends_kit::block(&mut engine, &[]);
    legends_kit::through_combat(&mut engine);
    assert_eq!(legends_kit::life(&engine, p0), 18);
}
