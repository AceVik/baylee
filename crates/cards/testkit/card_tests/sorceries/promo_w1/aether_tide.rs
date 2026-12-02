//! `crates/cards/sets/1998/src/exo/aether_tide.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;
use baylee_core::generated::index;

fn aether_tide() -> CardIndex {
    card_index("2fbf95b4-bcf4-4b5e-b5dc-0294f2b48d3e")
}

/// Aether Tide ({X}{U}): discards X creature cards as an additional cost
/// (rejecting noncreature cards) and returns X target creatures to their
/// owners' hands.
#[test]
fn aether_tide_discards_x_creature_cards_and_bounces_x_target_creatures() {
    let (p0, p1) = (PlayerId::new(0), PlayerId::new(1));
    let mut engine = Duel::new(4003, forest())
        .battlefield(0, &[island(); 3])
        .battlefield(1, &[index::GRIZZLY_BEARS, index::WIND_DRAKE, sol_ring()])
        .hand(
            0,
            &[
                aether_tide(),
                index::GRIZZLY_BEARS,
                index::HILL_GIANT,
                plains(),
            ],
        )
        .start();
    keep_mulligans(&mut engine);
    reach_main_phase(&mut engine, p0);

    let pitch_bears = in_hand(&engine, p0, index::GRIZZLY_BEARS).expect("Bears in hand");
    let pitch_giant = in_hand(&engine, p0, index::HILL_GIANT).expect("Giant in hand");
    let kept_plains = in_hand(&engine, p0, plains()).expect("Plains in hand");
    let opp_bears = on_battlefield(&engine, p1, index::GRIZZLY_BEARS).expect("P1 Bears");
    let opp_drake = on_battlefield(&engine, p1, index::WIND_DRAKE).expect("P1 Drake");
    let opp_ring = on_battlefield(&engine, p1, sol_ring()).expect("P1 Sol Ring");

    cast_from_hand(&mut engine, p0, aether_tide());
    let Pending::ChooseNumber { player, max, .. } = engine.pending().clone() else {
        panic!("expected X choice, got {:?}", engine.pending());
    };
    assert_eq!(player, p0);
    assert_eq!(
        max, 2,
        "capped by 2 creature cards in hand and 2 creature targets"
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
        panic!("expected target choice, got {:?}", engine.pending());
    };
    assert_eq!(player, p0);
    assert_eq!((min, max), (2, 2));
    assert!(options.contains(&opp_bears));
    assert!(options.contains(&opp_drake));
    assert!(
        !options.contains(&opp_ring),
        "noncreatures cannot be targeted"
    );
    engine
        .apply(
            p0,
            PlayerAction::ChooseTargets {
                objects: vec![opp_bears, opp_drake],
                players: vec![],
            },
        )
        .unwrap();

    for pitch in [pitch_bears, pitch_giant] {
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
            !options.contains(&kept_plains),
            "only creature cards may pay Aether Tide's additional cost"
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

    assert!(in_graveyard(&engine, p0, index::GRIZZLY_BEARS).is_some());
    assert!(in_graveyard(&engine, p0, index::HILL_GIANT).is_some());
    assert_eq!(in_hand(&engine, p0, plains()), Some(kept_plains));

    pass_until(&mut engine, |e| at_rest(e, p0));

    assert!(on_battlefield(&engine, p1, index::GRIZZLY_BEARS).is_none());
    assert!(on_battlefield(&engine, p1, index::WIND_DRAKE).is_none());
    assert!(in_hand(&engine, p1, index::GRIZZLY_BEARS).is_some());
    assert!(in_hand(&engine, p1, index::WIND_DRAKE).is_some());
    assert_eq!(on_battlefield(&engine, p1, sol_ring()), Some(opp_ring));
    assert!(in_graveyard(&engine, p0, aether_tide()).is_some());
}
