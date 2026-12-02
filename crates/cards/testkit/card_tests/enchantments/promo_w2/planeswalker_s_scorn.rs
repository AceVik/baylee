//! `cards/2001/src/pls/planeswalker_s_scorn.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;

fn planeswalker_s_scorn() -> CardIndex {
    card_index("52cebfb0-0302-40d9-9a3f-f875dbf43659")
}

/// `Planeswalker's Scorn` ({2}{B}, Enchantment):
/// `{3}{B}`, only as a sorcery: target opponent reveals a card at random from
/// hand and target creature gets -X/-X until end of turn where X is its MV.
#[test]
fn planeswalker_s_scorn_shrinks_target_creature_until_eot_as_sorcery() {
    let (p0, p1) = (PlayerId::new(0), PlayerId::new(1));
    let mut engine = Duel::new(SEED, swamp())
        .battlefield(
            0,
            &[planeswalker_s_scorn(), swamp(), swamp(), swamp(), swamp()],
        )
        .battlefield(1, &[rootbreaker_wurm()])
        .hand(1, &[earth_elemental()])
        .start();
    keep_mulligans(&mut engine);
    reach_main_phase(&mut engine, p0);

    let scorn = on_battlefield(&engine, p0, planeswalker_s_scorn()).unwrap();
    let wurm = on_battlefield(&engine, p1, rootbreaker_wurm()).unwrap();

    tap_all_mana(&mut engine, p0);
    activate(&mut engine, p0, planeswalker_s_scorn(), 0);
    for _ in 0..2 {
        match engine.pending().clone() {
            Pending::ChooseTargets { player_options, .. } if player_options.contains(&p1) => {
                engine
                    .apply(
                        p0,
                        PlayerAction::ChooseTargets {
                            objects: vec![],
                            players: vec![p1],
                        },
                    )
                    .unwrap();
            }
            Pending::ChooseTargets { options, .. } if options.contains(&wurm) => {
                engine
                    .apply(
                        p0,
                        PlayerAction::ChooseTargets {
                            objects: vec![wurm],
                            players: vec![],
                        },
                    )
                    .unwrap();
            }
            other => panic!("unexpected target prompt: {other:?}"),
        }
    }
    pass_until(&mut engine, stack_is_empty);

    // 6/6 Rootbreaker Wurm gets -5/-5 (1/1) until EOT, then reverts on P1's turn.
    assert_eq!(pt(&engine, wurm), (1, 1));
    reach_their_main_phase(&mut engine, p1);
    assert_eq!(pt(&engine, wurm), (6, 6));

    // Sorcery-speed restriction: cannot activate during opponent's turn.
    engine.apply(p1, PlayerAction::PassPriority).unwrap();
    let Pending::Priority { player, legal, .. } = engine.pending() else {
        unreachable!()
    };
    assert_eq!(*player, p0);
    assert!(!legal.abilities.contains(&(scorn, 0)));
}
