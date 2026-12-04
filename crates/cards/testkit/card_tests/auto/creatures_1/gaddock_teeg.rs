//! Gaddock Teeg, played with both cast restrictions and each spell form.

#[allow(clippy::wildcard_imports)]
use super::*;
use baylee_core::generated::index;

fn gaddock_teeg() -> CardIndex {
    card_index("98dd6d43-cc56-4656-9e0c-240d0679b404")
}

#[test]
fn gaddock_teeg_stops_x_and_high_mana_values_for_both_players_while_present() {
    let (p0, p1) = (PlayerId::new(0), PlayerId::new(1));
    let mana = [
        plains(),
        plains(),
        plains(),
        plains(),
        forest(),
        mountain(),
        mountain(),
        mountain(),
    ];
    let spells = [
        index::EARTHQUAKE,
        index::WRATH_OF_GOD,
        index::WALKING_BALLISTA,
        index::HILL_GIANT,
        index::STONE_RAIN,
        index::LIGHTNING_BOLT,
    ];
    let mut engine = Duel::new(SEED, forest())
        .battlefield(0, &mana)
        .battlefield(1, &mana)
        .hand(
            0,
            &[
                gaddock_teeg(),
                spells[0],
                spells[0],
                spells[1],
                spells[2],
                spells[3],
                spells[4],
                spells[5],
            ],
        )
        .hand(1, &spells)
        .start();
    keep_mulligans(&mut engine);
    reach_main_phase(&mut engine, p0);
    tap_all_mana(&mut engine, p0);

    let offered = |engine: &Engine<RegistryLookup>, seat| {
        let legal = priority_offer(engine);
        spells.map(|card| {
            let id = in_hand(engine, seat, card).expect("fixture card in hand");
            legal.castable.contains(&id)
        })
    };
    assert_eq!(offered(&engine, p0), [true; 6]);
    cast_with_floating(&mut engine, p0, index::EARTHQUAKE);
    engine.apply(p0, PlayerAction::ChooseNumber(0)).unwrap();
    pass_until(&mut engine, stack_is_empty);

    cast_with_floating(&mut engine, p0, gaddock_teeg());
    pass_until(&mut engine, stack_is_empty);
    assert_eq!(offered(&engine, p0), [false, false, true, true, true, true]);
    for card in [index::EARTHQUAKE, index::WRATH_OF_GOD] {
        let object = in_hand(&engine, p0, card).unwrap();
        assert!(
            engine
                .apply(p0, PlayerAction::CastSpell { card: object })
                .is_err()
        );
    }

    cast_with_floating(&mut engine, p0, index::WALKING_BALLISTA);
    engine.apply(p0, PlayerAction::ChooseNumber(1)).unwrap();
    pass_until(&mut engine, stack_is_empty);
    assert!(on_battlefield(&engine, p0, index::WALKING_BALLISTA).is_some());

    reach_their_main_phase(&mut engine, p1);
    tap_all_mana(&mut engine, p1);
    assert_eq!(offered(&engine, p1), [false, false, true, true, true, true]);
    let teeg = on_battlefield(&engine, p0, gaddock_teeg()).expect("Teeg is in play");
    cast_with_floating(&mut engine, p1, index::LIGHTNING_BOLT);
    engine
        .apply(
            p1,
            PlayerAction::ChooseTargets {
                objects: vec![teeg],
                players: vec![],
            },
        )
        .unwrap();
    pass_until(&mut engine, stack_is_empty);
    assert!(in_graveyard(&engine, p0, gaddock_teeg()).is_some());

    let legal = priority_offer(&engine);
    for card in [index::EARTHQUAKE, index::WRATH_OF_GOD] {
        let object = in_hand(&engine, p1, card).unwrap();
        assert!(
            legal.castable.contains(&object),
            "legal after Teeg leaves: {card:?}"
        );
    }
}

#[test]
fn gaddock_teeg_checks_the_cast_half_of_a_split_card() {
    let (p0, p1) = (PlayerId::new(0), PlayerId::new(1));
    let mana = [mountain(), forest(), forest(), forest()];
    let teeg = [gaddock_teeg()];
    for (opponent_board, teeg_present) in [(&[][..], false), (&teeg[..], true)] {
        let mut engine = Duel::new(SEED, forest())
            .battlefield(0, &mana)
            .battlefield(1, opponent_board)
            .hand(0, &[index::ASSAULT])
            .start();
        keep_mulligans(&mut engine);
        reach_main_phase(&mut engine, p0);

        cast_from_hand(&mut engine, p0, index::ASSAULT);
        if !teeg_present {
            let Pending::ChooseCastMode { options, .. } = engine.pending() else {
                panic!("enough mana to cast either Assault or Battery");
            };
            assert_eq!(options.len(), 2);
            assert!(
                options.iter().any(|option| {
                    option.kind == CastModeKind::Face(1) && option.cost.cmc() == 4
                })
            );
            let assault = options
                .iter()
                .position(|option| {
                    matches!(option.kind, CastModeKind::Normal | CastModeKind::Face(0))
                        && option.cost.cmc() == 1
                })
                .expect("Assault costs one red mana");
            engine.apply(p0, PlayerAction::ChooseMode(assault)).unwrap();
        }
        assert!(
            matches!(engine.pending(), Pending::ChooseTargets { player_options, .. } if player_options.contains(&p1)),
            "only Assault can be cast while Teeg is present"
        );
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
        assert_eq!(engine.state().players[1].life, 18);
    }
}

#[test]
fn gaddock_teeg_allows_a_copy_of_an_x_spell_already_on_the_stack() {
    let p0 = PlayerId::new(0);
    let mut engine = Duel::new(SEED, forest())
        .battlefield(
            0,
            &[
                index::LEYLINE_OF_ANTICIPATION,
                island(),
                island(),
                plains(),
                forest(),
                mountain(),
            ],
        )
        .hand(0, &[gaddock_teeg(), index::EARTHQUAKE, index::TWINCAST])
        .start();
    keep_mulligans(&mut engine);
    reach_main_phase(&mut engine, p0);

    let earthquake = in_hand(&engine, p0, index::EARTHQUAKE).unwrap();
    cast_from_hand(&mut engine, p0, index::EARTHQUAKE);
    engine.apply(p0, PlayerAction::ChooseNumber(0)).unwrap();
    cast_with_floating(&mut engine, p0, gaddock_teeg());
    pass_until(&mut engine, |e| {
        on_battlefield(e, p0, gaddock_teeg()).is_some()
    });
    let on_stack = |e: &Engine<RegistryLookup>| e.state().zones.list(ZoneLocation::Stack).len();
    assert_eq!(on_stack(&engine), 1);

    cast_with_floating(&mut engine, p0, index::TWINCAST);
    engine
        .apply(
            p0,
            PlayerAction::ChooseTargets {
                objects: vec![earthquake],
                players: vec![],
            },
        )
        .unwrap();
    assert_eq!(on_stack(&engine), 2);
    pass_until(&mut engine, |e| {
        in_graveyard(e, p0, index::TWINCAST).is_some()
    });
    assert_eq!(on_stack(&engine), 2, "original Earthquake and the copy");
    pass_until(&mut engine, stack_is_empty);
    assert!(on_battlefield(&engine, p0, gaddock_teeg()).is_some());
}
