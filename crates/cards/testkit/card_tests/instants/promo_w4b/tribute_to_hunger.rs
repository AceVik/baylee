//! `Tribute to Hunger` — `{2}{B}` instant.

#[allow(clippy::wildcard_imports)]
use super::*;

fn tribute_to_hunger() -> CardIndex {
    card_index("dc5a501c-e16c-4d4b-a510-70a14272473e")
}

/// Oracle: "Target opponent sacrifices a creature of their choice. You gain life equal to that creature's toughness."
#[test]
fn tribute_to_hunger_forces_opponent_sacrifice_and_gains_life_equal_to_toughness() {
    let (p0, p1) = (PlayerId::new(0), PlayerId::new(1));
    let mut engine = Duel::new(SEED, swamp())
        .hand(0, &[tribute_to_hunger()])
        .battlefield(0, &[swamp(), swamp(), swamp(), index::GRIZZLY_BEARS])
        .battlefield(1, &[index::LLANOWAR_ELVES, index::AZURE_DRAKE])
        .start();
    keep_mulligans(&mut engine);
    reach_main_phase(&mut engine, p0);

    let drake = on_battlefield(&engine, p1, index::AZURE_DRAKE).unwrap();

    cast_from_hand(&mut engine, p0, tribute_to_hunger());
    let Pending::ChooseTargets {
        player_options,
        options,
        ..
    } = engine.pending().clone()
    else {
        panic!(
            "expected target opponent choice, got {:?}",
            engine.pending()
        );
    };
    assert!(options.is_empty());
    assert_eq!(player_options, vec![p1]);

    engine
        .apply(
            p0,
            PlayerAction::ChooseTargets {
                objects: vec![],
                players: vec![p1],
            },
        )
        .unwrap();

    partials_w1b_kit::drive(&mut engine, stack_is_empty, |_, pending| match pending {
        Pending::ChooseCards {
            player, options, ..
        } => {
            assert_eq!(*player, p1);
            assert_eq!(options.len(), 2);
            Some(PlayerAction::ChooseObjects {
                objects: vec![drake],
            })
        }
        _ => None,
    });

    assert!(in_graveyard(&engine, p1, index::AZURE_DRAKE).is_some());
    assert!(on_battlefield(&engine, p1, index::LLANOWAR_ELVES).is_some());
    assert!(on_battlefield(&engine, p0, index::GRIZZLY_BEARS).is_some());
    assert_eq!(life_of(&engine, p0), 24, "gained 4 life from 2/4 Drake");
}
