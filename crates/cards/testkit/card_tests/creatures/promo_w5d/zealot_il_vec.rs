#[allow(clippy::wildcard_imports)]
use super::*;

fn zealot_il_vec() -> CardIndex {
    card_index("4107d0e3-608b-4024-b433-40c5d8b63549")
}

#[test]
fn zealot_il_vec_pings_creature_and_prevents_its_combat_damage() {
    let (p0, p1) = (PlayerId::new(0), PlayerId::new(1));
    for accept in [true, false] {
        let mut engine = Duel::new(SEED, plains())
            .battlefield(0, &[zealot_il_vec()])
            .battlefield(1, &[llanowar_elves()])
            .start();
        keep_mulligans(&mut engine);
        reach_main_phase(&mut engine, p0);

        let zealot = on_battlefield(&engine, p0, zealot_il_vec()).expect("Zealot out");
        let elves = on_battlefield(&engine, p1, llanowar_elves()).expect("Elves out");
        assert!(keywords(&engine, zealot).contains(KeywordSet::SHADOW));

        let blockers = attack_and_collect_blocks(&mut engine, zealot, p1);
        assert!(blockers.is_empty());
        engine
            .apply(p1, PlayerAction::DeclareBlockers { blockers: vec![] })
            .unwrap();
        pass_until(&mut engine, |e| {
            matches!(e.pending(), Pending::ChooseTargets { .. })
        });
        engine
            .apply(
                p0,
                PlayerAction::ChooseTargets {
                    objects: vec![elves],
                    players: vec![],
                },
            )
            .unwrap();
        pass_until(&mut engine, |e| {
            matches!(
                e.pending(),
                Pending::YesNo {
                    prompt: YesNoPrompt::MayDo,
                    ..
                }
            )
        });
        engine.apply(p0, PlayerAction::YesNo(accept)).unwrap();
        pass_until(&mut engine, |e| {
            matches!(e.state().turn.phase, Phase::SecondMain)
        });

        assert_eq!(
            in_graveyard(&engine, p1, llanowar_elves()).is_some(),
            accept
        );
        assert_eq!(engine.state().players[1].life, if accept { 20 } else { 19 });
    }
}
