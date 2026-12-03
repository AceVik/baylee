use super::*;
use baylee_card_testkit::card_tests::legends_kit as lk;
use baylee_engine::event::GameEvent;

#[test]
fn rootwater_thief_searches_the_damaged_players_library_only_after_payment() {
    let thief = card_index("68abaca6-a86a-46e3-b5b8-9860bb6425d2");
    let (p0, p1) = (lk::P0, lk::P1);
    for pay in [false, true] {
        let mut engine = lk::game(SEED, &[thief, island(), island()], &[], &[], &[]);
        let creature = lk::obj(&engine, p0, thief);
        let own_library = engine
            .state()
            .zones
            .list(ZoneLocation::Library(p0))
            .to_vec();
        let other_library = engine
            .state()
            .zones
            .list(ZoneLocation::Library(p1))
            .to_vec();
        let journal_before = engine.state().journal.entries().len();

        lk::attack(&mut engine, &[creature]);
        lk::block(&mut engine, &[]);
        pass_until(&mut engine, |e| {
            matches!(
                e.pending(),
                Pending::YesNo { player, prompt: YesNoPrompt::PayTax { mana: 2 }, .. } if *player == p0
            )
        });
        assert_eq!(lk::life(&engine, p1), 19);
        engine.apply(p0, PlayerAction::YesNo(pay)).unwrap();

        if pay {
            assert!(matches!(engine.pending(), Pending::Priority { player, .. } if *player == p0));
            assert_eq!(tap_all_mana(&mut engine, p0), 2);
            pass_until(&mut engine, |e| {
                matches!(
                    e.pending(),
                    Pending::ChooseCards {
                        prompt: ChoicePrompt::SearchLibrary,
                        ..
                    }
                )
            });
            assert_eq!(lk::pool_total(&engine, p0), 0);
            let Pending::ChooseCards {
                player,
                options,
                min: 1,
                max: 1,
                ..
            } = engine.pending()
            else {
                panic!("expected an unrestricted search");
            };
            assert_eq!((*player, options.len()), (p0, other_library.len()));
            assert!(options.iter().all(|id| other_library.contains(id)));
            let selected = options[0];
            engine
                .apply(
                    p0,
                    PlayerAction::ChooseObjects {
                        objects: vec![selected],
                    },
                )
                .unwrap();
            lk::settle(&mut engine);
            assert!(
                engine
                    .state()
                    .zones
                    .contains(selected, ZoneLocation::Exile(p1))
            );
            assert_eq!(library_size(&engine, p1), other_library.len() - 1);
        } else {
            lk::settle(&mut engine);
            assert_eq!(
                engine
                    .state()
                    .zones
                    .list(ZoneLocation::Library(p1))
                    .as_slice(),
                other_library.as_slice()
            );
        }
        let state = engine.state();
        assert_eq!(
            state.zones.list(ZoneLocation::Library(p0)).as_slice(),
            own_library.as_slice()
        );
        let shufflers: Vec<_> = state.journal.entries()[journal_before..]
            .iter()
            .filter_map(|entry| match entry.event {
                GameEvent::Shuffled {
                    player,
                    zone: Zone::Library,
                } => Some(player),
                _ => None,
            })
            .collect();
        if pay {
            assert_eq!(shufflers, [p1]);
        } else {
            assert!(shufflers.is_empty());
        }
    }
}

#[test]
fn rootwater_thief_does_not_search_after_dealing_noncombat_damage() {
    let thief = card_index("68abaca6-a86a-46e3-b5b8-9860bb6425d2");
    let fire = card_index("62d7ed6e-c386-477e-b155-982c3790f842");
    let (p0, p1) = (lk::P0, lk::P1);
    let mut engine = lk::game(SEED, &[thief, island(), island()], &[], &[fire], &[]);
    let creature = lk::obj(&engine, p0, thief);
    let opponent_library = library_size(&engine, p1);

    lk::float(&mut engine, p0, &[(ManaColor::Red, 3)]);
    cast_with_floating(&mut engine, p0, fire);
    aim_at(&mut engine, p0, creature);
    lk::aim(&mut engine, &[], &[p1]);
    lk::settle(&mut engine);

    assert_eq!(lk::life(&engine, p1), 19);
    assert_eq!(library_size(&engine, p1), opponent_library);
    assert!(!is_tapped(&engine, lk::obj(&engine, p0, island())));
}
