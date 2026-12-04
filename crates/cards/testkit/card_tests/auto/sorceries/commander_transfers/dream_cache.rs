//! Dream Cache (MIR), played with two commanders in hand.

use super::*;
use baylee_card_testkit::card_tests::legends_kit as lk;
use baylee_core::generated::index;

#[test]
fn dream_cache_orders_its_top_cards_and_offers_both_commander_replacements() {
    let caster = lk::P0;
    let spell = card_index("81338d64-8fc3-41ac-afc8-e2a79df1159b");
    for (send_second_home, send_first_home) in [(false, false), (true, false), (false, true)] {
        let mut engine = Duel::new(SEED, island())
            .hand(0, &[spell])
            .commander(
                0,
                &[
                    index::ISHAI_OJUTAI_DRAGONSPEAKER,
                    index::KRAUM_LUDEVIC_S_OPUS,
                ],
            )
            .start();
        keep_mulligans(&mut engine);
        reach_main_phase(&mut engine, caster);
        let first = engine.state().commanders[0][0].object;
        let second = engine.state().commanders[0][1].object;
        for commander in [first, second] {
            engine
                .dev_state_mut(caster)
                .unwrap()
                .move_object(
                    commander,
                    ZoneLocation::Hand(caster),
                    ZonePosition::Top,
                    Cause::Setup,
                )
                .unwrap();
        }
        let library = engine.state().zones.list(ZoneLocation::Library(caster));
        let below_draws = library[library.len() - 4];
        let hand_before = engine.state().zones.list(ZoneLocation::Hand(caster)).len();
        lk::float(&mut engine, caster, &[(ManaColor::Blue, 3)]);
        cast_with_floating(&mut engine, caster, spell);
        pass_until(&mut engine, |e| {
            matches!(
                e.pending(),
                Pending::ChooseCastMode { .. } | Pending::ChooseCards { .. }
            )
        });
        if matches!(engine.pending(), Pending::ChooseCastMode { .. }) {
            engine.apply(caster, PlayerAction::ChooseMode(0)).unwrap();
        }
        let Pending::ChooseCards {
            player,
            min,
            max,
            options,
            ..
        } = engine.pending()
        else {
            panic!("expected to choose two cards from hand");
        };
        assert_eq!((*player, *min, *max), (caster, 2, 2));
        assert!(options.contains(&first) && options.contains(&second));
        assert_eq!(
            engine.state().zones.list(ZoneLocation::Hand(caster)).len(),
            hand_before + 2
        );
        engine
            .apply(
                caster,
                PlayerAction::ChooseObjects {
                    objects: vec![first, second],
                },
            )
            .unwrap();

        let Pending::Arrange {
            player,
            cards,
            piles,
            prompt,
        } = engine.pending()
        else {
            panic!("the two selected cards must be arranged on top");
        };
        assert_eq!((*player, *prompt), (caster, ArrangePrompt::Order));
        assert_eq!(cards.as_slice(), &[first, second]);
        assert_eq!(
            piles.as_slice(),
            &[ArrangePile::all_of(ArrangePlace::LibraryTop, 2)]
        );
        engine
            .apply(
                caster,
                PlayerAction::Arrange {
                    piles: vec![vec![second, first]],
                },
            )
            .unwrap();

        let answers = [(second, send_second_home), (first, send_first_home)];
        for (commander, home) in answers {
            assert!(matches!(engine.pending(), Pending::YesNo {
                player, prompt: YesNoPrompt::CommanderReplace { card, to_library: true }, ..
            } if *player == caster && *card == commander));
            let hand = engine.state().zones.list(ZoneLocation::Hand(caster));
            assert!(hand.contains(&first) && hand.contains(&second));
            assert_eq!(
                engine
                    .state()
                    .zones
                    .list(ZoneLocation::Library(caster))
                    .last(),
                Some(&below_draws)
            );
            engine.apply(caster, PlayerAction::YesNo(home)).unwrap();
        }
        lk::settle(&mut engine);

        let command = engine.state().zones.list(ZoneLocation::Command(caster));
        for (commander, home) in answers {
            assert_eq!(command.contains(&commander), home);
        }
        let expected: Vec<_> = answers
            .into_iter()
            .filter_map(|(card, home)| (!home).then_some(card))
            .chain(std::iter::once(below_draws))
            .collect();
        let top: Vec<_> = engine
            .state()
            .zones
            .list(ZoneLocation::Library(caster))
            .iter()
            .rev()
            .take(expected.len())
            .copied()
            .collect();
        assert_eq!(top, expected);
        assert!(in_graveyard(&engine, caster, spell).is_some());
    }
}
