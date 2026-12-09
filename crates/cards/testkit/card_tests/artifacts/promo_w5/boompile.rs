//! `cards/artifacts/.../boompile.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;

fn boompile() -> CardIndex {
    card_index("85b8902f-2515-4ded-b28a-a83334f089f1")
}

/// `{T}` flips a coin: winning destroys all nonland permanents (including
/// Boompile, leaving lands), while losing leaves everything intact.
#[test]
fn boompile_destroys_all_nonlands_on_win_and_nothing_on_loss() {
    let p0 = PlayerId::new(0);
    let p1 = PlayerId::new(1);
    let mut saw_win = false;
    let mut saw_loss = false;

    for seed in 1_u64..=30 {
        if saw_win && saw_loss {
            break;
        }
        let mut engine = Duel::new(seed, plains())
            .battlefield(0, &[boompile(), gray_ogre(), plains()])
            .battlefield(1, &[hill_giant(), mountain()])
            .start();
        keep_mulligans(&mut engine);
        reach_main_phase(&mut engine, p0);

        let pile = on_battlefield(&engine, p0, boompile()).expect("Boompile on board");
        let my_ogre = on_battlefield(&engine, p0, gray_ogre()).expect("p0 Ogre on board");
        let opp_giant = on_battlefield(&engine, p1, hill_giant()).expect("p1 Giant on board");
        let my_land = on_battlefield(&engine, p0, plains()).expect("p0 land on board");
        let opp_land = on_battlefield(&engine, p1, mountain()).expect("p1 land on board");

        activate(&mut engine, p0, boompile(), 0);
        pass_until(&mut engine, stack_is_empty);

        let won = engine
            .state()
            .journal
            .entries()
            .iter()
            .rev()
            .find_map(|entry| match entry.event {
                baylee_engine::event::GameEvent::CoinFlipped { won, .. } => Some(won),
                _ => None,
            })
            .expect("coin flip recorded");

        assert_eq!(
            engine.state().object(my_land).unwrap().zone,
            Zone::Battlefield
        );
        assert_eq!(
            engine.state().object(opp_land).unwrap().zone,
            Zone::Battlefield
        );
        if won {
            saw_win = true;
            assert_eq!(engine.state().object(pile).unwrap().zone, Zone::Graveyard);
            assert_eq!(
                engine.state().object(my_ogre).unwrap().zone,
                Zone::Graveyard
            );
            assert_eq!(
                engine.state().object(opp_giant).unwrap().zone,
                Zone::Graveyard
            );
        } else {
            saw_loss = true;
            assert!(is_tapped(&engine, pile));
            assert_eq!(
                engine.state().object(my_ogre).unwrap().zone,
                Zone::Battlefield
            );
            assert_eq!(
                engine.state().object(opp_giant).unwrap().zone,
                Zone::Battlefield
            );
        }
    }
    assert!(saw_win && saw_loss);
}
