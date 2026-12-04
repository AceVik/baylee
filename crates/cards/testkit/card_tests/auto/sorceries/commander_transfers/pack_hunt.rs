//! Pack Hunt (NEM #109), played with a commander tucked into its owner's library.

use super::*;
use baylee_card_testkit::card_tests::legends_kit as lk;
use baylee_core::generated::index;

#[test]
fn pack_hunt_reveals_then_offers_command_before_the_move_and_shuffle() {
    let caster = lk::P0;
    let hunt = card_index("3ee41993-9d14-43a8-bf92-433c4f3aab01");
    for home in [false, true] {
        let mut engine = Duel::new(SEED, island())
            .hand(0, &[hunt, index::SPARK_DOUBLE, index::TIME_EBB])
            .commander(0, &[index::TATYOVA_BENTHIC_DRUID])
            .start();
        keep_mulligans(&mut engine);
        reach_main_phase(&mut engine, caster);
        let commander = engine.state().commanders[0][0].object;
        lk::float(
            &mut engine,
            caster,
            &[(ManaColor::Green, 1), (ManaColor::Blue, 4)],
        );
        engine
            .apply(caster, PlayerAction::CastSpell { card: commander })
            .unwrap();
        lk::settle(&mut engine);
        lk::float(&mut engine, caster, &[(ManaColor::Blue, 4)]);
        cast_with_floating(&mut engine, caster, index::SPARK_DOUBLE);
        pass_until(&mut engine, |e| {
            matches!(e.pending(), Pending::ChooseTargets { .. })
        });
        lk::aim(&mut engine, &[commander], &[]);
        lk::settle(&mut engine);
        let copy = lk::obj(&engine, caster, index::SPARK_DOUBLE);
        assert_ne!(copy, commander);

        lk::float(&mut engine, caster, &[(ManaColor::Blue, 3)]);
        cast_with_floating(&mut engine, caster, index::TIME_EBB);
        lk::aim(&mut engine, &[commander], &[]);
        pass_until(&mut engine, |e| {
            matches!(e.pending(), Pending::YesNo { .. })
        });
        assert!(matches!(engine.pending(), Pending::YesNo {
            player, prompt: YesNoPrompt::CommanderReplace { card, to_library: true }, ..
        } if *player == caster && *card == commander));
        engine.apply(caster, PlayerAction::YesNo(false)).unwrap();
        lk::settle(&mut engine);
        assert_eq!(
            engine
                .state()
                .zones
                .list(ZoneLocation::Library(caster))
                .last(),
            Some(&commander)
        );

        let since = engine.state().journal.entries().len();
        lk::float(&mut engine, caster, &[(ManaColor::Green, 4)]);
        cast_with_floating(&mut engine, caster, hunt);
        lk::aim(&mut engine, &[copy], &[]);
        pass_until(&mut engine, |e| {
            matches!(e.pending(), Pending::ChooseCards { .. })
        });
        let Pending::ChooseCards {
            player,
            options,
            min,
            max,
            prompt,
            ..
        } = engine.pending()
        else {
            panic!("expected a search by the copy's current name");
        };
        assert_eq!(
            (*player, *min, *max, *prompt),
            (caster, 0, 1, ChoicePrompt::SearchLibrary)
        );
        assert_eq!(options.as_slice(), &[commander]);
        engine
            .apply(
                caster,
                PlayerAction::ChooseObjects {
                    objects: vec![commander],
                },
            )
            .unwrap();

        assert!(matches!(engine.pending(), Pending::YesNo {
            player, prompt: YesNoPrompt::CommanderReplace { card, to_library: false }, ..
        } if *player == caster && *card == commander));
        assert_eq!(
            engine.state().object(commander).unwrap().zone,
            Zone::Library
        );
        assert!(engine.state().journal.entries()[since..].iter().any(|entry| {
            matches!(&entry.event, GameEvent::Revealed { player, cards } if *player == caster && cards.as_slice() == [commander])
        }));
        assert!(
            !engine.state().journal.entries()[since..]
                .iter()
                .any(|entry| {
                    matches!(entry.event, GameEvent::Shuffled { player, .. } if player == caster)
                })
        );
        engine.apply(caster, PlayerAction::YesNo(home)).unwrap();
        lk::settle(&mut engine);

        let destination = if home { Zone::Command } else { Zone::Hand };
        assert_eq!(engine.state().object(commander).unwrap().zone, destination);
        let events = &engine.state().journal.entries()[since..];
        let reveals = events.iter().filter(|entry| matches!(&entry.event,
            GameEvent::Revealed { player, cards } if *player == caster && cards.as_slice() == [commander]
        )).count();
        let moved = events.iter().position(|entry| matches!(entry.event,
            GameEvent::ZoneChanged { object, from: Zone::Library, to, .. } if object == commander && to == destination
        )).unwrap();
        let shuffles: Vec<_> = events
            .iter()
            .enumerate()
            .filter_map(|(i, entry)| {
                matches!(entry.event,
                    GameEvent::Shuffled { player, zone: Zone::Library } if player == caster
                )
                .then_some(i)
            })
            .collect();
        assert_eq!((reveals, shuffles.len()), (1, 1));
        assert!(moved < shuffles[0]);
    }
}
