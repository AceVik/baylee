//! `cards/sorceries/promo_w4/edge_of_autumn.rs`, played.

#[allow(clippy::wildcard_imports)] // the parent's vocabulary and helpers
use super::*;

// oracle_id = "42d86827-6459-42fc-86b6-6eb055604c36"
fn edge_of_autumn() -> CardIndex {
    card_index("42d86827-6459-42fc-86b6-6eb055604c36")
}

/// `Edge of Autumn` (`{1}{G}`): searches for a basic land onto the battlefield
/// tapped when you control four or fewer lands, and does nothing with five lands.
#[test]
fn edge_of_autumn_fetches_basic_tapped_at_four_lands_and_skips_at_five() {
    let p0 = PlayerId::new(0);
    let mut engine = Duel::new(SEED, forest())
        .battlefield(0, &[forest(), forest(), forest(), forest()])
        .hand(0, &[edge_of_autumn(), edge_of_autumn(), badlands()])
        .start();
    keep_mulligans(&mut engine);
    reach_main_phase(&mut engine, p0);

    let badlands_id = in_hand(&engine, p0, badlands()).unwrap();
    hand_to_library_top(&mut engine, p0, badlands());

    let p0_forests = all_on_battlefield(&engine, p0, forest());
    tap_mana_where(&mut engine, p0, |id| p0_forests[..2].contains(&id));
    cast_with_floating(&mut engine, p0, edge_of_autumn());

    pass_until(&mut engine, |e| {
        matches!(
            e.pending(),
            Pending::ChooseCards {
                prompt: ChoicePrompt::SearchLibrary,
                ..
            }
        )
    });
    let Pending::ChooseCards { options, .. } = engine.pending().clone() else {
        panic!("expected SearchLibrary prompt, got {:?}", engine.pending());
    };
    assert!(
        !options.contains(&badlands_id),
        "nonbasic Badlands is excluded from basic land search"
    );
    let fetched = options[0];
    engine
        .apply(
            p0,
            PlayerAction::ChooseObjects {
                objects: vec![fetched],
            },
        )
        .unwrap();
    pass_until(&mut engine, stack_is_empty);

    assert_eq!(
        engine.state().object(fetched).unwrap().zone,
        Zone::Battlefield
    );
    assert!(is_tapped(&engine, fetched), "fetched basic enters tapped");
    assert_eq!(lands_of(&engine, p0).len(), 5);

    // At 5 lands, Edge of Autumn does not search.
    tap_mana_where(&mut engine, p0, |id| p0_forests[2..4].contains(&id));
    cast_with_floating(&mut engine, p0, edge_of_autumn());
    pass_until(&mut engine, stack_is_empty);
    assert_eq!(
        lands_of(&engine, p0).len(),
        5,
        "with 5 lands controlled, Edge of Autumn does not fetch"
    );
}

/// Cycling—Sacrifice a land: activates from hand for zero mana by sacrificing a
/// controlled land and discarding `Edge of Autumn` to draw a card.
#[test]
fn edge_of_autumn_cycles_by_sacrificing_a_land_to_draw() {
    let p0 = PlayerId::new(0);
    let mut engine = Duel::new(SEED, forest())
        .battlefield(0, &[forest(), plains()])
        .hand(0, &[edge_of_autumn()])
        .start();
    keep_mulligans(&mut engine);
    reach_main_phase(&mut engine, p0);

    let p0_plains = on_battlefield(&engine, p0, plains()).unwrap();
    let lib_before = library_size(&engine, p0);

    activate(&mut engine, p0, edge_of_autumn(), 0);
    let Pending::ChooseCards {
        player,
        options,
        min,
        max,
        ..
    } = engine.pending().clone()
    else {
        panic!(
            "expected land sacrifice prompt for cycling, got {:?}",
            engine.pending()
        );
    };
    assert_eq!((player, min, max), (p0, 1, 1));
    assert!(options.contains(&p0_plains));
    engine
        .apply(
            p0,
            PlayerAction::ChooseObjects {
                objects: vec![p0_plains],
            },
        )
        .unwrap();
    pass_until(&mut engine, stack_is_empty);

    assert!(in_graveyard(&engine, p0, plains()).is_some());
    assert!(in_graveyard(&engine, p0, edge_of_autumn()).is_some());
    assert_eq!(engine.state().zones.list(ZoneLocation::Hand(p0)).len(), 1);
    assert_eq!(library_size(&engine, p0), lib_before - 1);
}
