#[allow(clippy::wildcard_imports)]
use super::*;

fn ronin_cavekeeper() -> CardIndex {
    card_index("56551cba-3871-4746-a11f-7ab8aaf46cf6")
}

#[test]
fn ronin_cavekeeper_gets_bushido_two_when_blocked() {
    let (p0, p1) = (PlayerId::new(0), PlayerId::new(1));
    let mut engine = Duel::new(SEED, mountain())
        .battlefield(0, &[ronin_cavekeeper()])
        .battlefield(1, &[gray_ogre()])
        .start();
    keep_mulligans(&mut engine);
    reach_main_phase(&mut engine, p0);

    let ronin = on_battlefield(&engine, p0, ronin_cavekeeper()).expect("Cavekeeper out");
    let ogre = on_battlefield(&engine, p1, gray_ogre()).expect("Ogre out");
    assert_eq!(pt(&engine, ronin), (4, 3));

    let offered = attack_and_collect_blocks(&mut engine, ronin, p1);
    assert!(offered.iter().any(|b| b.blocker == ogre));
    engine
        .apply(
            p1,
            PlayerAction::DeclareBlockers {
                blockers: vec![(ogre, ronin)],
            },
        )
        .unwrap();
    pass_until(&mut engine, |e| {
        e.state().turn.phase == Phase::SecondMain && stack_is_empty(e)
    });

    assert_eq!(pt(&engine, ronin), (6, 5), "Bushido 2 added +2/+2 UEOET");
    assert!(in_graveyard(&engine, p1, gray_ogre()).is_some());
}
