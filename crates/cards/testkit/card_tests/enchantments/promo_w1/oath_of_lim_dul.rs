//! `cards/1996/src/all/oath_of_lim_dul.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;

fn oath_of_lim_dul() -> CardIndex {
    card_index("64e163c2-2378-4e4c-aefe-5e0d2fd19988")
}

fn await_cost_discard(engine: &mut Engine<RegistryLookup>, p0: PlayerId) -> Vec<ObjectId> {
    pass_until(engine, |e| {
        matches!(e.pending(), Pending::ChooseCards { player, .. } if *player == p0)
    });
    let Pending::ChooseCards {
        options,
        min,
        max,
        prompt,
        ..
    } = engine.pending().clone()
    else {
        unreachable!()
    };
    assert_eq!((min, max), (0, 1));
    assert!(matches!(prompt, ChoicePrompt::CostDiscard));
    options
}

/// `{B}{B}: Draw a card.`
#[test]
fn oath_of_lim_dul_activated_ability_draws_a_card() {
    let p0 = PlayerId::new(0);
    let mut engine = Duel::new(SEED, swamp())
        .battlefield(0, &[oath_of_lim_dul(), swamp(), swamp()])
        .start();
    keep_mulligans(&mut engine);
    reach_main_phase(&mut engine, p0);

    let hand_before = engine.state().zones.list(ZoneLocation::Hand(p0)).len();
    let lib_before = library_size(&engine, p0);
    tap_all_mana(&mut engine, p0);
    activate(&mut engine, p0, oath_of_lim_dul(), 0);
    pass_until(&mut engine, stack_is_empty);

    assert_eq!(
        engine.state().zones.list(ZoneLocation::Hand(p0)).len(),
        hand_before + 1
    );
    assert_eq!(library_size(&engine, p0), lib_before - 1);
}

/// Whenever you lose life, for each 1 life lost, sacrifice a permanent other
/// than `Oath of Lim-Dul` unless you discard a card (never offering Oath itself).
#[test]
fn oath_of_lim_dul_per_life_lost_asks_discard_or_sacrifice_other_permanent() {
    let (p0, p1) = (PlayerId::new(0), PlayerId::new(1));
    let mut engine = Duel::new(SEED, swamp())
        .battlefield(0, &[oath_of_lim_dul(), grizzly_bears(), swamp()])
        .battlefield(1, &[mountain()])
        .hand(0, &[forest(), island()])
        .hand(1, &[shock()])
        .start();
    keep_mulligans(&mut engine);
    reach_their_main_phase(&mut engine, p1);

    let oath_id = on_battlefield(&engine, p0, oath_of_lim_dul()).unwrap();
    let bears_id = on_battlefield(&engine, p0, grizzly_bears()).unwrap();
    let forest_id = in_hand(&engine, p0, forest()).unwrap();

    cast_from_hand(&mut engine, p1, shock());
    engine
        .apply(
            p1,
            PlayerAction::ChooseTargets {
                objects: vec![],
                players: vec![p0],
            },
        )
        .unwrap();

    // First 1 life lost: discard Forest instead of sacrificing.
    let discard_opts = await_cost_discard(&mut engine, p0);
    assert!(discard_opts.contains(&forest_id));
    engine
        .apply(
            p0,
            PlayerAction::ChooseObjects {
                objects: vec![forest_id],
            },
        )
        .unwrap();

    // Second 1 life lost: decline discard -> must sacrifice a non-Oath permanent.
    let _ = await_cost_discard(&mut engine, p0);
    engine
        .apply(p0, PlayerAction::ChooseObjects { objects: vec![] })
        .unwrap();

    pass_until(&mut engine, |e| {
        matches!(e.pending(), Pending::ChooseCards { player, .. } if *player == p0)
    });
    let Pending::ChooseCards {
        options,
        min,
        max,
        ..
    } = engine.pending().clone()
    else {
        unreachable!()
    };
    assert_eq!((min, max), (1, 1));
    assert!(!options.contains(&oath_id));
    assert!(options.contains(&bears_id));
    engine
        .apply(
            p0,
            PlayerAction::ChooseObjects {
                objects: vec![bears_id],
            },
        )
        .unwrap();
    pass_until(&mut engine, stack_is_empty);

    assert_eq!(life_of(&engine, p0), 18);
    assert!(in_graveyard(&engine, p0, forest()).is_some());
    assert!(in_graveyard(&engine, p0, grizzly_bears()).is_some());
    assert!(in_hand(&engine, p0, island()).is_some());
    assert!(on_battlefield(&engine, p0, oath_of_lim_dul()).is_some());
}
