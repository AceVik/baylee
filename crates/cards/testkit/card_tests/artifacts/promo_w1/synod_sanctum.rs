#[allow(clippy::wildcard_imports)]
use super::*;

fn synod_sanctum() -> CardIndex {
    card_index("643ddf81-bbd3-4398-b5a7-1169c6e2b081")
}

#[test]
fn synod_sanctum_exiles_own_permanents_and_returns_all_on_sacrifice() {
    let p0 = PlayerId::new(0);
    let p1 = PlayerId::new(1);
    let mut engine = Duel::new(SEED, forest())
        .battlefield(
            0,
            &[
                synod_sanctum(),
                gray_ogre(),
                llanowar_elves(),
                forest(),
                forest(),
            ],
        )
        .battlefield(1, &[earth_elemental()])
        .start();
    keep_mulligans(&mut engine);
    reach_main_phase(&mut engine, p0);

    let ogre = on_battlefield(&engine, p0, gray_ogre()).unwrap();
    let elves = on_battlefield(&engine, p0, llanowar_elves()).unwrap();
    let opp_elem = on_battlefield(&engine, p1, earth_elemental()).unwrap();

    // Exile first own permanent; opponent's creature is excluded from target options.
    tap_mana_where(&mut engine, p0, |id| id != elves);
    activate(&mut engine, p0, synod_sanctum(), 0);
    let options = aim_at(&mut engine, p0, ogre);
    assert!(options.contains(&elves));
    assert!(!options.contains(&opp_elem));
    pass_until(&mut engine, stack_is_empty);
    assert!(
        engine
            .state()
            .zones
            .list(ZoneLocation::Exile(p0))
            .contains(&ogre)
    );

    // Next turn: exile a second own permanent.
    next_own_main(&mut engine, p0);
    tap_mana_where(&mut engine, p0, |id| id != elves);
    activate(&mut engine, p0, synod_sanctum(), 0);
    let _ = aim_at(&mut engine, p0, elves);
    pass_until(&mut engine, stack_is_empty);
    assert_eq!(engine.state().zones.list(ZoneLocation::Exile(p0)).len(), 2);

    // Next turn: activate {2}, Sacrifice (ability 1) -> returns all linked exiled cards.
    next_own_main(&mut engine, p0);
    tap_all_mana(&mut engine, p0);
    activate(&mut engine, p0, synod_sanctum(), 1);
    assert!(in_graveyard(&engine, p0, synod_sanctum()).is_some());
    pass_until(&mut engine, stack_is_empty);

    assert!(
        engine
            .state()
            .zones
            .list(ZoneLocation::Exile(p0))
            .is_empty()
    );
    assert!(on_battlefield(&engine, p0, gray_ogre()).is_some());
    assert!(on_battlefield(&engine, p0, llanowar_elves()).is_some());
}

/// Both cards return as one event: the Aura asks for its host before the Ogre
/// is back and can't be put on it (CR 303.4f).
///
/// `COMPAT(rules_revision 6)`: below it the Ogre was there already.
#[test]
fn synod_sanctum_returns_a_creature_and_an_aura_together() {
    use baylee_card_testkit::card_tests::legends_kit as lk;
    use baylee_core::generated::index::HOLY_STRENGTH;

    for revision in [5, baylee_core::preset::RULES_REVISION] {
        let mut e = lk::game_at(
            revision,
            SEED,
            &[synod_sanctum(), gray_ogre(), llanowar_elves()],
            &[],
            &[HOLY_STRENGTH],
            &[],
        );
        let ogre = lk::obj(&e, lk::P0, gray_ogre());
        let elves = lk::obj(&e, lk::P0, llanowar_elves());
        lk::float(&mut e, lk::P0, &[(ManaColor::White, 1)]);
        lk::cast_at(&mut e, lk::P0, HOLY_STRENGTH, &[elves], &[]);
        let aura = lk::obj(&e, lk::P0, HOLY_STRENGTH);
        for card in [ogre, aura] {
            lk::float(&mut e, lk::P0, &[(ManaColor::White, 2)]);
            lk::use_ability(&mut e, lk::P0, synod_sanctum(), 0, &[card], &[]);
            assert_eq!(lk::zone_of(&e, card), Zone::Exile);
            next_own_main(&mut e, lk::P0);
        }
        lk::float(&mut e, lk::P0, &[(ManaColor::White, 2)]);
        activate(&mut e, lk::P0, synod_sanctum(), 1);
        pass_until(&mut e, |e| {
            matches!(e.pending(), Pending::ChooseCards { .. })
        });
        let Pending::ChooseCards { options, .. } = e.pending().clone() else {
            unreachable!()
        };
        assert!(options.contains(&elves));
        assert_eq!(options.contains(&ogre), revision < 6, "revision {revision}");
        e.apply(
            lk::P0,
            PlayerAction::ChooseObjects {
                objects: vec![elves],
            },
        )
        .unwrap();
        lk::settle(&mut e);
        assert_eq!(lk::zone_of(&e, ogre), Zone::Battlefield);
        assert_eq!(pt(&e, elves), (2, 3), "the Aura is on the Elves");
    }
}
