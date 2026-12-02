//! `crates/cards/sets/1997/src/tmp/scorched_earth.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;

fn scorched_earth() -> CardIndex {
    card_index("fd1ce3e0-9c2d-48b6-9a14-4e71921cdfa4")
}

/// Scorched Earth ({X}{R}) requires discarding X land cards (never nonlands)
/// as an additional casting cost and destroys X target lands (never nonlands).
#[test]
fn scorched_earth_discards_x_lands_on_cast_and_destroys_x_target_lands() {
    let (p0, p1) = (PlayerId::new(0), PlayerId::new(1));
    let mut engine = Duel::new(4037, forest())
        .battlefield(0, &[mountain(); 3])
        .battlefield(1, &[swamp(), forest(), sol_ring()])
        .hand(0, &[scorched_earth(), plains(), island(), sol_ring()])
        .start();
    keep_mulligans(&mut engine);
    reach_main_phase(&mut engine, p0);

    let pitch_plains = in_hand(&engine, p0, plains()).expect("Plains in hand");
    let pitch_island = in_hand(&engine, p0, island()).expect("Island in hand");
    let kept_ring = in_hand(&engine, p0, sol_ring()).expect("Sol Ring in hand");
    let opp_swamp = on_battlefield(&engine, p1, swamp()).expect("P1 Swamp");
    let opp_forest = on_battlefield(&engine, p1, forest()).expect("P1 Forest");
    let opp_ring = on_battlefield(&engine, p1, sol_ring()).expect("P1 Sol Ring");

    cast_from_hand(&mut engine, p0, scorched_earth());
    let Pending::ChooseNumber { player, max, .. } = engine.pending().clone() else {
        panic!("expected X choice, got {:?}", engine.pending());
    };
    assert_eq!(player, p0);
    assert_eq!(
        max, 2,
        "capped by two land cards in hand and {{2}}{{R}} mana"
    );
    engine.apply(p0, PlayerAction::ChooseNumber(2)).unwrap();

    let Pending::ChooseTargets {
        player,
        options,
        min,
        max,
        ..
    } = engine.pending().clone()
    else {
        panic!("expected ChooseTargets, got {:?}", engine.pending());
    };
    assert_eq!(player, p0);
    assert_eq!((min, max), (2, 2));
    assert!(options.contains(&opp_swamp));
    assert!(options.contains(&opp_forest));
    assert!(!options.contains(&opp_ring), "nonland permanent excluded");
    engine
        .apply(
            p0,
            PlayerAction::ChooseTargets {
                objects: vec![opp_swamp, opp_forest],
                players: vec![],
            },
        )
        .unwrap();

    for pitch in [pitch_plains, pitch_island] {
        let Pending::ChooseCards {
            player,
            options,
            min,
            max,
            prompt,
            ..
        } = engine.pending().clone()
        else {
            panic!("expected discard cost prompt, got {:?}", engine.pending());
        };
        assert_eq!(player, p0);
        assert_eq!((min, max), (1, 1));
        assert_eq!(prompt, ChoicePrompt::CostDiscard);
        assert!(options.contains(&pitch));
        assert!(
            !options.contains(&kept_ring),
            "only land cards may pay Scorched Earth's additional cost"
        );
        engine
            .apply(
                p0,
                PlayerAction::ChooseObjects {
                    objects: vec![pitch],
                },
            )
            .unwrap();
    }

    assert!(in_graveyard(&engine, p0, plains()).is_some());
    assert!(in_graveyard(&engine, p0, island()).is_some());
    assert_eq!(in_hand(&engine, p0, sol_ring()), Some(kept_ring));

    pass_until(&mut engine, |e| at_rest(e, p0));

    assert!(in_graveyard(&engine, p1, swamp()).is_some());
    assert!(in_graveyard(&engine, p1, forest()).is_some());
    assert_eq!(on_battlefield(&engine, p1, sol_ring()), Some(opp_ring));
    assert!(in_graveyard(&engine, p0, scorched_earth()).is_some());
}
