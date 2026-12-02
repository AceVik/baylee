//! `cards/sorceries/promo_w3/spiraling_embers.rs`, played.

#[allow(clippy::wildcard_imports)] // the parent's vocabulary and helpers
use super::*;
use baylee_core::generated::subtypes;

// oracle_id = "25a2f4c8-cdab-49a5-80fd-a75230829f3f"
fn spiraling_embers() -> CardIndex {
    card_index("25a2f4c8-cdab-49a5-80fd-a75230829f3f")
}

/// `Spiraling Embers` (`{3}{R}`, Sorcery — Arcane): deals damage to any target
/// equal to the number of cards in your hand on resolution.
#[test]
fn spiraling_embers_deals_damage_equal_to_hand_size_to_creature_or_player() {
    let p0 = PlayerId::new(0);
    let p1 = PlayerId::new(1);
    let mut engine = Duel::new(SEED, mountain())
        .battlefield(
            0,
            &[
                mountain(),
                mountain(),
                mountain(),
                mountain(),
                mountain(),
                mountain(),
                mountain(),
                mountain(),
            ],
        )
        .battlefield(1, &[fangren_hunter()])
        .hand(
            0,
            &[
                spiraling_embers(),
                spiraling_embers(),
                plains(),
                island(),
                swamp(),
            ],
        )
        .start();
    keep_mulligans(&mut engine);
    reach_main_phase(&mut engine, p0);

    let spell_id = in_hand(&engine, p0, spiraling_embers()).unwrap();
    assert!(
        engine
            .state()
            .object(spell_id)
            .unwrap()
            .characteristics()
            .subtypes
            .contains(subtypes::spell::ARCANE),
        "Spiraling Embers has the Arcane subtype"
    );

    let mtns = all_on_battlefield(&engine, p0, mountain());
    let hunter = on_battlefield(&engine, p1, fangren_hunter()).unwrap();

    // 4 cards left in hand on resolution -> deals 4 to kill 4/4 Fangren Hunter.
    tap_mana_where(&mut engine, p0, |id| mtns[..4].contains(&id));
    cast_with_floating(&mut engine, p0, spiraling_embers());
    aim_at(&mut engine, p0, hunter);
    pass_until(&mut engine, stack_is_empty);
    assert!(in_graveyard(&engine, p1, fangren_hunter()).is_some());

    // 3 cards left in hand on resolution -> deals 3 to P1 (20 -> 17).
    tap_all_mana(&mut engine, p0);
    cast_with_floating(&mut engine, p0, spiraling_embers());
    engine
        .apply(
            p0,
            PlayerAction::ChooseTargets {
                objects: vec![],
                players: vec![p1],
            },
        )
        .unwrap();
    pass_until(&mut engine, stack_is_empty);
    assert_eq!(engine.state().players[1].life, 17);
}
