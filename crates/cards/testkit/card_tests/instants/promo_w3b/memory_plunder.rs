//! `Memory Plunder` — `{U/B}{U/B}{U/B}{U/B}` instant.

#[allow(clippy::wildcard_imports)]
use super::*;

fn memory_plunder() -> CardIndex {
    card_index("36b67014-0507-4976-ad52-a2a36676197d")
}

/// Oracle: "You may cast target instant or sorcery card from an opponent's
/// graveyard without paying its mana cost."
#[test]
fn memory_plunder_targets_only_opponents_graveyard_instant_or_sorcery_and_casts_for_free() {
    let (p0, p1) = (PlayerId::new(0), PlayerId::new(1));
    let mut engine = Duel::new(SEED, island())
        .hand(
            0,
            &[
                memory_plunder(),
                memory_plunder(),
                index::DIVINATION,
                index::SHOCK,
            ],
        )
        .hand(1, &[index::DIVINATION, index::GRIZZLY_BEARS])
        .battlefield(
            0,
            &[
                island(),
                island(),
                swamp(),
                swamp(),
                island(),
                island(),
                swamp(),
                swamp(),
            ],
        )
        .battlefield(1, &[index::HILL_GIANT])
        .start();
    keep_mulligans(&mut engine);
    reach_main_phase(&mut engine, p0);

    // Put an instant (Shock) into P0's own graveyard, and a creature + sorcery into P1's graveyard.
    cast_from_hand(&mut engine, p0, index::SHOCK);
    aim_at(
        &mut engine,
        p0,
        on_battlefield(&engine, p1, index::HILL_GIANT).unwrap(),
    );
    pass_until(&mut engine, stack_is_empty);

    let p0_shock = in_graveyard(&engine, p0, index::SHOCK).unwrap();
    let p1_div = in_hand(&engine, p1, index::DIVINATION).unwrap();
    let p1_bears = in_hand(&engine, p1, index::GRIZZLY_BEARS).unwrap();
    bury(&mut engine, &[p1_div, p1_bears]);

    // First Memory Plunder: check legal target filter, target P1's Divination, then decline casting.
    let lib_before_decline = library_size(&engine, p0);
    tap_all_mana(&mut engine, p0);
    let mp1 = in_hand(&engine, p0, memory_plunder()).unwrap();
    engine
        .apply(p0, PlayerAction::CastSpell { card: mp1 })
        .unwrap();
    let Pending::ChooseTargets { options, .. } = engine.pending().clone() else {
        panic!("expected graveyard target prompt");
    };
    assert!(options.contains(&p1_div));
    assert!(
        !options.contains(&p1_bears),
        "creature card in opponent's graveyard is not legal"
    );
    assert!(
        !options.contains(&p0_shock),
        "instant card in caster's own graveyard is not legal"
    );
    aim_at(&mut engine, p0, p1_div);

    pass_until(&mut engine, |e| {
        matches!(
            e.pending(),
            Pending::ChooseCards {
                prompt: ChoicePrompt::PlayFromExile,
                ..
            }
        )
    });
    // Decline to cast ("You may cast...").
    engine
        .apply(p0, PlayerAction::ChooseObjects { objects: vec![] })
        .unwrap();
    pass_until(&mut engine, stack_is_empty);
    assert_eq!(partials_w1b_kit::zone_of(&engine, p1_div), Zone::Graveyard);
    assert_eq!(library_size(&engine, p0), lib_before_decline);

    // Second Memory Plunder: cast P1's Divination without paying its mana cost, drawing 2 cards.
    reach_main_phase(&mut engine, p0);
    let lib_before_cast = library_size(&engine, p0);
    let hand_before_cast = engine.state().zones.list(ZoneLocation::Hand(p0)).len();
    cast_from_hand(&mut engine, p0, memory_plunder());
    aim_at(&mut engine, p0, p1_div);
    pass_until(&mut engine, |e| {
        matches!(
            e.pending(),
            Pending::ChooseCards {
                prompt: ChoicePrompt::PlayFromExile,
                ..
            }
        )
    });
    engine
        .apply(
            p0,
            PlayerAction::ChooseObjects {
                objects: vec![p1_div],
            },
        )
        .unwrap();
    pass_until(&mut engine, stack_is_empty);

    assert_eq!(
        library_size(&engine, p0),
        lib_before_cast - 2,
        "P0 drew 2 cards from opponent's Divination"
    );
    assert_eq!(
        engine.state().zones.list(ZoneLocation::Hand(p0)).len(),
        hand_before_cast - 1 + 2
    );
    assert!(
        partials_w1b_kit::graveyard_of(&engine, p1).contains(&p1_div),
        "card owned by P1 returns to P1's graveyard after resolving"
    );
}
