#[allow(clippy::wildcard_imports)]
use super::*;

fn cloudseeder() -> CardIndex {
    card_index("4ba75d9e-e3f1-424a-95ca-37784b8d9479")
}

#[test]
fn cloudseeder_creates_flying_token_that_blocks_only_flyers() {
    let (p0, p1) = (PlayerId::new(0), PlayerId::new(1));
    let mut engine = Duel::new(SEED, island())
        .battlefield(0, &[cloudseeder(), island()])
        .battlefield(1, &[grizzly_bears(), wind_drake()])
        .hand(0, &[plains()])
        .start();
    keep_mulligans(&mut engine);
    reach_main_phase(&mut engine, p0);

    let seeder = on_battlefield(&engine, p0, cloudseeder()).expect("Cloudseeder out");
    let discard = in_hand(&engine, p0, plains()).expect("Plains in hand");
    assert!(keywords(&engine, seeder).contains(KeywordSet::FLYING));

    tap_all_mana(&mut engine, p0);
    activate(&mut engine, p0, cloudseeder(), 0);
    let Pending::ChooseCards { options, .. } = engine.pending().clone() else {
        panic!("expected Discard ChooseCards");
    };
    assert!(options.contains(&discard));
    engine
        .apply(
            p0,
            PlayerAction::ChooseObjects {
                objects: vec![discard],
            },
        )
        .unwrap();
    pass_until(&mut engine, stack_is_empty);

    let sprite = engine
        .state()
        .zones
        .list(ZoneLocation::Battlefield)
        .iter()
        .copied()
        .find(|id| {
            let o = engine.state().object(*id).unwrap();
            o.controller == p0 && o.card.is_none()
        })
        .expect("Cloud Sprite token created");
    assert_eq!(pt(&engine, sprite), (1, 1));
    assert!(keywords(&engine, sprite).contains(KeywordSet::FLYING));

    reach_their_main_phase(&mut engine, p1);
    let bear = on_battlefield(&engine, p1, grizzly_bears()).expect("Bear out");
    let drake = on_battlefield(&engine, p1, wind_drake()).expect("Wind Drake out");

    pass_until(&mut engine, |e| {
        matches!(e.pending(), Pending::ChooseAttackers { .. })
    });
    engine
        .apply(
            p1,
            PlayerAction::DeclareAttackers {
                attackers: vec![(bear, Defender::Player(p0)), (drake, Defender::Player(p0))],
            },
        )
        .unwrap();
    pass_until(&mut engine, |e| {
        matches!(e.pending(), Pending::ChooseBlockers { .. })
    });
    let Pending::ChooseBlockers { blockers, .. } = engine.pending().clone() else {
        panic!("expected ChooseBlockers");
    };
    let sprite_opt = blockers
        .iter()
        .find(|b| b.blocker == sprite)
        .expect("Cloud Sprite can block Wind Drake");
    assert!(!sprite_opt.attackers.contains(&bear));
    assert!(sprite_opt.attackers.contains(&drake));
}
