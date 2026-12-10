//! Mask of the Mimic (STH #37), played.

use super::*;
use baylee_card_testkit::card_tests::{legends_kit as lk, partials_w1b_kit as kit};
use baylee_core::generated::index;

#[test]
fn mask_of_the_mimic_pays_the_sacrifice_then_follows_its_legal_targets_name() {
    let mask = card_index("f1a16f6d-ea11-485e-8c5b-7f919a731fe0");
    for sacrifice_target in [false, true] {
        let mut engine = lk::game_now(
            SEED,
            &[index::GRIZZLY_BEARS, index::HILL_GIANT],
            &[index::HILL_GIANT],
            &[mask, index::GRIZZLY_BEARS, index::HILL_GIANT],
            &[],
        );
        let target = lk::obj(&engine, lk::P0, index::GRIZZLY_BEARS);
        let own_giant = lk::obj(&engine, lk::P0, index::HILL_GIANT);
        let opposing_giant = lk::obj(&engine, lk::P1, index::HILL_GIANT);
        let sacrifice = if sacrifice_target { target } else { own_giant };
        let library = kit::replace_library(
            &mut engine,
            lk::P0,
            &[index::HILL_GIANT, index::GRIZZLY_BEARS],
        );
        let found = library[1];
        let spell = in_hand(&engine, lk::P0, mask).unwrap();
        let start = engine.state().journal.entries().len();

        lk::float(&mut engine, lk::P0, &[(ManaColor::Blue, 1)]);
        cast_with_floating(&mut engine, lk::P0, mask);
        lk::aim(&mut engine, &[target], &[]);
        let Pending::ChooseCards {
            player,
            options,
            min,
            max,
            prompt,
            ..
        } = engine.pending()
        else {
            panic!(
                "expected the additional sacrifice cost, got {:?}",
                engine.pending()
            );
        };
        assert_eq!(
            (*player, *min, *max, *prompt),
            (lk::P0, 1, 1, ChoicePrompt::CostSacrifice)
        );
        assert_eq!(options.len(), 2);
        assert!(options.contains(&target) && options.contains(&own_giant));
        assert!(!options.contains(&opposing_giant));
        engine
            .apply(
                lk::P0,
                PlayerAction::ChooseObjects {
                    objects: vec![sacrifice],
                },
            )
            .unwrap();
        assert_eq!(
            engine.state().object(sacrifice).unwrap().zone,
            Zone::Graveyard
        );
        assert_eq!(engine.state().object(spell).unwrap().zone, Zone::Stack);
        assert!(
            engine.state().journal.entries()[start..]
                .iter()
                .all(|entry| { !matches!(entry.event, GameEvent::LibrarySearched { .. }) })
        );

        if !sacrifice_target {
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
            assert_eq!(
                options.as_slice(),
                &[found],
                "the differently named creature was excluded"
            );
            engine
                .apply(
                    lk::P0,
                    PlayerAction::ChooseObjects {
                        objects: vec![found],
                    },
                )
                .unwrap();
        }
        lk::settle(&mut engine);

        let events = &engine.state().journal.entries()[start..];
        let enters = events.iter().position(|entry| matches!(entry.event,
            GameEvent::ZoneChanged { object, from: Zone::Library, to: Zone::Battlefield, .. } if object == found
        ));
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
        assert_eq!(engine.state().object(spell).unwrap().zone, Zone::Graveyard);
        if sacrifice_target {
            assert!(enters.is_none() && shuffles.is_empty());
            assert_eq!(engine.state().object(found).unwrap().zone, Zone::Library);
            assert!(
                !events
                    .iter()
                    .any(|entry| matches!(entry.event, GameEvent::LibrarySearched { .. }))
            );
        } else {
            assert_eq!(shuffles.len(), 1);
            assert!(enters.unwrap() < shuffles[0]);
            assert_eq!(engine.state().object(found).unwrap().controller, lk::P0);
        }
    }
}

/// `COMPAT(rules_revision 1)`: below it the card is the stub that revision
/// encoded for training (`crates/cards/src/legacy`), with no ability.
#[test]
fn below_revision_1_mask_of_the_mimic_is_its_stub() {
    let old = baylee_cards::by_index_at(index::MASK_OF_THE_MIMIC, 0).expect("a pool card");
    assert!(old.abilities.is_empty());
    let now = baylee_cards::by_index_at(
        index::MASK_OF_THE_MIMIC,
        baylee_core::preset::RULES_REVISION,
    )
    .expect("a pool card");
    assert!(!now.abilities.is_empty());
}
