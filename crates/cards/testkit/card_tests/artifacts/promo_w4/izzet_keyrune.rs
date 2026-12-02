//! `cards/artifacts/.../izzet_keyrune.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;

fn izzet_keyrune() -> CardIndex {
    card_index("8b8c0285-424f-4a82-bfb6-17752cfa71dd")
}

/// `{T}: Add {U} or {R}`, `{U}{R}` animates until EOT as a 2/1 Elemental
/// artifact creature, and combat damage to a player triggers optional looting.
#[test]
fn izzet_keyrune_makes_ur_mana_animates_and_loots_on_combat_damage() {
    let p0 = PlayerId::new(0);
    let p1 = PlayerId::new(1);
    let mut engine = Duel::new(SEED, island())
        .battlefield(0, &[izzet_keyrune(), island(), mountain()])
        .start();
    keep_mulligans(&mut engine);
    reach_main_phase(&mut engine, p0);

    let keyrune = on_battlefield(&engine, p0, izzet_keyrune()).expect("Keyrune on board");
    let keyrune_id = keyrune;

    // Ability 0: {T}: Add {U} or {R}.
    activate(&mut engine, p0, izzet_keyrune(), 0);
    engine
        .apply(p0, PlayerAction::ChooseColor(ManaColor::Red))
        .unwrap();
    assert_eq!(
        engine.state().players[0]
            .mana_pool
            .available(ManaColor::Red),
        1
    );

    // Next p0 turn (untapped Keyrune): animate via ability 1 ({U}{R}).
    assert!(walk_to_own_main(&mut engine, p1));
    assert!(walk_to_own_main(&mut engine, p0));

    let p0_lands = lands_of(&engine, p0);
    tap_mana_where(&mut engine, p0, |id| p0_lands.contains(&id));
    activate(&mut engine, p0, izzet_keyrune(), 1);
    pass_until(&mut engine, stack_is_empty);

    assert_eq!(pt(&engine, keyrune_id), (2, 1));
    let keyrune_types = types(&engine, keyrune_id);
    assert!(keyrune_types.contains(TypeSet::ARTIFACT) && keyrune_types.contains(TypeSet::CREATURE));
    assert!(
        engine
            .state()
            .object(keyrune_id)
            .unwrap()
            .characteristics()
            .subtypes
            .contains(baylee_core::generated::subtypes::creature::ELEMENTAL)
    );

    // Swing into p1: triggers may draw a card, then discard a card.
    let lib_before = library_size(&engine, p0);
    let hand_before = engine.state().zones.list(ZoneLocation::Hand(p0)).len();
    let _ = attack_and_collect_blocks(&mut engine, keyrune_id, p1);
    engine
        .apply(p1, PlayerAction::DeclareBlockers { blockers: vec![] })
        .unwrap();
    pass_until(&mut engine, |e| {
        matches!(e.pending(), Pending::YesNo { .. })
    });
    engine.apply(p0, PlayerAction::YesNo(true)).unwrap();
    let Pending::ChooseCards { options, .. } = engine.pending().clone() else {
        panic!("expected discard choice, got {:?}", engine.pending());
    };
    let to_discard = options[0];
    engine
        .apply(
            p0,
            PlayerAction::ChooseObjects {
                objects: vec![to_discard],
            },
        )
        .unwrap();
    pass_until(&mut engine, stack_is_empty);

    assert_eq!(engine.state().players[1].life, 18);
    assert_eq!(library_size(&engine, p0), lib_before - 1);
    assert_eq!(
        engine.state().zones.list(ZoneLocation::Hand(p0)).len(),
        hand_before
    );
    assert_eq!(
        engine.state().object(to_discard).unwrap().zone,
        Zone::Graveyard
    );

    // At p1's turn after cleanup, animation has worn off.
    reach_their_main_phase(&mut engine, p1);
    assert!(!types(&engine, keyrune_id).contains(TypeSet::CREATURE));
}
