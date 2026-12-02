#[allow(clippy::wildcard_imports)]
use super::*;

fn kataki_war_s_wage() -> CardIndex {
    card_index("27ffa6e9-c161-4f53-8b41-7fae5f199f41")
}

#[test]
fn kataki_war_s_wage_taxes_artifacts_each_upkeep_for_both_players() {
    let (p0, p1) = (PlayerId::new(0), PlayerId::new(1));
    let mut engine = Duel::new(SEED, plains())
        .battlefield(0, &[kataki_war_s_wage(), sol_ring(), plains()])
        .battlefield(1, &[sol_ring(), plains()])
        .start();
    keep_mulligans(&mut engine);

    pass_until(&mut engine, |e| {
        matches!(
            e.pending(),
            Pending::YesNo {
                prompt: YesNoPrompt::PayMana { .. },
                ..
            }
        )
    });
    let Pending::YesNo { player, .. } = engine.pending().clone() else {
        panic!("expected Kataki upkeep tax on p0");
    };
    assert_eq!(player, p0);
    engine.apply(p0, PlayerAction::YesNo(true)).unwrap();
    tap_all_mana(&mut engine, p0);
    engine.apply(p0, PlayerAction::PassPriority).unwrap();
    reach_main_phase(&mut engine, p0);

    assert!(on_battlefield(&engine, p0, sol_ring()).is_some());

    pass_until(&mut engine, |e| {
        matches!(
            e.pending(),
            Pending::YesNo {
                player,
                prompt: YesNoPrompt::PayMana { .. },
                ..
            } if *player == p1
        )
    });
    engine.apply(p1, PlayerAction::YesNo(false)).unwrap();
    reach_their_main_phase(&mut engine, p1);

    assert!(on_battlefield(&engine, p0, sol_ring()).is_some());
    assert!(in_graveyard(&engine, p1, sol_ring()).is_some());
}
