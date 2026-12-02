//! `cards/2005/src/rav/perilous_forays.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;

fn perilous_forays() -> CardIndex {
    card_index("d552f5cb-19b6-4def-90d5-6d2d9570f93d")
}

/// `Perilous Forays` ({3}{G}{G}, Enchantment):
/// `{1}`, Sacrifice a creature: searches your library for a land card with a
/// basic land type (`Ketria Triome`), puts it onto the battlefield tapped, and
/// excludes lands/cards lacking basic land types (`Sol Ring`, `Abraded Bluffs`).
#[test]
fn perilous_forays_fetches_land_with_basic_land_type_tapped() {
    let p0 = PlayerId::new(0);
    let mut engine = Duel::new(SEED, plains())
        .battlefield(0, &[perilous_forays(), forest(), grizzly_bears()])
        .hand(0, &[ketria_triome(), abraded_bluffs(), sol_ring()])
        .start();
    keep_mulligans(&mut engine);
    reach_main_phase(&mut engine, p0);

    let triome = hand_to_library_top(&mut engine, p0, ketria_triome());
    let nonbasic_desert = hand_to_library_top(&mut engine, p0, abraded_bluffs());
    let artifact = hand_to_library_top(&mut engine, p0, sol_ring());
    engine.refresh_offer();

    let bears = on_battlefield(&engine, p0, grizzly_bears()).unwrap();
    let my_forest = on_battlefield(&engine, p0, forest()).unwrap();
    tap_mana_where(&mut engine, p0, |id| id == my_forest);
    activate(&mut engine, p0, perilous_forays(), 0);
    if let Pending::ChooseCards {
        player,
        prompt: ChoicePrompt::CostSacrifice,
        ..
    } = engine.pending().clone()
    {
        assert_eq!(player, p0);
        engine
            .apply(
                p0,
                PlayerAction::ChooseObjects {
                    objects: vec![bears],
                },
            )
            .unwrap();
    }
    pass_until(&mut engine, |e| {
        matches!(
            e.pending(),
            Pending::ChooseCards {
                player,
                prompt: ChoicePrompt::SearchLibrary,
                ..
            } if *player == p0
        )
    });
    let Pending::ChooseCards { options, min, .. } = engine.pending().clone() else {
        unreachable!()
    };
    assert_eq!(
        min, 0,
        "CR 701.19b fail-to-find is allowed for stated quality"
    );
    assert!(options.contains(&triome));
    assert!(!options.contains(&nonbasic_desert));
    assert!(!options.contains(&artifact));

    engine
        .apply(
            p0,
            PlayerAction::ChooseObjects {
                objects: vec![triome],
            },
        )
        .unwrap();
    pass_until(&mut engine, stack_is_empty);

    assert!(in_graveyard(&engine, p0, grizzly_bears()).is_some());
    let bf_triome = on_battlefield(&engine, p0, ketria_triome()).unwrap();
    assert!(is_tapped(&engine, bf_triome));
}
