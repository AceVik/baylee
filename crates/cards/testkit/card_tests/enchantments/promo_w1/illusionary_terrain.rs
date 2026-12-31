//! `cards/1995/src/ice/illusionary_terrain.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;
use baylee_core::generated::subtypes;

fn illusionary_terrain() -> CardIndex {
    card_index("17ae63fa-fd63-45e6-81c1-bf30851bf77c")
}

#[test]
fn choose_two_basic_land_types_in_order() {
    use baylee_core::preset::RULES_REVISION;
    use legends_kit::{self as lk, P0};
    use subtypes::land::{FOREST, ISLAND};
    let card = illusionary_terrain();
    for (revision, destination) in [(8, FOREST), (RULES_REVISION, ISLAND)] {
        let mut e = lk::game_at(revision, SEED, &[forest()], &[], &[card], &[]);
        let land = lk::obj(&e, P0, forest());
        lk::float(&mut e, P0, &[(ManaColor::Blue, 2)]);
        cast_with_floating(&mut e, P0, card);
        pass_until(&mut e, |e| {
            matches!(e.pending(), Pending::ChooseSubtype { .. })
        });
        e.apply(P0, PlayerAction::ChooseSubtype(FOREST)).unwrap();
        let Pending::ChooseSubtype { options, .. } = e.pending() else {
            panic!("expected the destination type");
        };
        assert_eq!(options.contains(&FOREST), revision == 8);
        if revision >= 9 {
            assert!(e.apply(P0, PlayerAction::ChooseSubtype(FOREST)).is_err());
        }
        e.apply(P0, PlayerAction::ChooseSubtype(destination))
            .unwrap();
        lk::settle(&mut e);
        assert!(
            e.state()
                .object(land)
                .unwrap()
                .characteristics()
                .subtypes
                .contains(destination)
        );
    }
}

/// `Illusionary Terrain` ({U}{U}, Enchantment):
/// As it enters, choose two basic land types; basic lands of the first chosen
/// type are the second chosen type (across both players), while nonbasic
/// lands and other basic land types are unaffected.
#[test]
fn illusionary_terrain_turns_basic_lands_of_first_type_into_second_on_both_sides() {
    let (p0, p1) = (PlayerId::new(0), PlayerId::new(1));
    let mut engine = Duel::new(SEED, forest())
        .battlefield(0, &[island(), island(), mountain(), swamp()])
        .battlefield(1, &[mountain(), badlands()])
        .hand(0, &[illusionary_terrain()])
        .start();
    keep_mulligans(&mut engine);
    reach_main_phase(&mut engine, p0);

    let islands = all_on_battlefield(&engine, p0, island());
    tap_mana_where(&mut engine, p0, |id| islands.contains(&id));
    cast_with_floating(&mut engine, p0, illusionary_terrain());

    pass_until(&mut engine, |e| {
        matches!(e.pending(), Pending::ChooseSubtype { .. })
    });
    engine
        .apply(p0, PlayerAction::ChooseSubtype(subtypes::land::MOUNTAIN))
        .unwrap();
    let Pending::ChooseSubtype {
        player, options, ..
    } = engine.pending()
    else {
        let pending = engine.pending();
        panic!("expected second basic land type prompt, got {pending:?}")
    };
    assert_eq!(*player, p0);
    assert!(options.contains(&subtypes::land::FOREST));
    engine
        .apply(p0, PlayerAction::ChooseSubtype(subtypes::land::FOREST))
        .unwrap();
    pass_until(&mut engine, stack_is_empty);

    // P0's basic Mountain now behaves as a Forest ({G}), while basic Swamp still makes {B}.
    let my_mountain = on_battlefield(&engine, p0, mountain()).unwrap();
    engine
        .apply(
            p0,
            PlayerAction::ActivateManaAbility {
                source: my_mountain,
            },
        )
        .unwrap();
    assert_eq!(
        engine.state().players[0]
            .mana_pool
            .available(ManaColor::Green),
        1
    );
    assert_eq!(
        engine.state().players[0]
            .mana_pool
            .available(ManaColor::Red),
        0
    );

    let my_swamp = on_battlefield(&engine, p0, swamp()).unwrap();
    engine
        .apply(p0, PlayerAction::ActivateManaAbility { source: my_swamp })
        .unwrap();
    assert_eq!(
        engine.state().players[0]
            .mana_pool
            .available(ManaColor::Black),
        1
    );

    // Pay cumulative upkeep {0}? No, first turn p0 advances to P1's main phase.
    reach_their_main_phase(&mut engine, p1);
    let their_mountain = on_battlefield(&engine, p1, mountain()).unwrap();
    engine
        .apply(
            p1,
            PlayerAction::ActivateManaAbility {
                source: their_mountain,
            },
        )
        .unwrap();
    assert_eq!(
        engine.state().players[1]
            .mana_pool
            .available(ManaColor::Green),
        1
    );
    assert_eq!(
        engine.state().players[1]
            .mana_pool
            .available(ManaColor::Red),
        0
    );

    // Opponent's nonbasic Badlands (Swamp Mountain) is unaffected and still offers {B} or {R}.
    let their_badlands = on_battlefield(&engine, p1, badlands()).unwrap();
    engine
        .apply(
            p1,
            PlayerAction::ActivateAbility {
                source: their_badlands,
                ability_index: 0,
            },
        )
        .unwrap();
    let Pending::ChooseColor { options, .. } = engine.pending() else {
        let pending = engine.pending();
        panic!("nonbasic dual still chooses between B and R, got {pending:?}")
    };
    assert_eq!(options, &[ManaColor::Black, ManaColor::Red]);
    engine
        .apply(p1, PlayerAction::ChooseColor(ManaColor::Red))
        .unwrap();
    assert_eq!(
        engine.state().players[1]
            .mana_pool
            .available(ManaColor::Red),
        1
    );
}

/// Cumulative upkeep {2}: paying {2} keeps `Illusionary Terrain`, and declining
/// {4} on the next upkeep sacrifices it and restores basic `Mountain`s.
#[test]
fn illusionary_terrain_cumulative_upkeep_grows_and_reverts_when_sacrificed() {
    let p0 = PlayerId::new(0);
    let mut engine = Duel::new(SEED, forest())
        .battlefield(0, &[island(), island(), mountain()])
        .hand(0, &[illusionary_terrain()])
        .start();
    keep_mulligans(&mut engine);
    reach_main_phase(&mut engine, p0);

    let islands = all_on_battlefield(&engine, p0, island());
    tap_mana_where(&mut engine, p0, |id| islands.contains(&id));
    cast_with_floating(&mut engine, p0, illusionary_terrain());
    pass_until(&mut engine, |e| {
        matches!(e.pending(), Pending::ChooseSubtype { .. })
    });
    engine
        .apply(p0, PlayerAction::ChooseSubtype(subtypes::land::MOUNTAIN))
        .unwrap();
    engine
        .apply(p0, PlayerAction::ChooseSubtype(subtypes::land::FOREST))
        .unwrap();
    pass_until(&mut engine, stack_is_empty);

    let terrain = on_battlefield(&engine, p0, illusionary_terrain()).unwrap();
    let mana1 = remora_upkeep_question(&mut engine, p0);
    assert_eq!(age_counters(&engine, terrain), 1);
    assert_eq!(mana1, 2);
    engine.apply(p0, PlayerAction::YesNo(true)).unwrap();
    if engine.payment_window().is_some() {
        tap_mana_where(&mut engine, p0, |id| islands.contains(&id));
        if engine.payment_window().is_some() {
            engine.apply(p0, PlayerAction::PassPriority).unwrap();
        }
    }
    pass_until(&mut engine, stack_is_empty);
    assert!(on_battlefield(&engine, p0, illusionary_terrain()).is_some());

    let mana2 = remora_upkeep_question(&mut engine, p0);
    assert_eq!(age_counters(&engine, terrain), 2);
    assert_eq!(mana2, 4);
    engine.apply(p0, PlayerAction::YesNo(false)).unwrap();
    pass_until(&mut engine, stack_is_empty);
    assert!(in_graveyard(&engine, p0, illusionary_terrain()).is_some());

    reach_main_phase(&mut engine, p0);
    let my_mountain = on_battlefield(&engine, p0, mountain()).unwrap();
    engine
        .apply(
            p0,
            PlayerAction::ActivateManaAbility {
                source: my_mountain,
            },
        )
        .unwrap();
    assert_eq!(
        engine.state().players[0]
            .mana_pool
            .available(ManaColor::Red),
        1
    );
}
