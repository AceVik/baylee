//! Rampant Growth (MIR), played.

use super::*;
use baylee_card_testkit::card_tests::{legends_kit as lk, partials_w1b_kit as kit};
use baylee_core::generated::index;

#[test]
fn rampant_growth_puts_the_land_in_tapped_before_the_independent_shuffle() {
    let rampant_growth = card_index("8539f295-5d58-4436-a73a-b9277c4c7795");
    for (has_land, can_search) in [(true, true), (false, true), (true, false)] {
        let opponent: Vec<_> = (!can_search)
            .then_some(index::ASHIOK_DREAM_RENDER)
            .into_iter()
            .collect();
        let mut engine = lk::game_now(SEED, &[], &opponent, &[rampant_growth, forest()], &[]);
        let library: Vec<_> = has_land.then_some(forest()).into_iter().collect();
        let land = kit::replace_library(&mut engine, lk::P0, &library)
            .first()
            .copied();
        let start = engine.state().journal.entries().len();
        lk::float(&mut engine, lk::P0, &[(ManaColor::Green, 2)]);
        cast_with_floating(&mut engine, lk::P0, rampant_growth);

        if can_search && let Some(land) = land {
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
                panic!("expected a library search, got {:?}", engine.pending());
            };
            assert_eq!(
                (*player, *min, *max, *prompt),
                (lk::P0, 0, 1, ChoicePrompt::SearchLibrary)
            );
            assert_eq!(options.as_slice(), &[land]);
            engine
                .apply(
                    lk::P0,
                    PlayerAction::ChooseObjects {
                        objects: vec![land],
                    },
                )
                .unwrap();
        }
        lk::settle(&mut engine);

        let events = &engine.state().journal.entries()[start..];
        let searched = events
            .iter()
            .filter(|entry| matches!(entry.event, GameEvent::LibrarySearched { player: lk::P0 }))
            .count();
        let shuffles: Vec<_> = events
            .iter()
            .enumerate()
            .filter_map(|(i, entry)| {
                matches!(
                    entry.event,
                    GameEvent::Shuffled {
                        player: lk::P0,
                        zone: Zone::Library
                    }
                )
                .then_some(i)
            })
            .collect();
        assert_eq!(searched, usize::from(can_search));
        assert_eq!(shuffles.len(), 1);
        if can_search && let Some(land) = land {
            assert_eq!(on_battlefield(&engine, lk::P0, forest()), Some(land));
            assert!(is_tapped(&engine, land));
            let enters = events.iter().position(|entry| matches!(entry.event,
                GameEvent::ZoneChanged { object, from: Zone::Library, to: Zone::Battlefield, .. } if object == land
            )).unwrap();
            assert!(enters < shuffles[0]);
        } else {
            assert_eq!(on_battlefield(&engine, lk::P0, forest()), None);
            assert_eq!(
                engine
                    .state()
                    .zones
                    .list(ZoneLocation::Library(lk::P0))
                    .last(),
                land.as_ref()
            );
        }
    }
}
